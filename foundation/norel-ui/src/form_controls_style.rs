//! Pure 6-style visual resolvers and shared option copy renderer for
//! [`crate::form_controls::NorelCheckbox`] and [`crate::form_controls::NorelRadioGroup`],
//! driven strictly by [`CardStyle`] and [`StyleSpec`].

use gpui_kit::{
    BoxShadow, Hsla, IntoElement, ParentElement as _, SharedString, Styled as _, div,
    prelude::FluentBuilder as _, px, relative,
};
use norel_design::color::RgbaColor;
use norel_design::pal::BackdropCapability;
use norel_design::spec::{CardStyle, Density, NorelScope, StyleSpec, SurfaceLevel};

use crate::theme_bridge::{color_with_alpha, hard_offset_box_shadow, rgba_to_hsla};

#[path = "form_controls_indicators.rs"]
mod indicators;

#[cfg(test)]
pub(crate) use indicators::{lerp_hsla, lerp_opt_hsla};
pub(crate) use indicators::{render_checkbox_box, render_radio_indicator};

/// Resolved paint and geometry parameters for a checkbox indicator box.
#[derive(Clone, Debug)]
pub(crate) struct CheckboxVisual {
    pub box_px: f32,
    pub glyph_px: f32,
    pub radius_px: f32,
    pub border_px: f32,
    pub bg: Hsla,
    pub hover_bg: Hsla,
    pub border_color: Hsla,
    pub hover_border_color: Hsla,
    pub glyph_color: Hsla,
    pub top_overlay: Option<Hsla>,
    pub bottom_lip: Option<Hsla>,
    pub shadows: Vec<BoxShadow>,
}

/// Resolved paint and geometry parameters for a radio indicator ring.
#[derive(Clone, Debug)]
pub(crate) struct RadioVisual {
    pub outer_px: f32,
    pub dot_px: f32,
    pub radius_px: f32,
    pub dot_radius_px: f32,
    pub border_px: f32,
    pub bg: Hsla,
    pub hover_bg: Hsla,
    pub border_color: Hsla,
    pub hover_border_color: Hsla,
    pub dot_color: Hsla,
    pub top_overlay: Option<Hsla>,
    pub shadows: Vec<BoxShadow>,
}

struct ControlPalette<'a> {
    style: &'a StyleSpec,
    translucent: bool,
    box_px: f32,
    accent_rgb: RgbaColor,
    accent: Hsla,
    on_accent: Hsla,
    outline: Hsla,
}

impl<'a> ControlPalette<'a> {
    fn from_spec(style: &'a StyleSpec, scope: NorelScope, backdrop: BackdropCapability) -> Self {
        let colors = &style.colors;
        let translucent = backdrop.is_translucent();
        let accent_rgb = scope.accent_override.unwrap_or(colors.primary);
        let alpha = if translucent {
            style.backdrop_alpha.border_alpha
        } else {
            1.0
        };
        let box_px = match scope.density.unwrap_or(style.density) {
            Density::Compact => 16.0,
            Density::Standard => 18.0,
            Density::Comfortable => 20.0,
        };
        Self {
            style,
            translucent,
            box_px,
            accent_rgb,
            accent: rgba_to_hsla(accent_rgb),
            on_accent: rgba_to_hsla(colors.on_primary),
            outline: color_with_alpha(colors.outline, alpha),
        }
    }

    fn surface(&self, level: SurfaceLevel) -> Hsla {
        rgba_to_hsla(self.style.surface_bg_for_backdrop(level, self.translucent))
    }

    fn opaque_surface(&self, level: SurfaceLevel) -> Hsla {
        rgba_to_hsla(self.style.surface_bg_for_backdrop(level, false))
    }

    fn hard_shadow(&self) -> BoxShadow {
        let alpha = if self.style.mode.is_dark() { 0.88 } else { 1.0 };
        hard_offset_box_shadow(2.0, color_with_alpha(self.style.colors.outline, alpha))
    }

    fn glass_sheen(&self) -> Hsla {
        if self.style.specular_rim_alpha > 0.0 {
            color_with_alpha(
                self.style.specular_rim_color,
                self.style.specular_rim_alpha * 0.85,
            )
        } else if self.style.mode.is_dark() {
            color_with_alpha(RgbaColor::from_hex(0xE6_EE_FF), 0.18)
        } else {
            color_with_alpha(RgbaColor::from_hex(0xFF_FF_FF), 0.72)
        }
    }

    fn tint_overlay(&self, hex: u32, dark_a: f32, light_a: f32) -> Hsla {
        let a = if self.style.mode.is_dark() {
            dark_a
        } else {
            light_a
        };
        color_with_alpha(RgbaColor::from_hex(hex), a)
    }
}

/// Resolves 6-language checkbox box visuals purely from `style.card_style` and `scope`.
#[must_use]
pub(crate) fn resolve_checkbox_visual(
    style: &StyleSpec,
    active: bool,
    scope: NorelScope,
    backdrop: BackdropCapability,
) -> CheckboxVisual {
    let p = ControlPalette::from_spec(style, scope, backdrop);
    let card_style = scope.card_style.unwrap_or(style.card_style);
    let r = |d: f32| scope.radius_override.unwrap_or(d);
    let pick = |on: Hsla, off: Hsla| if active { on } else { off };
    let active_hover = p.accent.opacity(0.92);
    let base = CheckboxVisual {
        box_px: p.box_px,
        glyph_px: (p.box_px - 6.0).max(10.0),
        radius_px: r(3.0),
        border_px: 1.0,
        bg: pick(p.accent, p.surface(SurfaceLevel::Lowest)),
        hover_bg: pick(active_hover, color_with_alpha(p.accent_rgb, 0.10)),
        border_color: pick(p.accent, p.outline),
        hover_border_color: p.accent,
        glyph_color: p.on_accent,
        top_overlay: None,
        bottom_lip: None,
        shadows: Vec::new(),
    };
    match card_style {
        CardStyle::HairlineBox => base,
        CardStyle::BorderlessTonal => CheckboxVisual {
            radius_px: r(6.0),
            border_px: if active { 0.0 } else { 1.0 },
            bg: pick(p.accent, p.surface(SurfaceLevel::Highest)),
            hover_bg: pick(active_hover, rgba_to_hsla(style.colors.primary_container)),
            border_color: pick(
                Hsla::transparent_black(),
                color_with_alpha(style.colors.outline, 0.55),
            ),
            ..base
        },
        CardStyle::EditorialRule => CheckboxVisual {
            radius_px: r(2.0),
            border_px: 1.5,
            bg: pick(
                color_with_alpha(p.accent_rgb, 0.12),
                Hsla::transparent_black(),
            ),
            hover_bg: color_with_alpha(p.accent_rgb, 0.18),
            glyph_color: p.accent,
            ..base
        },
        CardStyle::SpecularGlass => CheckboxVisual {
            radius_px: r(5.0),
            bg: pick(p.accent, p.surface(SurfaceLevel::Low)),
            hover_bg: pick(active_hover, p.surface(SurfaceLevel::High)),
            top_overlay: Some(p.glass_sheen()),
            ..base
        },
        CardStyle::BeveledChassis => CheckboxVisual {
            radius_px: r(4.0),
            hover_bg: pick(active_hover, p.surface(SurfaceLevel::Low)),
            top_overlay: Some(pick(
                p.tint_overlay(0xFF_FF_FF, 0.20, 0.48),
                p.tint_overlay(0x00_00_00, 0.34, 0.14),
            )),
            bottom_lip: active.then(|| p.tint_overlay(0x00_00_00, 0.45, 0.24)),
            ..base
        },
        CardStyle::HardOffsetCard => {
            let tint = if style.mode.is_dark() {
                RgbaColor::from_hex(0xFF_FF_FF)
            } else {
                RgbaColor::from_hex(0x00_00_00)
            };
            let opaque_active_hover = rgba_to_hsla(p.accent_rgb.blend(tint, 0.10).with_alpha(255));
            CheckboxVisual {
                radius_px: r(0.0),
                border_px: 2.0,
                bg: pick(p.accent.alpha(1.0), p.opaque_surface(SurfaceLevel::Canvas)),
                hover_bg: pick(opaque_active_hover, p.opaque_surface(SurfaceLevel::High)),
                border_color: rgba_to_hsla(style.colors.outline),
                shadows: vec![p.hard_shadow()],
                ..base
            }
        }
    }
}

/// Resolves 6-language radio indicator visuals purely from `style.card_style` and `scope`.
#[must_use]
pub(crate) fn resolve_radio_visual(
    style: &StyleSpec,
    selected: bool,
    scope: NorelScope,
    backdrop: BackdropCapability,
) -> RadioVisual {
    let p = ControlPalette::from_spec(style, scope, backdrop);
    let card_style = scope.card_style.unwrap_or(style.card_style);
    let dot_px = (p.box_px * 0.44).round().max(6.0);
    let base = RadioVisual {
        outer_px: p.box_px,
        dot_px,
        radius_px: 999.0,
        dot_radius_px: 999.0,
        border_px: if selected { 1.5 } else { 1.0 },
        bg: p.surface(SurfaceLevel::Lowest),
        hover_bg: color_with_alpha(p.accent_rgb, 0.08),
        border_color: if selected { p.accent } else { p.outline },
        hover_border_color: p.accent,
        dot_color: p.accent,
        top_overlay: None,
        shadows: Vec::new(),
    };
    match card_style {
        CardStyle::HairlineBox => base,
        CardStyle::BorderlessTonal => RadioVisual {
            border_px: if selected { 2.0 } else { 1.0 },
            bg: if selected {
                rgba_to_hsla(style.colors.primary_container)
            } else {
                p.surface(SurfaceLevel::Highest)
            },
            hover_bg: rgba_to_hsla(style.colors.primary_container),
            border_color: if selected {
                p.accent
            } else {
                color_with_alpha(style.colors.outline, 0.55)
            },
            ..base
        },
        CardStyle::EditorialRule => RadioVisual {
            border_px: 1.5,
            bg: Hsla::transparent_black(),
            hover_bg: color_with_alpha(p.accent_rgb, 0.10),
            ..base
        },
        CardStyle::SpecularGlass => RadioVisual {
            bg: p.surface(SurfaceLevel::Low),
            hover_bg: p.surface(SurfaceLevel::High),
            top_overlay: Some(p.glass_sheen()),
            ..base
        },
        CardStyle::BeveledChassis => RadioVisual {
            dot_px: (dot_px - 1.0).max(6.0),
            radius_px: scope.radius_override.unwrap_or(5.0),
            border_px: 1.0,
            hover_bg: p.surface(SurfaceLevel::Low),
            top_overlay: Some(p.tint_overlay(0x00_00_00, 0.34, 0.14)),
            ..base
        },
        CardStyle::HardOffsetCard => RadioVisual {
            radius_px: scope.radius_override.unwrap_or(0.0),
            dot_radius_px: 0.0,
            border_px: 2.0,
            bg: p.opaque_surface(SurfaceLevel::Canvas),
            hover_bg: p.opaque_surface(SurfaceLevel::High),
            border_color: rgba_to_hsla(style.colors.outline),
            shadows: vec![p.hard_shadow()],
            ..base
        },
    }
}

pub(crate) fn render_option_copy(
    label: Option<SharedString>,
    description: Option<SharedString>,
    body_px: f32,
    caption_px: f32,
    label_fg: Hsla,
    desc_fg: Hsla,
) -> Option<impl IntoElement> {
    if label.is_none() && description.is_none() {
        return None;
    }
    Some(
        div()
            .flex()
            .flex_col()
            .min_w(px(0.0))
            .gap(px(2.0))
            .when_some(label, |this, text| {
                this.child(
                    div()
                        .text_size(px(body_px))
                        .line_height(relative(1.35))
                        .text_color(label_fg)
                        .child(text),
                )
            })
            .when_some(description, |this, text| {
                this.child(
                    div()
                        .text_size(px(caption_px))
                        .line_height(relative(1.35))
                        .text_color(desc_fg)
                        .child(text),
                )
            }),
    )
}

#[cfg(test)]
mod tests {
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::DesignPreset;
    use norel_design::spec::ThemeMode;

    use super::*;

    #[test]
    fn hard_offset_controls_force_opaque_fill_under_translucent_mica() {
        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        let atmo = DesignPreset::atmosphere(ThemeMode::Dark, win11);
        let scope = NorelScope::new().with_card_style(CardStyle::HardOffsetCard);

        for active in [false, true] {
            let cb = resolve_checkbox_visual(&atmo.style, active, scope, BackdropCapability::Mica);
            assert!(
                !cb.shadows.is_empty()
                    && (cb.bg.a - 1.0).abs() < 1e-4
                    && (cb.hover_bg.a - 1.0).abs() < 1e-4
            );
            let rd = resolve_radio_visual(&atmo.style, active, scope, BackdropCapability::Mica);
            assert!(
                !rd.shadows.is_empty()
                    && (rd.bg.a - 1.0).abs() < 1e-4
                    && (rd.hover_bg.a - 1.0).abs() < 1e-4
            );
        }
    }
}
