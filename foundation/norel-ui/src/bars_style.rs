//! Pure 6-style visual resolvers for [`crate::bars::NorelToolbar`] and
//! [`crate::bars::NorelStatusBar`], driven strictly by [`CardStyle`] and [`StyleSpec`].

use gpui_kit::{BoxShadow, Hsla};
use norel_design::color::RgbaColor;
use norel_design::pal::BackdropCapability;
use norel_design::spec::{CardStyle, Density, NorelScope, StyleSpec, SurfaceLevel};

use crate::theme_bridge::{color_with_alpha, hard_offset_box_shadow, rgba_to_hsla};

/// Border treatment resolved for [`crate::bars::NorelToolbar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToolbarBorder {
    None,
    All1,
    All2,
    Bottom1,
}

/// Complete 6-style chrome tokens for [`crate::bars::NorelToolbar`].
#[derive(Clone, Debug)]
pub(crate) struct ToolbarVisual {
    pub bg: Hsla,
    pub radius_px: f32,
    pub border: ToolbarBorder,
    pub border_color: Hsla,
    pub top_overlay: Option<Hsla>,
    pub bottom_lip: Option<Hsla>,
    pub shadows: Vec<BoxShadow>,
}

/// Complete 6-style chrome tokens for [`crate::bars::NorelStatusBar`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct StatusBarVisual {
    pub bg: Hsla,
    pub min_h_px: f32,
    pub top_border_px: f32,
    pub border_color: Hsla,
    pub top_sheen: Option<Hsla>,
}

fn bar_glass_sheen(style: &StyleSpec) -> Hsla {
    if style.specular_rim_alpha > 0.0 {
        color_with_alpha(style.specular_rim_color, style.specular_rim_alpha * 0.85)
    } else if style.mode.is_dark() {
        color_with_alpha(RgbaColor::from_hex(0xE6_EE_FF), 0.16)
    } else {
        color_with_alpha(RgbaColor::from_hex(0xFF_FF_FF), 0.72)
    }
}

/// Resolves 6-language toolbar surface, radius, border, highlight, and shadow tokens.
#[must_use]
pub(crate) fn resolve_toolbar_visual(
    style: &StyleSpec,
    bordered: bool,
    scope: NorelScope,
    backdrop: BackdropCapability,
) -> ToolbarVisual {
    let colors = &style.colors;
    let card_style = scope.card_style.unwrap_or(style.card_style);
    let translucent = backdrop.is_translucent();
    let alpha = if translucent {
        style.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let surface = |lvl| rgba_to_hsla(style.surface_bg_for_backdrop(lvl, translucent));
    let show_border = scope.show_border.unwrap_or(bordered);
    let hairline = color_with_alpha(colors.outline_variant, alpha);
    let solid = color_with_alpha(colors.outline, alpha);

    let base = ToolbarVisual {
        bg: surface(SurfaceLevel::Low),
        radius_px: scope.radius_override.unwrap_or(style.radius.md),
        border: if show_border {
            ToolbarBorder::All1
        } else {
            ToolbarBorder::None
        },
        border_color: hairline,
        top_overlay: None,
        bottom_lip: None,
        shadows: Vec::new(),
    };
    match card_style {
        CardStyle::HairlineBox => base,
        CardStyle::BorderlessTonal => ToolbarVisual {
            bg: surface(SurfaceLevel::Default),
            radius_px: scope.radius_override.unwrap_or(style.radius.lg.min(16.0)),
            border: if scope.show_border == Some(true) {
                ToolbarBorder::All1
            } else {
                ToolbarBorder::None
            },
            ..base
        },
        CardStyle::EditorialRule => ToolbarVisual {
            bg: surface(SurfaceLevel::Canvas),
            radius_px: scope.radius_override.unwrap_or(0.0),
            border: if show_border {
                ToolbarBorder::Bottom1
            } else {
                ToolbarBorder::None
            },
            ..base
        },
        CardStyle::SpecularGlass => ToolbarVisual {
            radius_px: scope.radius_override.unwrap_or(10.0),
            top_overlay: Some(bar_glass_sheen(style)),
            ..base
        },
        CardStyle::BeveledChassis => ToolbarVisual {
            radius_px: scope.radius_override.unwrap_or(6.0),
            border_color: solid,
            top_overlay: Some(color_with_alpha(
                RgbaColor::from_hex(0xFF_FF_FF),
                if style.mode.is_dark() { 0.14 } else { 0.65 },
            )),
            bottom_lip: Some(color_with_alpha(
                RgbaColor::from_hex(0x00_00_00),
                if style.mode.is_dark() { 0.42 } else { 0.18 },
            )),
            ..base
        },
        CardStyle::HardOffsetCard => toolbar_hard_offset(style, show_border, scope, base),
    }
}

fn toolbar_hard_offset(
    style: &StyleSpec,
    show_border: bool,
    scope: NorelScope,
    base: ToolbarVisual,
) -> ToolbarVisual {
    let colors = &style.colors;
    let shadow_alpha = if style.mode.is_dark() { 0.88 } else { 1.0 };
    ToolbarVisual {
        bg: rgba_to_hsla(style.surface_bg_for_backdrop(SurfaceLevel::Canvas, false)),
        radius_px: scope.radius_override.unwrap_or(0.0),
        border: if show_border {
            ToolbarBorder::All2
        } else {
            ToolbarBorder::None
        },
        border_color: rgba_to_hsla(colors.outline),
        shadows: if show_border {
            vec![hard_offset_box_shadow(
                2.0,
                color_with_alpha(colors.outline, shadow_alpha),
            )]
        } else {
            Vec::new()
        },
        ..base
    }
}

/// Resolves 6-language compact bottom status bar height (`26–30px`), surface, and top rule tokens.
#[must_use]
pub(crate) fn resolve_status_bar_visual(
    style: &StyleSpec,
    scope: NorelScope,
    backdrop: BackdropCapability,
) -> StatusBarVisual {
    let colors = &style.colors;
    let card_style = scope.card_style.unwrap_or(style.card_style);
    let translucent = backdrop.is_translucent();
    let alpha = if translucent {
        style.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let surface = |lvl| rgba_to_hsla(style.surface_bg_for_backdrop(lvl, translucent));
    let min_h_px = match scope.density.unwrap_or(style.density) {
        Density::Compact => 26.0,
        Density::Standard => 28.0,
        Density::Comfortable => 30.0,
    };
    let hairline = color_with_alpha(colors.outline_variant, alpha);
    match card_style {
        CardStyle::HairlineBox => StatusBarVisual {
            bg: surface(SurfaceLevel::Low),
            min_h_px,
            top_border_px: 1.0,
            border_color: hairline,
            top_sheen: None,
        },
        CardStyle::BorderlessTonal => StatusBarVisual {
            bg: surface(SurfaceLevel::Default),
            min_h_px,
            top_border_px: if scope.show_border == Some(true) {
                1.0
            } else {
                0.0
            },
            border_color: hairline,
            top_sheen: None,
        },
        CardStyle::EditorialRule => StatusBarVisual {
            bg: surface(SurfaceLevel::Canvas),
            min_h_px,
            top_border_px: 1.0,
            border_color: hairline,
            top_sheen: None,
        },
        CardStyle::SpecularGlass => StatusBarVisual {
            bg: surface(SurfaceLevel::Low),
            min_h_px,
            top_border_px: 1.0,
            border_color: hairline,
            top_sheen: Some(bar_glass_sheen(style)),
        },
        CardStyle::BeveledChassis => StatusBarVisual {
            bg: surface(SurfaceLevel::Lowest),
            min_h_px,
            top_border_px: 1.0,
            border_color: color_with_alpha(colors.outline, alpha),
            top_sheen: Some(color_with_alpha(
                RgbaColor::from_hex(0xFF_FF_FF),
                if style.mode.is_dark() { 0.10 } else { 0.50 },
            )),
        },
        CardStyle::HardOffsetCard => StatusBarVisual {
            bg: surface(SurfaceLevel::Canvas),
            min_h_px,
            top_border_px: 2.0,
            border_color: rgba_to_hsla(colors.outline),
            top_sheen: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignPreset, SeedColor};
    use norel_design::spec::ThemeMode;

    use super::*;

    #[test]
    fn bars_resolve_all_six_styles_and_density_heights() {
        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        let presets = [
            DesignPreset::precision(ThemeMode::Dark),
            DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo),
            DesignPreset::paper(ThemeMode::Light),
            DesignPreset::atmosphere(ThemeMode::Dark, win11),
            DesignPreset::tactile(ThemeMode::Light),
            DesignPreset::swiss(ThemeMode::Light),
        ];
        for preset in &presets {
            let tb = resolve_toolbar_visual(
                &preset.style,
                true,
                NorelScope::new(),
                BackdropCapability::Opaque,
            );
            let sb = resolve_status_bar_visual(
                &preset.style,
                NorelScope::new(),
                BackdropCapability::Opaque,
            );
            assert!(sb.min_h_px >= 26.0 && sb.min_h_px <= 30.0);
            assert!(tb.radius_px >= 0.0);
        }

        let swiss_tb = resolve_toolbar_visual(
            &presets[5].style,
            true,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );
        assert_eq!(swiss_tb.border, ToolbarBorder::All2);
        assert_eq!(swiss_tb.shadows.len(), 1);

        let swiss_sb = resolve_status_bar_visual(
            &presets[5].style,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );
        assert!((swiss_sb.top_border_px - 2.0).abs() < 1e-5);

        let mica_hard_tb = resolve_toolbar_visual(
            &presets[3].style,
            true,
            NorelScope::new().with_card_style(CardStyle::HardOffsetCard),
            BackdropCapability::Mica,
        );
        assert!((mica_hard_tb.bg.a - 1.0).abs() < 1e-4 && !mica_hard_tb.shadows.is_empty());
    }
}
