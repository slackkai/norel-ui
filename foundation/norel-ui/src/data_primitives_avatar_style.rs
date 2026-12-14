//! Pure 6-style visual resolver for [`crate::data_primitives::NorelAvatar`],
//! driven strictly by [`CardStyle`] and [`StyleSpec`].

use gpui_kit::{BoxShadow, Hsla};
use norel_design::color::RgbaColor;
use norel_design::pal::BackdropCapability;
use norel_design::spec::{BorderStyle, CardStyle, NorelScope, StyleSpec, SurfaceLevel};

use super::{glass_rim, resolve_card_style};
use crate::scope::control_scope;
use crate::theme_bridge::{color_with_alpha, hard_offset_box_shadow, rgba_to_hsla};

/// Resolved 6-style paint and geometry tokens for [`crate::data_primitives::NorelAvatar`].
#[derive(Clone, Debug)]
pub(crate) struct AvatarVisual {
    pub radius_px: f32,
    pub status_radius_px: f32,
    pub border_px: f32,
    pub bg: Hsla,
    pub fg: Hsla,
    pub border_color: Hsla,
    pub top_overlay: Option<Hsla>,
    pub bottom_lip: Option<Hsla>,
    pub shadows: Vec<BoxShadow>,
}

fn hard_shadow(style: &StyleSpec) -> BoxShadow {
    let alpha = if style.mode.is_dark() { 0.88 } else { 1.0 };
    hard_offset_box_shadow(2.0, color_with_alpha(style.colors.outline, alpha))
}

fn apply_avatar_border_override(visual: &mut AvatarVisual, scope: NorelScope, outline: Hsla) {
    let show_border = control_scope(Some(scope)).and_then(|s| s.show_border);
    match show_border {
        Some(false) => {
            visual.border_px = 0.0;
            visual.border_color = Hsla::transparent_black();
        }
        Some(true) if visual.border_px <= 0.0 => {
            visual.border_px = 1.0;
            visual.border_color = outline;
        }
        None if scope.border_style == Some(BorderStyle::None) => {
            visual.border_px = 0.0;
            visual.border_color = Hsla::transparent_black();
        }
        _ => {}
    }
}

/// Resolves 6-language avatar shape, border, and surface tokens from `style.card_style`.
#[must_use]
pub(crate) fn resolve_avatar_visual(
    style: &StyleSpec,
    scope: NorelScope,
    backdrop: BackdropCapability,
) -> AvatarVisual {
    let colors = &style.colors;
    let card_style = resolve_card_style(Some(&scope), style);
    let translucent = backdrop.is_translucent();
    let border_alpha = if translucent {
        style.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let outline = color_with_alpha(colors.outline, border_alpha);
    let accent_fg = scope
        .accent_override
        .map(rgba_to_hsla)
        .unwrap_or_else(|| rgba_to_hsla(colors.on_primary_container));
    let surface = |level| rgba_to_hsla(style.surface_bg_for_backdrop(level, translucent));
    let radius = |fallback: f32| scope.radius_override.map_or(fallback, |r| r.max(0.0));

    let base = AvatarVisual {
        radius_px: radius(6.0),
        status_radius_px: 999.0,
        border_px: 1.0,
        bg: surface(SurfaceLevel::High),
        fg: rgba_to_hsla(colors.on_surface),
        border_color: outline,
        top_overlay: None,
        bottom_lip: None,
        shadows: Vec::new(),
    };
    let mut visual = match card_style {
        CardStyle::HairlineBox => base,
        CardStyle::BorderlessTonal => AvatarVisual {
            radius_px: radius(999.0),
            border_px: 0.0,
            bg: rgba_to_hsla(colors.primary_container),
            fg: accent_fg,
            border_color: Hsla::transparent_black(),
            ..base
        },
        CardStyle::EditorialRule => AvatarVisual {
            radius_px: radius(999.0),
            border_px: 1.5,
            bg: surface(SurfaceLevel::Low),
            ..base
        },
        CardStyle::SpecularGlass => AvatarVisual {
            radius_px: radius(999.0),
            top_overlay: Some(glass_rim(style)),
            ..base
        },
        CardStyle::BeveledChassis => AvatarVisual {
            top_overlay: Some(color_with_alpha(
                RgbaColor::from_hex(0xFF_FF_FF),
                if style.mode.is_dark() { 0.16 } else { 0.60 },
            )),
            bottom_lip: Some(color_with_alpha(
                RgbaColor::from_hex(0x00_00_00),
                if style.mode.is_dark() { 0.42 } else { 0.18 },
            )),
            ..base
        },
        CardStyle::HardOffsetCard => AvatarVisual {
            radius_px: radius(0.0),
            status_radius_px: 0.0,
            border_px: 2.0,
            bg: rgba_to_hsla(colors.primary_container),
            fg: accent_fg,
            border_color: rgba_to_hsla(colors.outline),
            shadows: vec![hard_shadow(style)],
            ..base
        },
    };
    apply_avatar_border_override(&mut visual, scope, outline);
    visual
}
