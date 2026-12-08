//! Pure 6-paradigm visual token resolution for [`crate::input_frame::NorelInputFrame`].
//!
//! Supports `CrispBox`, `FilledPill`, `UnderlineRule`, `GlassField`,
//! `RecessedWell` (Tactile), and `BoldGridBox` (Swiss).

use gpui_kit::component::Size;
use gpui_kit::{BoxShadow, Hsla};
use norel_design::color::RgbaColor;
use norel_design::pal::BackdropCapability;
use norel_design::spec::{InputStyle, NorelScope, StyleSpec, SurfaceLevel};

use crate::theme_bridge::{color_with_alpha, hard_offset_box_shadow, rgba_to_hsla};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum FrameBorder {
    All1(Hsla),
    All2(Hsla),
    BottomOnly {
        thickness_px: f32,
        pad_bottom_px: f32,
        color: Hsla,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct InputFrameVisual {
    pub bg: Option<RgbaColor>,
    pub radius_px: f32,
    pub border: FrameBorder,
    pub extra_px: f32,
    pub top_sheen: Option<Hsla>,
    pub bottom_sheen: Option<Hsla>,
    pub shadows: Vec<BoxShadow>,
}

impl InputFrameVisual {
    fn simple(bg: Option<RgbaColor>, radius_px: f32, border: FrameBorder) -> Self {
        Self {
            bg,
            radius_px,
            border,
            extra_px: 0.0,
            top_sheen: None,
            bottom_sheen: None,
            shadows: Vec::new(),
        }
    }
}

fn glass_field_sheen(style: &StyleSpec) -> Hsla {
    let (rgb, a) = if style.specular_rim_alpha > 0.0 {
        (style.specular_rim_color, style.specular_rim_alpha * 0.85)
    } else if style.mode.is_dark() {
        (RgbaColor::from_hex(0xE6_EE_FF), 0.16)
    } else {
        (RgbaColor::from_hex(0xFF_FF_FF), 0.72)
    };
    color_with_alpha(rgb, a)
}

fn bold_grid_box_visual(
    style: &StyleSpec,
    focused: bool,
    accent: Hsla,
    scope: NorelScope,
) -> InputFrameVisual {
    let border = if focused {
        accent
    } else {
        rgba_to_hsla(style.colors.outline)
    };
    let mut v = InputFrameVisual::simple(
        Some(style.surface_bg_for_backdrop(SurfaceLevel::Canvas, false)),
        scope.radius_override.unwrap_or(0.0),
        FrameBorder::All2(border),
    );
    if focused {
        v.shadows = vec![hard_offset_box_shadow(2.0, accent)];
    }
    v
}

pub(crate) fn resolve_input_frame_visual(
    style: &StyleSpec,
    input_style: InputStyle,
    focused: bool,
    size: Size,
    scope: NorelScope,
    effective_backdrop: BackdropCapability,
) -> InputFrameVisual {
    let translucent = effective_backdrop.is_translucent();
    let colors = &style.colors;
    let accent = rgba_to_hsla(scope.accent_override.unwrap_or(colors.primary));
    let border_alpha = if translucent {
        style.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let outline = color_with_alpha(colors.outline, border_alpha);
    let border_col = if focused { accent } else { outline };

    match input_style {
        InputStyle::CrispBox => InputFrameVisual::simple(
            Some(style.surface_bg_for_backdrop(SurfaceLevel::Lowest, translucent)),
            scope.radius_override.unwrap_or(4.0),
            FrameBorder::All1(border_col),
        ),
        InputStyle::FilledPill => {
            let mut v = InputFrameVisual::simple(
                Some(style.surface_bg_for_backdrop(SurfaceLevel::High, translucent)),
                scope.radius_override.unwrap_or(style.radius.pill),
                FrameBorder::All2(if focused {
                    accent
                } else {
                    Hsla::transparent_black()
                }),
            );
            v.extra_px = match size {
                Size::XSmall | Size::Small => 2.0,
                _ => 4.0,
            };
            v
        }
        InputStyle::UnderlineRule => InputFrameVisual::simple(
            None,
            0.0,
            FrameBorder::BottomOnly {
                thickness_px: if focused { 2.0 } else { 1.0 },
                pad_bottom_px: if focused { 0.0 } else { 1.0 },
                color: border_col,
            },
        ),
        InputStyle::GlassField => {
            let mut v = InputFrameVisual::simple(
                Some(style.surface_bg_for_backdrop(SurfaceLevel::Low, translucent)),
                scope.radius_override.unwrap_or(10.0),
                FrameBorder::All1(border_col),
            );
            v.top_sheen = Some(glass_field_sheen(style));
            v
        }
        InputStyle::RecessedWell => {
            let dark = style.mode.is_dark();
            let mut v = InputFrameVisual::simple(
                Some(style.surface_bg_for_backdrop(SurfaceLevel::Lowest, translucent)),
                scope.radius_override.unwrap_or(6.0),
                FrameBorder::All1(border_col),
            );
            v.top_sheen = Some(color_with_alpha(
                RgbaColor::from_hex(0x0B_0C_0F),
                if dark { 0.42 } else { 0.16 },
            ));
            v.bottom_sheen = Some(color_with_alpha(
                RgbaColor::from_hex(0xFF_FF_FF),
                if dark { 0.10 } else { 0.62 },
            ));
            v
        }
        InputStyle::BoldGridBox => bold_grid_box_visual(style, focused, accent, scope),
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{point, px};
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignPreset, SeedColor};
    use norel_design::spec::ThemeMode;

    use super::*;

    #[test]
    fn underline_rule_has_zero_vertical_jitter_and_no_box_fill() {
        let paper = DesignPreset::paper(ThemeMode::Light);
        let resting = resolve_input_frame_visual(
            &paper.style,
            InputStyle::UnderlineRule,
            false,
            Size::Medium,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );
        let focused = resolve_input_frame_visual(
            &paper.style,
            InputStyle::UnderlineRule,
            true,
            Size::Medium,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );

        assert!(resting.bg.is_none() && focused.bg.is_none());
        assert!(resting.radius_px.abs() < 1e-6 && focused.radius_px.abs() < 1e-6);
        assert!(resting.top_sheen.is_none() && focused.top_sheen.is_none());

        if let (
            FrameBorder::BottomOnly {
                thickness_px: rt,
                pad_bottom_px: rp,
                ..
            },
            FrameBorder::BottomOnly {
                thickness_px: ft,
                pad_bottom_px: fp,
                ..
            },
        ) = (resting.border, focused.border)
        {
            assert!((rt - 1.0).abs() < 1e-6 && (rp - 1.0).abs() < 1e-6);
            assert!((ft - 2.0).abs() < 1e-6 && fp.abs() < 1e-6);
            assert!(((rt + rp) - (ft + fp)).abs() < 1e-6);
        } else {
            panic!("UnderlineRule must use bottom-only border");
        }
    }

    #[test]
    fn six_input_styles_match_contract_geometry_and_backdrop_invariants() {
        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        let precision = DesignPreset::precision(ThemeMode::Dark);
        let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);
        let atmo = DesignPreset::atmosphere(ThemeMode::Dark, win11);
        let tactile = DesignPreset::tactile(ThemeMode::Light);
        let swiss = DesignPreset::swiss(ThemeMode::Light);

        let crisp = resolve_input_frame_visual(
            &precision.style,
            InputStyle::CrispBox,
            false,
            Size::Small,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );
        assert!(
            (crisp.radius_px - 4.0).abs() < 1e-6 && matches!(crisp.border, FrameBorder::All1(_))
        );

        let pill = resolve_input_frame_visual(
            &tonal.style,
            InputStyle::FilledPill,
            false,
            Size::Medium,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );
        assert!(
            (pill.radius_px - 999.0).abs() < 1e-6 && matches!(pill.border, FrameBorder::All2(_))
        );

        let glass_mica = resolve_input_frame_visual(
            &atmo.style,
            InputStyle::GlassField,
            false,
            Size::Medium,
            NorelScope::new(),
            BackdropCapability::Mica,
        );
        assert!((glass_mica.radius_px - 10.0).abs() < 1e-6 && glass_mica.top_sheen.is_some());
        assert!(glass_mica.bg.is_some_and(|c| c.a < 255));

        let well = resolve_input_frame_visual(
            &tactile.style,
            InputStyle::RecessedWell,
            false,
            Size::Medium,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );
        assert!((well.radius_px - 6.0).abs() < 1e-6 && matches!(well.border, FrameBorder::All1(_)));
        assert!(well.top_sheen.is_some() && well.bottom_sheen.is_some());

        let grid_rest = resolve_input_frame_visual(
            &swiss.style,
            InputStyle::BoldGridBox,
            false,
            Size::Medium,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );
        assert!(
            grid_rest.radius_px.abs() < 1e-6 && matches!(grid_rest.border, FrameBorder::All2(_))
        );
        assert!(grid_rest.shadows.is_empty());

        let grid_focus = resolve_input_frame_visual(
            &swiss.style,
            InputStyle::BoldGridBox,
            true,
            Size::Medium,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );
        assert!(
            grid_focus
                .shadows
                .first()
                .is_some_and(|s| s.offset == point(px(2.0), px(2.0)) && s.blur_radius == px(0.0))
        );
        let grid_mica = resolve_input_frame_visual(
            &atmo.style,
            InputStyle::BoldGridBox,
            true,
            Size::Medium,
            NorelScope::new(),
            BackdropCapability::Mica,
        );
        assert!(grid_mica.bg.is_some_and(|c| c.a == 255) && !grid_mica.shadows.is_empty());
    }
}
