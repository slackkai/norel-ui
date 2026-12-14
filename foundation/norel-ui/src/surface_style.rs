//! Pure 8-language, 6-card-paradigm visual token resolution for [`crate::surface::NorelSurface`].
//!
//! Supports `HairlineBox`, `BorderlessTonal`, `EditorialRule`, `SpecularGlass`,
//! `BeveledChassis` (Tactile), and `HardOffsetCard` (Swiss).

use gpui_kit::{BoxShadow, Hsla};
use norel_design::color::RgbaColor;
use norel_design::pal::BackdropCapability;
use norel_design::spec::{
    BorderStyle, CardStyle, FeedbackSpec, NorelScope, ShadowElevation, StyleSpec, SurfaceLevel,
    SurfacePolicy,
};

use crate::theme_bridge::{color_with_alpha, hard_offset_box_shadow, shadow_box_shadows};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BorderKind {
    None,
    Full1,
    Full2,
    TopBottomOnly,
}

#[derive(Clone, Copy)]
pub(crate) struct SurfaceRequest {
    pub level: SurfaceLevel,
    pub is_card: bool,
    pub card_style_override: Option<CardStyle>,
    pub specular_rim_override: Option<bool>,
    pub scope: NorelScope,
    pub backdrop: BackdropCapability,
}

impl SurfaceRequest {
    pub(crate) const fn scoped_box(
        level: SurfaceLevel,
        framed: bool,
        scope: NorelScope,
        backdrop: BackdropCapability,
    ) -> Self {
        Self {
            level,
            is_card: framed,
            card_style_override: None,
            specular_rim_override: if framed { None } else { Some(false) },
            scope,
            backdrop,
        }
    }
}

#[derive(Clone)]
pub(crate) struct SurfaceVisual {
    pub bg: RgbaColor,
    pub hover_bg: RgbaColor,
    pub radius: f32,
    pub border_kind: BorderKind,
    pub border_color: Hsla,
    pub shadows: Vec<BoxShadow>,
    pub specular_rim_color: Option<Hsla>,
    pub bottom_bevel_color: Option<Hsla>,
}

/// Resolves the effective [`CardStyle`] following:
/// `instance.card_style -> scope.card_style -> scope.surface_policy mapping -> preset.style.card_style`.
#[must_use]
pub(crate) const fn resolve_card_style(
    instance_override: Option<CardStyle>,
    scope: &NorelScope,
    style: &StyleSpec,
) -> CardStyle {
    if let Some(cs) = instance_override {
        return cs;
    }
    if let Some(cs) = scope.card_style {
        return cs;
    }
    if let Some(policy) = scope.surface_policy {
        return match policy {
            SurfacePolicy::Hairline => CardStyle::HairlineBox,
            SurfacePolicy::TonalElevation => CardStyle::BorderlessTonal,
            SurfacePolicy::TranslucentBackdrop => CardStyle::SpecularGlass,
        };
    }
    style.card_style
}

/// Resolves the effective [`CardStyle`] for controls without an instance override following:
/// `scope.card_style -> scope.surface_policy mapping -> preset.style.card_style`.
#[must_use]
pub(crate) const fn resolve_scoped_card_style(
    scope: Option<&NorelScope>,
    style: &StyleSpec,
) -> CardStyle {
    match scope {
        Some(sc) => resolve_card_style(None, sc, style),
        None => style.card_style,
    }
}

pub(crate) const fn default_card_radius(card_style: CardStyle) -> f32 {
    match card_style {
        CardStyle::HairlineBox => 6.0,
        CardStyle::BorderlessTonal => 20.0,
        CardStyle::EditorialRule => 2.0,
        CardStyle::SpecularGlass => 14.0,
        CardStyle::BeveledChassis => 8.0,
        CardStyle::HardOffsetCard => 0.0,
    }
}

const fn next_surface_rung(level: SurfaceLevel) -> SurfaceLevel {
    match level {
        SurfaceLevel::Canvas | SurfaceLevel::Lowest => SurfaceLevel::Low,
        SurfaceLevel::Low => SurfaceLevel::Default,
        SurfaceLevel::Default => SurfaceLevel::High,
        SurfaceLevel::High | SurfaceLevel::Highest => SurfaceLevel::Highest,
    }
}

fn resolve_surface_colors(
    style: &StyleSpec,
    feedback: &FeedbackSpec,
    level: SurfaceLevel,
    editorial: bool,
    scope: NorelScope,
    translucent: bool,
) -> (RgbaColor, RgbaColor) {
    let s = style.colors.surfaces;
    let solid = s.at(level);
    let accent = scope.accent_override.unwrap_or(style.colors.primary);
    let bg = if editorial {
        s.surface.blend(solid, 0.35).with_alpha(255)
    } else {
        style.surface_bg_for_backdrop(level, translucent)
    };
    let hover = if editorial {
        let tint = if feedback.use_state_layer_tint {
            accent
        } else {
            style.colors.on_surface
        };
        bg.blend(tint, feedback.hover_opacity).with_alpha(255)
    } else if feedback.use_state_layer_tint {
        solid.blend(accent, feedback.hover_opacity).with_alpha(bg.a)
    } else {
        s.at(next_surface_rung(level)).with_alpha(bg.a)
    };
    (bg, hover)
}

fn resolve_specular_rim(
    style: &StyleSpec,
    effective_card: bool,
    card_style: CardStyle,
    effective_bs: BorderStyle,
    req: SurfaceRequest,
) -> Option<Hsla> {
    let explicit_glass = req.card_style_override == Some(CardStyle::SpecularGlass)
        || req.scope.card_style == Some(CardStyle::SpecularGlass)
        || req.scope.surface_policy == Some(SurfacePolicy::TranslucentBackdrop);
    let beveled =
        card_style == CardStyle::BeveledChassis || effective_bs == BorderStyle::BeveledChassis;
    let want = req.specular_rim_override.unwrap_or(
        effective_card
            && ((card_style == CardStyle::SpecularGlass
                && (style.specular_rim_alpha > 0.0 || explicit_glass))
                || beveled),
    );
    if !want {
        return None;
    }
    let (rgb, alpha) = if style.specular_rim_alpha > 0.0 {
        (style.specular_rim_color, style.specular_rim_alpha)
    } else if beveled {
        let a = if style.mode.is_dark() { 0.14 } else { 0.72 };
        (RgbaColor::from_hex(0xFF_FF_FF), a)
    } else {
        let (hex, a) = if style.mode.is_dark() {
            (0xE6_EE_FF, 0.18)
        } else {
            (0xFF_FF_FF, 0.78)
        };
        (RgbaColor::from_hex(hex), a)
    };
    Some(color_with_alpha(rgb, alpha))
}

fn resolve_card_shadows(
    is_card: bool,
    card_style: CardStyle,
    effective_bs: BorderStyle,
    style: &StyleSpec,
    border_color: Hsla,
) -> Vec<BoxShadow> {
    if !is_card {
        return Vec::new();
    }
    if card_style == CardStyle::HardOffsetCard || effective_bs == BorderStyle::BoldInk {
        return vec![hard_offset_box_shadow(3.0, border_color)];
    }
    if effective_bs == BorderStyle::BeveledChassis
        || style.card_shadow == ShadowElevation::SoftSculpted
        || matches!(
            card_style,
            CardStyle::BorderlessTonal | CardStyle::SpecularGlass | CardStyle::BeveledChassis
        )
    {
        let elev = match style.card_shadow {
            ShadowElevation::None | ShadowElevation::HardOffset => ShadowElevation::Subtle,
            other => other,
        };
        return shadow_box_shadows(elev, style.mode.is_dark());
    }
    Vec::new()
}

fn resolve_surface_border(
    is_card: bool,
    effective_bs: BorderStyle,
    effective_translucent: bool,
    style: &StyleSpec,
    req: SurfaceRequest,
) -> (BorderKind, Hsla) {
    let explicit_border = if is_card || req.scope.colors.is_none() {
        req.scope.show_border
    } else {
        None
    };
    let kind = match (is_card, effective_bs, explicit_border) {
        (false, _, Some(true)) | (true, BorderStyle::None, Some(true)) => BorderKind::Full1,
        (false, _, _) | (true, BorderStyle::None, _) | (true, _, Some(false)) => BorderKind::None,
        (true, BorderStyle::Hairline | BorderStyle::BeveledChassis, _) => BorderKind::Full1,
        (true, BorderStyle::BoldInk, _) => BorderKind::Full2,
        (true, BorderStyle::EditorialRule, _) => BorderKind::TopBottomOnly,
    };
    let alpha = if effective_translucent {
        style.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let strong = is_card
        && matches!(
            effective_bs,
            BorderStyle::BeveledChassis | BorderStyle::BoldInk
        );
    let color = req
        .scope
        .accent_override
        .map(|a| {
            let scale = if effective_bs == BorderStyle::BoldInk {
                1.0
            } else {
                0.55
            };
            color_with_alpha(a, scale * alpha)
        })
        .unwrap_or_else(|| {
            let base = if strong {
                style.colors.outline
            } else {
                style.colors.outline_variant
            };
            color_with_alpha(base, alpha)
        });
    (kind, color)
}

pub(crate) fn resolve_surface_visual(
    style: &StyleSpec,
    feedback: &FeedbackSpec,
    req: SurfaceRequest,
) -> SurfaceVisual {
    let is_card = req.is_card
        || req.card_style_override.is_some()
        || (req.scope.card_style.is_some() && req.scope.colors.is_none());
    let card_style = resolve_card_style(req.card_style_override, &req.scope, style);
    let effective_bs = if req.card_style_override.is_some() {
        BorderStyle::for_card_style(card_style)
    } else {
        req.scope
            .border_style
            .unwrap_or(if card_style == style.card_style {
                style.border_style
            } else {
                BorderStyle::for_card_style(card_style)
            })
    };
    let level = req.scope.surface_level.unwrap_or(req.level);
    let bold_ink = is_card
        && (card_style == CardStyle::HardOffsetCard || effective_bs == BorderStyle::BoldInk);
    let effective_translucent = req.backdrop.is_translucent() && !bold_ink;
    let (bg, hover_bg) = resolve_surface_colors(
        style,
        feedback,
        level,
        is_card && card_style == CardStyle::EditorialRule,
        req.scope,
        effective_translucent,
    );
    let radius = req.scope.radius_override.unwrap_or(if is_card {
        if bold_ink {
            0.0
        } else if req.card_style_override.is_some()
            || req.scope.card_style.is_some()
            || card_style != style.card_style
        {
            default_card_radius(card_style)
        } else {
            style.radius.card
        }
    } else if level == SurfaceLevel::Canvas {
        style.radius.none
    } else {
        style.radius.md
    });
    let (border_kind, border_color) =
        resolve_surface_border(is_card, effective_bs, effective_translucent, style, req);
    let shadows = resolve_card_shadows(is_card, card_style, effective_bs, style, border_color);
    let specular_rim_color = resolve_specular_rim(style, is_card, card_style, effective_bs, req);
    let beveled =
        card_style == CardStyle::BeveledChassis || effective_bs == BorderStyle::BeveledChassis;
    let bottom_bevel_color = (is_card && beveled).then(|| {
        let lip_alpha = if style.mode.is_dark() { 0.42 } else { 0.22 };
        color_with_alpha(RgbaColor::from_hex(0x0A_0B_0E), lip_alpha)
    });
    SurfaceVisual {
        bg,
        hover_bg,
        radius,
        border_kind,
        border_color,
        shadows,
        specular_rim_color,
        bottom_bevel_color,
    }
}

#[cfg(test)]
#[path = "surface_style_tests.rs"]
mod tests;
