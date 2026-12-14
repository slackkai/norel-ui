//! Engine-safe horizontal and vertical dividers ([`NorelDivider`]) supporting solid lines,
//! zero-cache GPU-quad dashed lines (`dash = 6px, gap = 4px`), and optional centered labels.

use gpui_kit::{
    AnyElement, App, Bounds, FontWeight, Hsla, IntoElement, ParentElement as _, Refineable as _,
    RenderOnce, SharedString, StyleRefinement, Styled, Window, canvas, div, fill, point,
    prelude::FluentBuilder as _, px, size,
};
use norel_design::pal::BackdropCapability;
use norel_design::spec::{CardStyle, NorelScope, StyleSpec, SurfaceLevel};

use crate::scope::with_scoped_preset;
use crate::surface_style::resolve_scoped_card_style;
use crate::theme_bridge::{color_with_alpha, norel_serif_font, rgba_to_hsla};

/// Default dash segment length in logical pixels for [`DividerStyle::Dashed`].
pub(crate) const DASH_LENGTH_PX: f32 = 6.0;
/// Default gap length in logical pixels between consecutive dashes.
pub(crate) const DASH_GAP_PX: f32 = 4.0;
const MAX_DASH_SEGMENTS: usize = 2048;

/// Axis orientation for [`NorelDivider`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DividerOrientation {
    /// Full-width horizontal separator rule.
    #[default]
    Horizontal,
    /// Full-height vertical separator rule.
    Vertical,
}

/// Stroke style for [`NorelDivider`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DividerStyle {
    /// Continuous solid rule.
    #[default]
    Solid,
    /// Evenly spaced dash segments rendered via lightweight GPU `paint_quad` fills.
    Dashed,
}

/// Horizontal or vertical section separator adapting thickness and contrast across all six
/// [`CardStyle`] paradigms (`2px` bold ink on `HardOffsetCard`, `1px` otherwise).
#[derive(IntoElement)]
pub struct NorelDivider {
    orientation: DividerOrientation,
    divider_style: DividerStyle,
    label: Option<SharedString>,
    thickness_px: Option<f32>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelDivider {
    /// Creates a solid horizontal divider.
    #[must_use]
    pub fn horizontal() -> Self {
        Self {
            orientation: DividerOrientation::Horizontal,
            divider_style: DividerStyle::Solid,
            label: None,
            thickness_px: None,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Creates a solid vertical divider.
    #[must_use]
    pub fn vertical() -> Self {
        Self {
            orientation: DividerOrientation::Vertical,
            ..Self::horizontal()
        }
    }

    /// Shorthand for `.divider_style(DividerStyle::Dashed)`.
    #[must_use]
    pub fn dashed(self) -> Self {
        self.divider_style(DividerStyle::Dashed)
    }

    /// Sets the stroke [`DividerStyle`] (`Solid` or `Dashed`).
    #[must_use]
    pub fn divider_style(mut self, style: DividerStyle) -> Self {
        self.divider_style = style;
        self
    }

    /// Sets an optional centered label (applied to horizontal dividers).
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Overrides line thickness in logical pixels (defaults to `2px` on `HardOffsetCard`, `1px` otherwise).
    #[must_use]
    pub fn thickness(mut self, px_val: f32) -> Self {
        self.thickness_px = sanitize_thickness(px_val);
        self
    }

    /// Applies an explicit local [`NorelScope`] override.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }
}

impl Default for NorelDivider {
    fn default() -> Self {
        Self::horizontal()
    }
}

impl Styled for NorelDivider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn sanitize_thickness(px_val: f32) -> Option<f32> {
    px_val.is_finite().then(|| px_val.max(1.0))
}

fn effective_divider_label(label: Option<SharedString>) -> Option<SharedString> {
    label.filter(|text| !text.trim().is_empty())
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct DividerVisual {
    thickness: f32,
    line_color: Hsla,
    label_color: Hsla,
    label_font_px: f32,
    label_bold: bool,
    use_serif_headings: bool,
}

fn resolve_divider_visual(
    style: &StyleSpec,
    scope: Option<&NorelScope>,
    thickness_override: Option<f32>,
    backdrop: BackdropCapability,
) -> DividerVisual {
    let colors = &style.colors;
    let translucent = style
        .surface_bg_for_backdrop(SurfaceLevel::Default, backdrop.is_translucent())
        .a
        < 255;
    let card_style = resolve_scoped_card_style(scope, style);
    let thickness = thickness_override.unwrap_or_else(|| default_divider_thickness(card_style));
    let border_alpha = if translucent {
        style.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let line_color = if let Some(accent) = scope.and_then(|s| s.accent_override) {
        color_with_alpha(accent, 0.55 * border_alpha)
    } else if card_style == CardStyle::HardOffsetCard {
        rgba_to_hsla(colors.outline)
    } else if card_style == CardStyle::BeveledChassis {
        color_with_alpha(colors.outline, 0.65)
    } else {
        color_with_alpha(colors.outline_variant, border_alpha)
    };
    let is_swiss = card_style == CardStyle::HardOffsetCard;
    DividerVisual {
        thickness,
        line_color,
        label_color: if is_swiss {
            rgba_to_hsla(colors.on_surface)
        } else {
            rgba_to_hsla(colors.on_surface_muted)
        },
        label_font_px: style.typography.caption_px.max(11.0),
        label_bold: is_swiss,
        use_serif_headings: style.use_serif_headings,
    }
}

/// Resolves default divider thickness (`2.0px` for `HardOffsetCard`, `1.0px` otherwise).
#[must_use]
pub(crate) fn default_divider_thickness(card_style: CardStyle) -> f32 {
    if card_style == CardStyle::HardOffsetCard {
        2.0
    } else {
        1.0
    }
}

/// Computes `(offset_px, length_px)` dash segments spanning `total_span` for zero-path GPU quad painting.
#[must_use]
pub(crate) fn compute_dash_segments(total_span: f32, dash_px: f32, gap_px: f32) -> Vec<(f32, f32)> {
    if ![total_span, dash_px, gap_px]
        .into_iter()
        .all(f32::is_finite)
        || total_span <= 0.5
        || dash_px <= 0.5
        || gap_px < 0.0
    {
        return Vec::new();
    }
    let period = dash_px + gap_px;
    if period <= 0.5 {
        return Vec::new();
    }
    let estimated = ((total_span / period).ceil() as usize).min(MAX_DASH_SEGMENTS);
    let mut segments = Vec::with_capacity(estimated);
    let mut cursor = 0.0_f32;
    while cursor < total_span && segments.len() < MAX_DASH_SEGMENTS {
        let len = (total_span - cursor).min(dash_px);
        if len >= 0.5 {
            segments.push((cursor, len));
        }
        cursor += period;
    }
    segments
}

fn render_line_segment(
    orientation: DividerOrientation,
    divider_style: DividerStyle,
    thickness: f32,
    color: Hsla,
) -> AnyElement {
    match (orientation, divider_style) {
        (DividerOrientation::Horizontal, DividerStyle::Solid) => div()
            .flex_1()
            .w_full()
            .min_w(px(0.0))
            .h(px(thickness))
            .bg(color)
            .into_any_element(),
        (DividerOrientation::Horizontal, DividerStyle::Dashed) => div()
            .flex_1()
            .w_full()
            .min_w(px(0.0))
            .h(px(thickness))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let span = f32::from(bounds.size.width);
                        let h = f32::from(bounds.size.height).max(thickness);
                        for (offset, len) in
                            compute_dash_segments(span, DASH_LENGTH_PX, DASH_GAP_PX)
                        {
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(bounds.origin.x + px(offset), bounds.origin.y),
                                    size(px(len), px(h)),
                                ),
                                color,
                            ));
                        }
                    },
                )
                .size_full(),
            )
            .into_any_element(),
        (DividerOrientation::Vertical, DividerStyle::Solid) => div()
            .flex_shrink_0()
            .w(px(thickness))
            .h_full()
            .min_h(px(0.0))
            .bg(color)
            .into_any_element(),
        (DividerOrientation::Vertical, DividerStyle::Dashed) => div()
            .flex_shrink_0()
            .w(px(thickness))
            .h_full()
            .min_h(px(0.0))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let span = f32::from(bounds.size.height);
                        let w = f32::from(bounds.size.width).max(thickness);
                        for (offset, len) in
                            compute_dash_segments(span, DASH_LENGTH_PX, DASH_GAP_PX)
                        {
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(bounds.origin.x, bounds.origin.y + px(offset)),
                                    size(px(w), px(len)),
                                ),
                                color,
                            ));
                        }
                    },
                )
                .size_full(),
            )
            .into_any_element(),
    }
}

impl RenderOnce for NorelDivider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let visual = with_scoped_preset(self.scope.as_ref(), cx, |resolved| {
            resolve_divider_visual(
                &resolved.preset().style,
                self.scope.as_ref(),
                self.thickness_px,
                resolved.backdrop(),
            )
        });

        if self.orientation == DividerOrientation::Horizontal
            && let Some(label) = effective_divider_label(self.label)
        {
            let mut row = div()
                .w_full()
                .min_w(px(0.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(render_line_segment(
                    DividerOrientation::Horizontal,
                    self.divider_style,
                    visual.thickness,
                    visual.line_color,
                ))
                .child(
                    div()
                        .min_w(px(0.0))
                        .max_w_full()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .when(visual.use_serif_headings, |d| {
                            d.font_family(norel_serif_font(cx))
                        })
                        .text_size(px(visual.label_font_px))
                        .font_weight(if visual.label_bold {
                            FontWeight::BOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(visual.label_color)
                        .child(label),
                )
                .child(render_line_segment(
                    DividerOrientation::Horizontal,
                    self.divider_style,
                    visual.thickness,
                    visual.line_color,
                ));
            row.style().refine(&self.style);
            return row.into_any_element();
        }

        let explicit_height = self.style.size.height.is_some();
        let mut wrapper = match self.orientation {
            DividerOrientation::Horizontal => div().w_full().min_w(px(0.0)).flex().items_center(),
            DividerOrientation::Vertical => div()
                .flex_shrink_0()
                .h_full()
                .when(!explicit_height, |d| d.min_h(px(16.0)))
                .flex()
                .items_stretch(),
        }
        .child(render_line_segment(
            self.orientation,
            self.divider_style,
            visual.thickness,
            visual.line_color,
        ));
        wrapper.style().refine(&self.style);
        wrapper.into_any_element()
    }
}

#[cfg(test)]
#[path = "divider_tests.rs"]
mod tests;
