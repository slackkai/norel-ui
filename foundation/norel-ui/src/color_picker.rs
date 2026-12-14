//! Eight-language color picker wrapping upstream `gpui-component` [`ColorPicker`]'s compact
//! swatch trigger inside the shared [`crate::picker_style`] frame, with a mono uppercase hex
//! readout and an optional live WCAG contrast pill against the active surface.
//!
//! Popover chrome is upstream/theme-projected (no restyle hook, documented limitation).

use gpui_kit::component::color_picker::{ColorPicker, ColorPickerState};
use gpui_kit::component::{Sizable, Size, StyleSized as _, h_flex, v_flex};
use gpui_kit::{
    Anchor, App, Entity, Focusable as _, Hsla, IntoElement, ParentElement as _, Refineable as _,
    RenderOnce, SharedString, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
    px, rems,
};
use norel_design::color::RgbaColor;
use norel_design::spec::{InputStyle, NorelScope};

use crate::badge::{NorelBadge, NorelBadgeVariant};
use crate::datetime::resolve_field_frame;
use crate::extras_style::field_label_typography;
use crate::picker_style::render_picker_frame;
use crate::theme_bridge::{norel_mono_font, rgba_to_hsla};

/// Converts a GPUI [`Hsla`] into an 8-bit [`RgbaColor`] (channels clamped to `0..=1`).
pub(crate) fn hsla_to_rgba(c: Hsla) -> RgbaColor {
    let rgb = c.to_rgb();
    let ch = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    RgbaColor::rgba(ch(rgb.r), ch(rgb.g), ch(rgb.b), ch(rgb.a))
}

/// WCAG 2.1 grade for a contrast `ratio`:
/// `>= 7.0` AAA · `>= 4.5` AA · `>= 3.0` AA Large · otherwise Fail.
pub(crate) fn contrast_grade(ratio: f64) -> (&'static str, NorelBadgeVariant) {
    if ratio >= 7.0 {
        ("AAA", NorelBadgeVariant::Success)
    } else if ratio >= 4.5 {
        ("AA", NorelBadgeVariant::Success)
    } else if ratio >= 3.0 {
        ("AA Large", NorelBadgeVariant::Warning)
    } else {
        ("Fail", NorelBadgeVariant::Danger)
    }
}

/// `(swatch_size, pad_rems)` for a field of `size`: one size step down plus a rem-based inset
/// so `swatch + 2 * pad == input_h(size)` (`2.75 / 2 / 1.5 / 1.25rem` for
/// `Large / Medium / Small / XSmall`), keeping the frame exactly as tall as date/time triggers.
pub(crate) fn swatch_metrics(size: Size) -> (Size, f32) {
    match size {
        Size::Large => (Size::Medium, 0.375),
        Size::Medium => (Size::Small, 0.375),
        Size::XSmall => (Size::XSmall, 0.125),
        _ => (Size::XSmall, 0.25),
    }
}

/// Eight-language framed color picker (compact swatch + hex readout + optional WCAG pill).
#[derive(IntoElement)]
pub struct NorelColorPicker {
    state: Entity<ColorPickerState>,
    label: Option<SharedString>,
    featured: Option<Vec<Hsla>>,
    show_hex: bool,
    contrast_against_surface: bool,
    anchor: Anchor,
    size: Option<Size>,
    disabled: bool,
    input_style_override: Option<InputStyle>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelColorPicker {
    /// Creates a color picker bound to an upstream [`ColorPickerState`].
    #[must_use]
    pub fn new(state: &Entity<ColorPickerState>) -> Self {
        Self {
            state: state.clone(),
            label: None,
            featured: None,
            show_hex: true,
            contrast_against_surface: false,
            anchor: Anchor::TopLeft,
            size: None,
            disabled: false,
            input_style_override: None,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Visible caption above the frame, also used as the accessibility label.
    #[must_use]
    pub fn label(mut self, l: impl Into<SharedString>) -> Self {
        self.label = Some(l.into());
        self
    }

    /// Featured swatches listed at the top of the popover palette.
    #[must_use]
    pub fn featured_colors(mut self, c: Vec<Hsla>) -> Self {
        self.featured = Some(c);
        self
    }

    /// Shows the mono uppercase `#RRGGBB` readout (default `true`).
    #[must_use]
    pub fn show_hex(mut self, on: bool) -> Self {
        self.show_hex = on;
        self
    }

    /// Shows a live WCAG contrast pill against the active surface (default `false`).
    #[must_use]
    pub fn contrast_pill(mut self, on: bool) -> Self {
        self.contrast_against_surface = on;
        self
    }

    /// Anchor corner of the popover palette (default [`Anchor::TopLeft`]).
    #[must_use]
    pub fn anchor(mut self, a: Anchor) -> Self {
        self.anchor = a;
        self
    }

    /// Disables user interaction with the color picker trigger.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets an explicit [`Size`] instead of tracking the preset density.
    #[must_use]
    pub fn size(mut self, s: Size) -> Self {
        self.size = Some(s);
        self
    }

    /// Overrides the preset's [`InputStyle`] for the frame.
    #[must_use]
    pub fn input_style(mut self, s: InputStyle) -> Self {
        self.input_style_override = Some(s);
        self
    }

    /// Applies an optional local [`NorelScope`] override.
    #[must_use]
    pub fn scope(mut self, s: NorelScope) -> Self {
        self.scope = Some(s);
        self
    }
}

impl Styled for NorelColorPicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Sizable for NorelColorPicker {
    fn with_size(self, size: impl Into<Size>) -> Self {
        self.size(size.into())
    }
}

impl RenderOnce for NorelColorPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let fh = self.state.read(cx).focus_handle(cx);
        let value = self.state.read(cx).value();
        let f = resolve_field_frame(
            self.scope,
            (self.size, self.input_style_override),
            &fh,
            self.disabled,
            window,
            cx,
        );
        let st = &f.preset.style;
        let a11y = self.label.clone().unwrap_or_else(|| "Color".into());
        let (swatch_size, pad) = swatch_metrics(f.size);
        let swatch = if self.disabled {
            div()
                .size(rems(match swatch_size {
                    Size::Large => 2.75,
                    Size::Medium => 2.0,
                    Size::Small => 1.25,
                    _ => 1.0,
                }))
                .rounded(px(st.radius.sm))
                .bg(value
                    .unwrap_or_else(|| rgba_to_hsla(st.colors.surfaces.surface_container_high)))
                .border_1()
                .border_color(rgba_to_hsla(st.colors.outline_variant))
                .into_any_element()
        } else {
            ColorPicker::new(&self.state)
                .with_size(swatch_size)
                .anchor(self.anchor)
                .accessibility_label(a11y)
                .when_some(self.featured, |c, colors| c.featured_colors(colors))
                .into_any_element()
        };
        let hex = self.show_hex.then(|| {
            let (text, color) = match value {
                Some(v) => (
                    hsla_to_rgba(v).to_hex_rgb().to_uppercase(),
                    st.colors.on_surface,
                ),
                None => ("—".to_owned(), st.colors.on_surface_muted),
            };
            div()
                .font_family(norel_mono_font(cx))
                .text_size(px(st.typography.mono_px))
                .text_color(rgba_to_hsla(color))
                .child(text)
        });
        let pill = value.filter(|_| self.contrast_against_surface).map(|v| {
            let ratio = hsla_to_rgba(v).contrast_ratio(st.colors.surfaces.surface);
            let (grade, variant) = contrast_grade(ratio);
            NorelBadge::new(format!("{grade} {ratio:.1}:1"))
                .small()
                .variant(variant)
                .when_some(self.scope, |b, s| b.scope(s))
        });
        // Inset chip: one-step-smaller swatch centred in an `input_h` row (the exact height of
        // the `TimeField` / `DatePicker` triggers) with a matching leading inset, instead of a
        // swatch slab bleeding into the frame rim.
        let row = h_flex()
            .w_full()
            .input_h(f.size)
            .items_center()
            .gap(px(st.spacing.sm))
            .px(rems(pad))
            .child(swatch)
            .when_some(hex, |r, h| r.child(h))
            .when_some(pill, |r, p| r.child(div().ml_auto().child(p)));

        let Some(label) = self.label else {
            return render_picker_frame(f.visual, f.fg, self.disabled, self.style, row)
                .into_any_element();
        };
        let scope = self.scope.unwrap_or_default();
        let (label_px, label_weight) = field_label_typography(st, &scope);
        let caption = div()
            .text_size(px(label_px))
            .font_weight(label_weight)
            .text_color(f.fg)
            .child(label);
        let frame = render_picker_frame(
            f.visual,
            f.fg,
            self.disabled,
            StyleRefinement::default(),
            row,
        );
        let mut col = v_flex().gap(px(st.spacing.xs)).child(caption).child(frame);
        col.style().refine(&self.style);
        col.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Rgba, hsla};

    use super::*;

    fn rgb_hex(hex: u32) -> Hsla {
        Hsla::from(Rgba {
            r: ((hex >> 16) & 0xFF) as f32 / 255.0,
            g: ((hex >> 8) & 0xFF) as f32 / 255.0,
            b: (hex & 0xFF) as f32 / 255.0,
            a: 1.0,
        })
    }

    #[test]
    fn contrast_grade_thresholds_match_wcag() {
        assert_eq!(contrast_grade(21.0), ("AAA", NorelBadgeVariant::Success));
        assert_eq!(contrast_grade(7.0), ("AAA", NorelBadgeVariant::Success));
        assert_eq!(contrast_grade(6.99), ("AA", NorelBadgeVariant::Success));
        assert_eq!(contrast_grade(4.5), ("AA", NorelBadgeVariant::Success));
        assert_eq!(
            contrast_grade(4.49),
            ("AA Large", NorelBadgeVariant::Warning)
        );
        assert_eq!(
            contrast_grade(3.0),
            ("AA Large", NorelBadgeVariant::Warning)
        );
        assert_eq!(contrast_grade(2.99), ("Fail", NorelBadgeVariant::Danger));
        assert_eq!(contrast_grade(1.0), ("Fail", NorelBadgeVariant::Danger));
    }

    #[test]
    fn swatch_metrics_fill_input_height_exactly() {
        // Upstream rem heights: `input_h` = h_11 / h_8 / h_6 / h_5, `size_with` = 11 / 8 / 5 / 4.
        let input = |s: Size| match s {
            Size::Large => 2.75,
            Size::Medium => 2.0,
            Size::Small => 1.5,
            _ => 1.25,
        };
        let swatch = |s: Size| match s {
            Size::Large => 2.75,
            Size::Medium => 2.0,
            Size::Small => 1.25,
            _ => 1.0,
        };
        for size in [Size::Large, Size::Medium, Size::Small, Size::XSmall] {
            let (sw, pad) = swatch_metrics(size);
            let total = swatch(sw) + 2.0 * pad;
            assert!((total - input(size)).abs() < 1e-6, "{size:?}: {total}");
            assert!(pad > 0.0);
        }
    }

    #[test]
    fn hsla_to_rgba_round_trips_black_white_and_brand_blue() {
        let near = |a: u8, b: u8| a.abs_diff(b) <= 1;
        let black = hsla_to_rgba(hsla(0.0, 0.0, 0.0, 1.0));
        assert_eq!(black, RgbaColor::rgb(0, 0, 0));
        let white = hsla_to_rgba(hsla(0.0, 0.0, 1.0, 1.0));
        assert_eq!(white, RgbaColor::rgb(255, 255, 255));
        let blue = hsla_to_rgba(rgb_hex(0x33_66_CC));
        assert!(
            near(blue.r, 0x33) && near(blue.g, 0x66) && near(blue.b, 0xCC),
            "{blue:?}"
        );
        assert_eq!(blue.a, 255);
        assert_eq!(blue.to_hex_rgb().len(), 7);
        let clear = hsla_to_rgba(hsla(0.5, 0.5, 0.5, 0.0));
        assert_eq!(clear.a, 0);
        let ratio = white.contrast_ratio(black);
        assert_eq!(contrast_grade(ratio).0, "AAA");
    }
}
