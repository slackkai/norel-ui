//! Pure style, sizing, and 6-paradigm visual token resolution for [`crate::button::NorelButton`].

use gpui_kit::{BoxShadow, FontWeight, Hsla, point, px, transparent_black};
use norel_design::color::RgbaColor;
use norel_design::preset::DesignPreset;
use norel_design::spec::{
    ButtonStyle, ColorRoles, Density, InteractionSignature, NorelScope, ShadowElevation,
};

use crate::button::{NorelButtonSize, NorelButtonVariant};
use crate::theme_bridge::{
    color_with_alpha, hard_offset_box_shadow, rgba_to_hsla, shadow_box_shadows,
};

/// Resolved logical-pixel dimensions for a [`crate::button::NorelButton`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ButtonSizeMetrics {
    pub height: f32,
    pub pad_x: f32,
    pub font_px: f32,
    pub icon_px: f32,
    pub gap: f32,
}

/// Resolved resting surface, typography, rim, shadow, active press shift, and feedback tokens.
#[derive(Clone, Debug)]
pub(crate) struct ButtonPaintTokens {
    pub bg: Hsla,
    pub fg: Hsla,
    pub border: Option<Hsla>,
    pub border_width_px: f32,
    pub bottom_rule: Option<Hsla>,
    pub specular_rim: Option<Hsla>,
    pub shadows: Vec<BoxShadow>,
    pub active_press_offset: Option<(f32, f32)>,
    pub active_shadows: Option<Vec<BoxShadow>>,
    pub feedback_tint: Hsla,
    pub spotlight_tint: Hsla,
    pub font_weight: FontWeight,
}

impl ButtonPaintTokens {
    fn base(bg: Hsla, fg: Hsla, border: Option<Hsla>, font_weight: FontWeight) -> Self {
        Self {
            bg,
            fg,
            border,
            border_width_px: 1.0,
            bottom_rule: None,
            specular_rim: None,
            shadows: Vec::new(),
            active_press_offset: None,
            active_shadows: None,
            feedback_tint: fg,
            spotlight_tint: fg,
            font_weight,
        }
    }

    fn with_glass(mut self, rim: Hsla, is_dark: bool, shadow: bool) -> Self {
        self.specular_rim = Some(rim);
        if shadow {
            self.shadows = shadow_box_shadows(ShadowElevation::Subtle, is_dark);
        }
        self
    }

    fn with_keycap(mut self, lip: Hsla, rim: Hsla) -> Self {
        let shadow = |y| BoxShadow {
            color: lip,
            offset: point(px(0.0), px(y)),
            blur_radius: px(0.0),
            spread_radius: px(0.0),
            inset: false,
        };
        self.specular_rim = Some(rim);
        self.shadows = vec![shadow(2.0)];
        self.active_press_offset = Some((0.0, 1.5));
        self.active_shadows = Some(vec![shadow(0.5)]);
        self
    }

    fn with_hard_offset(mut self, outline: Hsla) -> Self {
        self.bg.a = 1.0;
        self.border = Some(outline);
        self.border_width_px = 2.0;
        self.shadows = vec![hard_offset_box_shadow(3.0, outline)];
        self.active_press_offset = Some((2.0, 2.0));
        self.active_shadows = Some(vec![hard_offset_box_shadow(1.0, outline)]);
        self
    }
}

struct PaintCtx<'a> {
    c: &'a ColorRoles,
    is_dark: bool,
    translucent: bool,
    glass_bg: RgbaColor,
    rim: Hsla,
    keycap_lip: Hsla,
}

/// Maps a [`ButtonStyle`] to its canonical [`InteractionSignature`].
#[must_use]
pub(crate) const fn default_signature_for_button_style(style: ButtonStyle) -> InteractionSignature {
    match style {
        ButtonStyle::SharpOutlined => InteractionSignature::MechanicalCrisp,
        ButtonStyle::TonalPill => InteractionSignature::ElasticRipple,
        ButtonStyle::InkStamp => InteractionSignature::InkCrossFade,
        ButtonStyle::FrostedGlass => InteractionSignature::SpecularSpotlight,
        ButtonStyle::RaisedKeycap => InteractionSignature::PhysicalDetent,
        ButtonStyle::HardOffsetBlock => InteractionSignature::HardOffsetPress,
    }
}

/// Resolves effective interaction signature for `NorelButton` (`NorelScope -> ButtonStyle default`).
#[must_use]
pub(crate) const fn resolve_button_signature(
    button_style: ButtonStyle,
    scope: Option<&NorelScope>,
) -> InteractionSignature {
    if let Some(scope) = scope {
        if let Some(sig) = scope.interaction_signature {
            return sig;
        }
        if let Some(ripple) = scope.ripple_enabled {
            return match (ripple, button_style) {
                (true, _) => InteractionSignature::ElasticRipple,
                (false, ButtonStyle::TonalPill) => InteractionSignature::MechanicalCrisp,
                (false, s) => default_signature_for_button_style(s),
            };
        }
    }
    default_signature_for_button_style(button_style)
}

/// Resolves effective corner radius (`NorelScope::radius_override -> ButtonStyle default`).
#[must_use]
pub(crate) fn resolve_button_radius(style: ButtonStyle, scope: Option<&NorelScope>) -> f32 {
    if let Some(r) = scope.and_then(|s| s.radius_override) {
        return r.max(0.0);
    }
    match style {
        ButtonStyle::SharpOutlined | ButtonStyle::InkStamp => 4.0,
        ButtonStyle::TonalPill => 999.0,
        ButtonStyle::FrostedGlass => 10.0,
        ButtonStyle::RaisedKeycap => 6.0,
        ButtonStyle::HardOffsetBlock => 0.0,
    }
}

/// Resolves button height, horizontal padding, font size, icon size, and gap.
#[must_use]
pub(crate) fn resolve_button_size(
    size: NorelButtonSize,
    style: ButtonStyle,
    preset: &DesignPreset,
    scope: Option<&NorelScope>,
) -> ButtonSizeMetrics {
    let (height, pad_x, font_px, icon_px, gap) = match size {
        NorelButtonSize::XSmall => (22.0, 8.0, 11.5, 12.0, 4.0),
        NorelButtonSize::Small => (26.0, 10.0, 12.0, 13.0, 5.0),
        NorelButtonSize::Medium => (32.0, 12.0, 13.0, 14.0, 6.0),
        NorelButtonSize::Large => (38.0, 16.0, 14.0, 15.0, 7.0),
        NorelButtonSize::Auto => {
            let h = match scope.and_then(|s| s.density) {
                Some(Density::Compact) => 28.0,
                Some(Density::Standard) => 34.0,
                Some(Density::Comfortable) => 38.0,
                None => preset.style.spacing.control_height,
            };
            (
                h,
                (h * 0.38).clamp(10.0, 16.0),
                preset.style.typography.body_px.clamp(12.0, 14.5),
                (h * 0.44).clamp(13.0, 16.0),
                6.0,
            )
        }
    };
    let pad_x = pad_x + f32::from(style == ButtonStyle::TonalPill) * 3.0;
    ButtonSizeMetrics {
        height,
        pad_x,
        font_px,
        icon_px,
        gap,
    }
}

/// Resolves full color, border, specular rim, shadow, and feedback tint tokens for `NorelButton`.
#[must_use]
pub(crate) fn resolve_button_paint(
    style: ButtonStyle,
    variant: NorelButtonVariant,
    selected: bool,
    preset: &DesignPreset,
    scope: Option<&NorelScope>,
    glass_bg: RgbaColor,
    translucent: bool,
) -> ButtonPaintTokens {
    let c = &preset.style.colors;
    let is_dark = preset.style.mode.is_dark();
    let accent = scope.and_then(|s| s.accent_override).unwrap_or(c.primary);
    let rim_a = match (preset.style.specular_rim_alpha > 0.01, is_dark) {
        (true, _) => preset.style.specular_rim_alpha,
        (false, true) => 0.24,
        (false, false) => 0.78,
    };
    let lip_a = if is_dark { 0.56 } else { 0.28 };
    let ctx = PaintCtx {
        c,
        is_dark,
        translucent,
        glass_bg,
        rim: color_with_alpha(preset.style.specular_rim_color, rim_a),
        keycap_lip: color_with_alpha(RgbaColor::from_hex(0x0B_0C_0F), lip_a),
    };
    let vivid = match variant {
        NorelButtonVariant::Primary => Some((accent, c.on_primary)),
        NorelButtonVariant::Danger => Some((c.danger, c.on_danger)),
        NorelButtonVariant::Success => Some((c.success, c.on_success)),
        NorelButtonVariant::Warning => Some((c.warning, c.on_warning)),
        _ => None,
    };
    let mut t = if selected {
        selected_paint(style, accent, &ctx)
    } else if let Some((fill_rgb, fg_rgb)) = vivid {
        vivid_paint(style, fill_rgb, fg_rgb, &ctx)
    } else {
        neutral_paint(style, variant, &ctx)
    };
    if let Some(show) = scope.and_then(|s| s.show_border) {
        t.border = show.then(|| t.border.unwrap_or_else(|| rgba_to_hsla(c.outline)));
    }
    if selected || vivid.is_none() {
        let ah = rgba_to_hsla(accent);
        let sp = accent.blend(preset.style.specular_rim_color, 0.72);
        t.feedback_tint = ah;
        t.spotlight_tint = if is_dark { rgba_to_hsla(sp) } else { ah };
    }
    t
}

fn selected_paint(style: ButtonStyle, accent: RgbaColor, ctx: &PaintCtx<'_>) -> ButtonPaintTokens {
    let (c, hs) = (ctx.c, rgba_to_hsla);
    let (bg, fg) = (hs(c.primary_container), hs(c.on_primary_container));
    let mut t = ButtonPaintTokens::base(bg, fg, None, FontWeight::SEMIBOLD);
    match style {
        ButtonStyle::SharpOutlined => t.border = Some(hs(accent)),
        ButtonStyle::TonalPill => {}
        ButtonStyle::InkStamp => {
            t.bg = color_with_alpha(accent, 0.10);
            t.fg = hs(accent);
            t.bottom_rule = Some(hs(accent));
        }
        ButtonStyle::FrostedGlass => {
            let a = if ctx.translucent { 0.80 } else { 1.0 };
            t.bg = color_with_alpha(c.primary_container, a);
            t.border = Some(hs(accent));
            t = t.with_glass(ctx.rim, ctx.is_dark, true);
        }
        ButtonStyle::RaisedKeycap => {
            t.border = Some(hs(accent));
            t = t.with_keycap(ctx.keycap_lip, ctx.rim);
        }
        ButtonStyle::HardOffsetBlock => {
            t.bg = hs(c.inverse_surface);
            t.fg = hs(c.inverse_on_surface);
            t.font_weight = FontWeight::BOLD;
            t = t.with_hard_offset(hs(c.outline));
        }
    }
    t
}

fn vivid_paint(
    style: ButtonStyle,
    fill_rgb: RgbaColor,
    fg_rgb: RgbaColor,
    ctx: &PaintCtx<'_>,
) -> ButtonPaintTokens {
    use ButtonStyle as Bs;
    let hs = rgba_to_hsla;
    let fill_a = if style == Bs::FrostedGlass && ctx.translucent {
        0.88
    } else {
        1.0
    };
    let border = match style {
        Bs::TonalPill => None,
        Bs::FrostedGlass => Some(color_with_alpha(fill_rgb, 0.95)),
        Bs::HardOffsetBlock => Some(hs(ctx.c.outline)),
        Bs::SharpOutlined | Bs::InkStamp | Bs::RaisedKeycap => Some(hs(fill_rgb)),
    };
    let w = if style == Bs::HardOffsetBlock {
        FontWeight::BOLD
    } else {
        FontWeight::MEDIUM
    };
    let mut t = ButtonPaintTokens::base(color_with_alpha(fill_rgb, fill_a), hs(fg_rgb), border, w);
    match style {
        Bs::TonalPill => t.shadows = shadow_box_shadows(ShadowElevation::Subtle, ctx.is_dark),
        Bs::FrostedGlass => t = t.with_glass(ctx.rim, ctx.is_dark, true),
        Bs::RaisedKeycap => {
            let lip = hs(fill_rgb.blend(RgbaColor::from_hex(0x0B_0C_0F), 0.42));
            t = t.with_keycap(lip, ctx.rim);
        }
        Bs::HardOffsetBlock => t = t.with_hard_offset(hs(ctx.c.outline)),
        Bs::SharpOutlined | Bs::InkStamp => {}
    }
    t
}

fn neutral_paint(
    style: ButtonStyle,
    variant: NorelButtonVariant,
    ctx: &PaintCtx<'_>,
) -> ButtonPaintTokens {
    use ButtonStyle as Bs;
    use FontWeight as Fw;
    use NorelButtonVariant as V;
    let (c, hs, s, tr) = (ctx.c, rgba_to_hsla, ctx.c.surfaces, ctx.translucent);
    let (on, ol) = (hs(c.on_surface), hs(c.outline));
    let mk = |bg, b, w| ButtonPaintTokens::base(bg, on, b, w);
    match (style, variant) {
        (Bs::SharpOutlined, V::Secondary) => mk(hs(s.surface_container_high), Some(ol), Fw::MEDIUM),
        (Bs::TonalPill, V::Secondary) => {
            let (bg, fg) = (hs(c.secondary_container), hs(c.on_secondary_container));
            ButtonPaintTokens::base(bg, fg, None, Fw::MEDIUM)
        }
        (Bs::InkStamp, V::Secondary) => mk(hs(s.surface_container_low), Some(ol), Fw::MEDIUM),
        (Bs::FrostedGlass, V::Secondary) => {
            let b = color_with_alpha(c.outline, if tr { 0.55 } else { 0.92 });
            mk(hs(ctx.glass_bg), Some(b), Fw::MEDIUM).with_glass(ctx.rim, ctx.is_dark, true)
        }
        (Bs::FrostedGlass, V::Outline) => {
            let bg = color_with_alpha(s.surface_container, if tr { 0.24 } else { 0.45 });
            let b = color_with_alpha(c.outline, if tr { 0.65 } else { 1.0 });
            mk(bg, Some(b), Fw::MEDIUM).with_glass(ctx.rim, ctx.is_dark, false)
        }
        (Bs::RaisedKeycap, V::Secondary) => mk(hs(s.surface_container_high), Some(ol), Fw::MEDIUM)
            .with_keycap(ctx.keycap_lip, ctx.rim),
        (Bs::RaisedKeycap, V::Outline) => {
            mk(hs(s.surface_container), Some(ol), Fw::MEDIUM).with_keycap(ctx.keycap_lip, ctx.rim)
        }
        (Bs::HardOffsetBlock, V::Secondary) => {
            mk(hs(s.surface_container), Some(ol), Fw::BOLD).with_hard_offset(ol)
        }
        (Bs::HardOffsetBlock, V::Outline) => {
            mk(hs(s.surface), Some(ol), Fw::SEMIBOLD).with_hard_offset(ol)
        }
        (_, V::Outline) => mk(transparent_black(), Some(ol), Fw::NORMAL),
        _ => mk(transparent_black(), None, Fw::NORMAL),
    }
}

#[cfg(test)]
mod tests {
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::SeedColor;
    use norel_design::spec::{SurfaceLevel, ThemeMode};

    use super::*;

    #[test]
    fn six_button_styles_map_to_distinct_radii_signatures_chrome_and_sizes() {
        use {
            ButtonStyle as Bs, InteractionSignature as Sig, NorelButtonSize as Sz,
            NorelButtonVariant as V,
        };

        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        let atmo = DesignPreset::atmosphere(ThemeMode::Dark, win11);
        let gbg = atmo.style.surface_bg_for_backdrop(SurfaceLevel::High, true);
        for (st, r, sig) in [
            (Bs::SharpOutlined, 4.0, Sig::MechanicalCrisp),
            (Bs::TonalPill, 999.0, Sig::ElasticRipple),
            (Bs::InkStamp, 4.0, Sig::InkCrossFade),
            (Bs::FrostedGlass, 10.0, Sig::SpecularSpotlight),
            (Bs::RaisedKeycap, 6.0, Sig::PhysicalDetent),
            (Bs::HardOffsetBlock, 0.0, Sig::HardOffsetPress),
        ] {
            assert_eq!(resolve_button_radius(st, None), r);
            assert_eq!(resolve_button_signature(st, None), sig);
        }

        let sc = NorelScope::new().with_interaction_signature(Sig::ElasticRipple);
        assert_eq!(
            resolve_button_signature(Bs::SharpOutlined, Some(&sc)),
            Sig::ElasticRipple
        );
        let p =
            |st, v, sel, pr: &DesignPreset, tr| resolve_button_paint(st, v, sel, pr, None, gbg, tr);
        let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);
        let (paper, tac, swiss) = (
            DesignPreset::paper(ThemeMode::Light),
            DesignPreset::tactile(ThemeMode::Light),
            DesignPreset::swiss(ThemeMode::Light),
        );
        let prec = DesignPreset::precision(ThemeMode::Dark);

        let gs = p(Bs::FrostedGlass, V::Secondary, false, &atmo, true);
        let gg = p(Bs::FrostedGlass, V::Ghost, false, &atmo, true);
        let ts = p(Bs::TonalPill, V::Secondary, false, &tonal, false);
        let pg = p(Bs::InkStamp, V::Ghost, true, &paper, false);
        assert!(gs.specular_rim.is_some() && !gs.shadows.is_empty() && gg.border.is_none());
        assert!(ts.border.is_none() && pg.bottom_rule.is_some());

        let kc = p(Bs::RaisedKeycap, V::Secondary, false, &tac, false);
        assert!(kc.specular_rim.is_some() && kc.active_press_offset == Some((0.0, 1.5)));
        let bk = p(Bs::HardOffsetBlock, V::Primary, false, &swiss, false);
        let s0 = bk.shadows.first().map(|s| s.offset);
        let a0 = bk
            .active_shadows
            .as_deref()
            .and_then(|v| v.first())
            .map(|s| s.offset);
        assert_eq!(bk.border_width_px, 2.0);
        assert_eq!(bk.active_press_offset, Some((2.0, 2.0)));
        assert_eq!(s0, Some(point(px(3.0), px(3.0))));
        assert_eq!(a0, Some(point(px(1.0), px(1.0))));

        let sz = resolve_button_size;
        let cmp = NorelScope::new().with_density(Density::Compact);
        assert_eq!(sz(Sz::Auto, Bs::SharpOutlined, &prec, None).height, 28.0);
        assert_eq!(sz(Sz::Auto, Bs::InkStamp, &paper, None).height, 36.0);
        assert_eq!(sz(Sz::Auto, Bs::InkStamp, &paper, Some(&cmp)).height, 28.0);
        let pill_pad = sz(Sz::Medium, Bs::TonalPill, &prec, None).pad_x;
        assert!(pill_pad > sz(Sz::Medium, Bs::SharpOutlined, &prec, None).pad_x);

        for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
            let sw = DesignPreset::swiss(mode);
            for v in [V::Primary, V::Secondary, V::Outline, V::Danger] {
                let tok = p(Bs::HardOffsetBlock, v, false, &sw, false);
                assert!(!tok.shadows.is_empty() && (tok.bg.a - 1.0).abs() < 1e-4);
            }
            assert!((p(Bs::HardOffsetBlock, V::Outline, true, &sw, false).bg.a - 1.0).abs() < 1e-4);
        }
        let out = p(Bs::HardOffsetBlock, V::Outline, false, &atmo, true);
        assert_eq!(out.bg, rgba_to_hsla(atmo.style.colors.surfaces.surface));
        assert!(!out.shadows.is_empty() && (out.bg.a - 1.0).abs() < 1e-4);
    }
}
