//! Engine-safe horizontal and vertical dividers ([`NorelDivider`]) supporting solid lines,
//! zero-cache GPU-quad dashed lines (`dash = 6px, gap = 4px`), and optional centered labels.

use gpui_kit::{
    AnyElement, App, Bounds, FontWeight, Hsla, IntoElement, ParentElement as _, Refineable as _,
    RenderOnce, SharedString, StyleRefinement, Styled, Window, canvas, div, fill, point,
    prelude::FluentBuilder as _, px, size,
};
use norel_design::spec::{CardStyle, NorelScope, StyleSpec, SurfaceLevel, SurfacePolicy};

use crate::theme_bridge::{
    active_design_preset, active_heading_font, active_surface_bg, color_with_alpha, rgba_to_hsla,
};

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
        self.thickness_px = Some(px_val.max(1.0));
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

const fn resolve_card_style(scope: Option<&NorelScope>, style: &StyleSpec) -> CardStyle {
    if let Some(sc) = scope {
        if let Some(cs) = sc.card_style {
            return cs;
        }
        if let Some(policy) = sc.surface_policy {
            return match policy {
                SurfacePolicy::Hairline => CardStyle::HairlineBox,
                SurfacePolicy::TonalElevation => CardStyle::BorderlessTonal,
                SurfacePolicy::TranslucentBackdrop => CardStyle::SpecularGlass,
            };
        }
    }
    style.card_style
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
            .min_h(px(16.0))
            .bg(color)
            .into_any_element(),
        (DividerOrientation::Vertical, DividerStyle::Dashed) => div()
            .flex_shrink_0()
            .w(px(thickness))
            .h_full()
            .min_h(px(16.0))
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
        let preset = active_design_preset(cx);
        let style = &preset.style;
        let colors = &style.colors;
        let translucent = active_surface_bg(SurfaceLevel::Default, cx).a < 255;
        let card_style = resolve_card_style(self.scope.as_ref(), style);
        let thickness = self
            .thickness_px
            .unwrap_or_else(|| default_divider_thickness(card_style));
        let border_alpha = if translucent {
            style.backdrop_alpha.border_alpha
        } else {
            1.0
        };
        let line_color = if let Some(accent) = self.scope.and_then(|s| s.accent_override) {
            color_with_alpha(accent, 0.55 * border_alpha)
        } else if card_style == CardStyle::HardOffsetCard {
            rgba_to_hsla(colors.outline)
        } else if card_style == CardStyle::BeveledChassis {
            color_with_alpha(colors.outline, 0.65)
        } else {
            color_with_alpha(colors.outline_variant, border_alpha)
        };

        if self.orientation == DividerOrientation::Horizontal
            && let Some(label) = self.label
        {
            let heading_font = active_heading_font(cx);
            let is_swiss = card_style == CardStyle::HardOffsetCard;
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
                    thickness,
                    line_color,
                ))
                .child(
                    div()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .when(style.use_serif_headings, |d| d.font_family(heading_font))
                        .text_size(px(style.typography.caption_px.max(11.0)))
                        .font_weight(if is_swiss {
                            FontWeight::BOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(if is_swiss {
                            rgba_to_hsla(colors.on_surface)
                        } else {
                            rgba_to_hsla(colors.on_surface_muted)
                        })
                        .child(label),
                )
                .child(render_line_segment(
                    DividerOrientation::Horizontal,
                    self.divider_style,
                    thickness,
                    line_color,
                ));
            row.style().refine(&self.style);
            return row.into_any_element();
        }

        let mut wrapper = match self.orientation {
            DividerOrientation::Horizontal => div().w_full().min_w(px(0.0)).flex().items_center(),
            DividerOrientation::Vertical => div()
                .flex_shrink_0()
                .h_full()
                .min_h(px(16.0))
                .flex()
                .items_stretch(),
        }
        .child(render_line_segment(
            self.orientation,
            self.divider_style,
            thickness,
            line_color,
        ));
        wrapper.style().refine(&self.style);
        wrapper.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dash_segments_tile_cleanly_and_clip_tail_without_overflow() {
        assert!(compute_dash_segments(0.0, DASH_LENGTH_PX, DASH_GAP_PX).is_empty());
        assert!(compute_dash_segments(f32::NAN, DASH_LENGTH_PX, DASH_GAP_PX).is_empty());

        let segs = compute_dash_segments(24.0, 6.0, 4.0);
        assert_eq!(segs, vec![(0.0, 6.0), (10.0, 6.0), (20.0, 4.0)]);
        for &(offset, len) in &segs {
            assert!(offset >= 0.0 && offset + len <= 24.0 + 1e-4);
        }
    }

    #[test]
    fn divider_defaults_and_builders_match_contract() {
        assert_eq!(default_divider_thickness(CardStyle::HairlineBox), 1.0);
        assert_eq!(default_divider_thickness(CardStyle::BeveledChassis), 1.0);
        assert_eq!(default_divider_thickness(CardStyle::HardOffsetCard), 2.0);

        let d = NorelDivider::horizontal()
            .dashed()
            .label("Section")
            .thickness(2.0);
        assert_eq!(d.orientation, DividerOrientation::Horizontal);
        assert_eq!(d.divider_style, DividerStyle::Dashed);
        assert_eq!(d.label.as_deref(), Some("Section"));
        assert_eq!(d.thickness_px, Some(2.0));

        let v = NorelDivider::vertical().dashed();
        assert_eq!(v.orientation, DividerOrientation::Vertical);
        assert_eq!(v.divider_style, DividerStyle::Dashed);
    }
}
