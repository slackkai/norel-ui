//! Content-aware width-stabilizing slot (`NorelStableSlot`) preventing sibling layout jitter
//! when dynamic labels or multi-state controls change text across clicks, densities, or locales.
//!
//! Instead of hardcoding fragile pixel widths (`w(px(120.0))` / `min_w(px(154.0))`), callers
//! declare the candidate state labels (e.g. `["Pin Event", "Unpin"]` or `["Light", "Dark", "OLED"]`).
//! During GPUI's layout pass, [`NorelStableSlot`] measures all candidates using the **live inherited
//! font family, size, weight, and locale** (`window.text_style()`) via GPUI's cached text shaper
//! and reserves `max(width(candidate_i))` with zero ghost DOM nodes and zero hardcoded pixel widths.

use std::panic::Location;

use gpui_kit::{
    AlignItems, AnyElement, App, Bounds, Display, Element, ElementId, FlexDirection,
    GlobalElementId, Hsla, InspectorElementId, IntoElement, JustifyContent, LayoutId,
    ParentElement, Pixels, Refineable as _, RenderOnce, SharedString, Style, StyleRefinement,
    Styled, TextRun, Window, div, px,
};

/// Horizontal alignment of the active child inside a [`NorelStableSlot`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StableAlign {
    /// Align active content to the leading (left) edge.
    Start,
    /// Center active content across the reserved maximum width.
    #[default]
    Center,
    /// Align active content to the trailing (right) edge.
    End,
}

impl StableAlign {
    const fn to_justify_content(self) -> JustifyContent {
        match self {
            Self::Start => JustifyContent::Start,
            Self::Center => JustifyContent::Center,
            Self::End => JustifyContent::End,
        }
    }
}

/// Content-aware layout slot that reserves `max(width(candidate_i))` using the live inherited
/// typography so dynamic labels, badges, readouts, and buttons never shift sibling controls.
#[derive(IntoElement)]
pub struct NorelStableSlot {
    candidates: Vec<SharedString>,
    align: StableAlign,
    style: StyleRefinement,
    child: AnyElement,
}

impl NorelStableSlot {
    /// Wraps an arbitrary active `child` element while reserving at least the widest shaped
    /// width among `candidates` under the live inherited text style.
    #[must_use]
    pub fn new(
        child: impl IntoElement,
        candidates: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            candidates: candidates.into_iter().map(Into::into).collect(),
            align: StableAlign::Center,
            style: StyleRefinement::default(),
            child: child.into_any_element(),
        }
    }

    /// Convenience constructor for single-line dynamic text labels, badges, or button labels.
    ///
    /// Renders `active` with `whitespace_nowrap()` inside a width-stabilized slot sized to the
    /// widest string in `candidates`.
    #[must_use]
    pub fn label(
        active: impl Into<SharedString>,
        candidates: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        let active_text: SharedString = active.into();
        let active_el = div().whitespace_nowrap().child(active_text);
        Self::new(active_el, candidates)
    }

    /// Sets horizontal alignment of the active child within the reserved width.
    #[must_use]
    pub const fn align(mut self, align: StableAlign) -> Self {
        self.align = align;
        self
    }

    /// Aligns active content to the leading edge (`StableAlign::Start`).
    #[must_use]
    pub const fn start(self) -> Self {
        self.align(StableAlign::Start)
    }

    /// Centers active content within the reserved width (`StableAlign::Center`).
    #[must_use]
    pub const fn center(self) -> Self {
        self.align(StableAlign::Center)
    }

    /// Aligns active content to the trailing edge (`StableAlign::End`).
    #[must_use]
    pub const fn end(self) -> Self {
        self.align(StableAlign::End)
    }
}

impl Styled for NorelStableSlot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelStableSlot {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut outer = div().flex_shrink_0();
        outer.style().refine(&self.style);
        outer.child(StableSlotElement {
            candidates: self.candidates,
            align: self.align,
            child: self.child,
        })
    }
}

struct StableSlotElement {
    candidates: Vec<SharedString>,
    align: StableAlign,
    child: AnyElement,
}

impl Element for StableSlotElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let reserved_width = measure_max_candidate_width(&self.candidates, window);
        let child_layout = self.child.request_layout(window, cx);

        let mut style = Style {
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            align_items: Some(AlignItems::Center),
            justify_content: Some(self.align.to_justify_content()),
            flex_shrink: 0.0,
            ..Default::default()
        };
        if reserved_width > px(0.0) {
            style.min_size.width = reserved_width.into();
        }

        let layout_id = window.request_layout(style, [child_layout], cx);
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

fn measure_max_candidate_width(candidates: &[SharedString], window: &mut Window) -> Pixels {
    if candidates.is_empty() {
        return px(0.0);
    }
    let text_style = window.text_style();
    let font = text_style.font();
    let font_size = text_style.font_size.to_pixels(window.rem_size());
    let text_system = window.text_system();

    let mut max_width = px(0.0);
    for candidate in candidates {
        if candidate.is_empty() {
            continue;
        }
        if !candidate.contains('\n') {
            let run = TextRun {
                len: candidate.len(),
                font: font.clone(),
                color: Hsla::transparent_black(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let w = text_system
                .shape_line(candidate.clone(), font_size, &[run], None)
                .width;
            max_width = max_width.max(w);
        } else {
            for line in candidate.split('\n') {
                if line.is_empty() {
                    continue;
                }
                let run = TextRun {
                    len: line.len(),
                    font: font.clone(),
                    color: Hsla::transparent_black(),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let w = text_system
                    .shape_line(SharedString::from(line.to_owned()), font_size, &[run], None)
                    .width;
                max_width = max_width.max(w);
            }
        }
    }

    px(f32::from(max_width).ceil())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_align_maps_to_expected_justify_content() {
        assert_eq!(
            StableAlign::Start.to_justify_content(),
            JustifyContent::Start
        );
        assert_eq!(
            StableAlign::Center.to_justify_content(),
            JustifyContent::Center
        );
        assert_eq!(StableAlign::End.to_justify_content(), JustifyContent::End);
        assert_eq!(StableAlign::default(), StableAlign::Center);
    }

    #[test]
    fn label_constructor_preserves_all_candidates_and_alignment() {
        let slot = NorelStableSlot::label("Unpin", ["Pin Event", "Unpin", "固定事件"]).end();
        assert_eq!(slot.align, StableAlign::End);
        assert_eq!(slot.candidates.len(), 3);
        assert_eq!(slot.candidates[0].as_ref(), "Pin Event");
        assert_eq!(slot.candidates[2].as_ref(), "固定事件");
    }
}
