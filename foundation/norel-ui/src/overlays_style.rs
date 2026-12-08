//! Pure eight-language visual token resolution for Norel overlays
//! (`Dialog`, `Sheet`, `Popover`, `Tooltip`, and `Toast`), zero `PresetId` branches.

use gpui_kit::component::{Placement, v_flex};
use gpui_kit::{
    AnyElement, BoxShadow, Div, Hsla, ParentElement as _, Refineable as _, SharedString,
    StyleRefinement, Styled, div, point, prelude::FluentBuilder as _, px,
};
use norel_design::color::RgbaColor;
use norel_design::pal::BackdropCapability;
use norel_design::spec::{BorderStyle, CardStyle, ShadowElevation, StyleSpec, SurfaceLevel};

use crate::theme_bridge::{
    color_with_alpha, hard_offset_box_shadow, rgba_to_hsla, shadow_box_shadows,
    soft_sculpted_overlay_shadows,
};

/// Floating overlay family used to select surface rung, corner radius, and border fallback.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum OverlayKind {
    Dialog,
    Sheet,
    Popover,
    Tooltip,
    Toast,
}

/// Resolved visual chrome tokens for an overlay surface across all eight design languages.
#[derive(Clone, Debug)]
pub(crate) struct OverlayChromeVisual {
    pub bg: RgbaColor,
    pub fg: RgbaColor,
    pub border_width_px: f32,
    pub border_color: Hsla,
    pub radius_px: f32,
    pub shadows: Vec<BoxShadow>,
    pub specular_rim: Option<Hsla>,
    pub bottom_bevel: Option<Hsla>,
    pub is_bold_ink: bool,
    pub use_serif_title: bool,
}

/// Resolves complete eight-language overlay chrome from pure design tokens and backdrop capability.
///
/// Enforces the opaque invariant: whenever a hard-offset shadow is active (`BorderStyle::BoldInk`
/// or `overlay_shadow == ShadowElevation::HardOffset`), `bg` is forced opaque (`a = 255`).
#[must_use]
pub(crate) fn resolve_overlay_chrome(
    s: &StyleSpec,
    backdrop: BackdropCapability,
    kind: OverlayKind,
) -> OverlayChromeVisual {
    let bold = s.border_style == BorderStyle::BoldInk;
    let hard = bold || s.overlay_shadow == ShadowElevation::HardOffset;
    let bev = s.border_style == BorderStyle::BeveledChassis;
    let glass = !hard && s.card_style == CardStyle::SpecularGlass && backdrop.is_translucent();
    let lvl = if kind == OverlayKind::Sheet {
        SurfaceLevel::Default
    } else {
        SurfaceLevel::High
    };
    let bg = s.surface_bg_for_backdrop(lvl, glass);
    let bg = if glass { bg } else { bg.with_alpha(255) };
    let (bw, bc) = resolve_border(s, kind, glass);
    let ink = if bw > 0.0 {
        bc
    } else {
        rgba_to_hsla(s.colors.outline)
    };
    let shadows = if hard {
        vec![hard_offset_box_shadow(3.0, ink)]
    } else if s.overlay_shadow == ShadowElevation::SoftSculpted {
        soft_sculpted_overlay_shadows(s.mode.is_dark())
    } else {
        shadow_box_shadows(s.overlay_shadow, s.mode.is_dark())
    };
    let radius_px = match kind {
        OverlayKind::Sheet => 0.0,
        _ if bold => 0.0,
        OverlayKind::Dialog | OverlayKind::Toast => s.radius.lg,
        OverlayKind::Popover | OverlayKind::Tooltip => s.radius.md,
    };
    let bev_a = if s.mode.is_dark() { 0.42 } else { 0.22 };
    OverlayChromeVisual {
        bg,
        fg: s.colors.on_surface,
        border_width_px: bw,
        border_color: bc,
        radius_px,
        shadows,
        specular_rim: resolve_rim(s, bev, glass),
        bottom_bevel: bev.then(|| color_with_alpha(RgbaColor::from_hex(0x0A_0B_0E), bev_a)),
        is_bold_ink: bold,
        use_serif_title: s.use_serif_headings,
    }
}

/// Applies resolved surface chrome (`bg`, `fg`, font, radius, `0px`/`1px`/`2px` border).
pub(crate) fn apply_overlay_surface_chrome<T: Styled>(
    el: T,
    c: &OverlayChromeVisual,
    font: SharedString,
) -> T {
    let el = el
        .bg(rgba_to_hsla(c.bg))
        .text_color(rgba_to_hsla(c.fg))
        .font_family(font)
        .rounded(px(c.radius_px));
    if c.border_width_px >= 1.5 {
        el.border_2().border_color(c.border_color)
    } else if c.border_width_px > 0.0 {
        el.border_1().border_color(c.border_color)
    } else {
        el.border_0()
    }
}

/// Paints an eight-language floating popover surface with specular rim and Tactile bottom bevel.
pub(crate) fn paint_popover_surface(
    c: &OverlayChromeVisual,
    font: SharedString,
    style: &StyleRefinement,
    body: Option<AnyElement>,
) -> Div {
    let r = (c.radius_px - c.border_width_px).max(0.0);
    let bevel = c.specular_rim.is_some() || c.bottom_bevel.is_some();
    let base = v_flex()
        .when(bevel, |t| t.relative())
        .p(px(12.0))
        .when(!c.shadows.is_empty(), |t| t.shadow(c.shadows.clone()));
    let mut s = apply_overlay_surface_chrome(base, c, font);
    s.style().refine(style);
    let rim = |col: Hsla, bot: bool| {
        let d = div().absolute().inset_0().rounded(px(r)).border_color(col);
        if bot { d.border_b_2() } else { d.border_t_1() }
    };
    s.when_some(body, |t, el| t.child(el))
        .when_some(c.specular_rim, |t, col| t.child(rim(col, false)))
        .when_some(c.bottom_bevel, |t, col| t.child(rim(col, true)))
}

/// Resolves edge-aware [`Sheet`] shadows so `HardOffset` projects into the visible workspace.
pub(crate) fn resolve_sheet_shadows(
    s: &StyleSpec,
    c: &OverlayChromeVisual,
    placement: Placement,
) -> Vec<BoxShadow> {
    if !(c.is_bold_ink || s.overlay_shadow == ShadowElevation::HardOffset) {
        return c.shadows.clone();
    }
    let (dx, dy) = match placement {
        Placement::Right => (-3.0, 0.0),
        Placement::Left => (3.0, 0.0),
        Placement::Top => (0.0, 3.0),
        Placement::Bottom => (0.0, -3.0),
    };
    let col = if c.border_width_px > 0.0 {
        c.border_color
    } else {
        rgba_to_hsla(s.colors.outline)
    };
    let mut sh = hard_offset_box_shadow(0.0, col);
    sh.offset = point(px(dx), px(dy));
    vec![sh]
}

fn resolve_border(s: &StyleSpec, k: OverlayKind, glass: bool) -> (f32, Hsla) {
    let a = if glass {
        s.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let hair = color_with_alpha(s.colors.outline_variant, a);
    match s.border_style {
        BorderStyle::BoldInk => (2.0, rgba_to_hsla(s.colors.outline)),
        BorderStyle::BeveledChassis => (1.0, rgba_to_hsla(s.colors.outline)),
        BorderStyle::Hairline | BorderStyle::EditorialRule => (1.0, hair),
        BorderStyle::None if matches!(k, OverlayKind::Tooltip | OverlayKind::Toast) => (1.0, hair),
        BorderStyle::None => (0.0, Hsla::transparent_black()),
    }
}

fn resolve_rim(s: &StyleSpec, bev: bool, glass: bool) -> Option<Hsla> {
    if !bev && !glass {
        return None;
    }
    let dk = s.mode.is_dark();
    let (rgb, a) = if s.specular_rim_alpha > 0.0 {
        (s.specular_rim_color, s.specular_rim_alpha)
    } else if bev {
        (
            RgbaColor::from_hex(0xFF_FF_FF),
            if dk { 0.14 } else { 0.72 },
        )
    } else {
        let hex = if dk { 0xE6_EE_FF } else { 0xFF_FF_FF };
        (RgbaColor::from_hex(hex), if dk { 0.18 } else { 0.78 })
    };
    Some(color_with_alpha(rgb, a))
}

#[cfg(test)]
mod tests {
    use super::*;
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignConfig, DesignPreset, PresetId as P, SeedColor};
    use norel_design::spec::ThemeMode as M;

    use OverlayKind as K;
    const KINDS: [K; 5] = [K::Dialog, K::Sheet, K::Popover, K::Tooltip, K::Toast];

    fn check(pid: P, mode: M, c: &OverlayChromeVisual, bd: BackdropCapability, k: K) {
        let (bw, rim, bev) = (
            c.border_width_px,
            c.specular_rim.is_some(),
            c.bottom_bevel.is_some(),
        );
        let eq = |a: f32, b: f32| (a - b).abs() < 1e-6;
        assert!(k != K::Sheet || eq(c.radius_px, 0.0));
        match pid {
            P::Swiss => {
                assert!(c.is_bold_ink && eq(bw, 2.0) && eq(c.radius_px, 0.0) && c.bg.a == 255);
                assert!(!rim && !bev && c.shadows[0].offset == point(px(3.0), px(3.0)));
                assert_eq!(c.shadows[0].blur_radius, px(0.0));
            }
            P::Tactile => assert!(eq(bw, 1.0) && c.bg.a == 255 && rim && bev),
            P::Atmosphere => {
                let glass_alpha = bd.is_translucent() && mode != M::Oled;
                assert!(eq(bw, 1.0) && !bev && (c.bg.a < 255) == glass_alpha);
                assert_eq!(rim, bd.is_translucent());
            }
            P::Tonal => {
                let w = if matches!(k, K::Tooltip | K::Toast) {
                    1.0
                } else {
                    0.0
                };
                assert!(c.bg.a == 255 && eq(bw, w) && !rim && !bev);
            }
            P::Precision | P::Paper => {
                assert!(c.bg.a == 255 && eq(bw, 1.0) && !rim && !bev);
            }
            P::Terminal => {
                assert!(c.bg.a == 255 && eq(bw, 1.0) && !rim && !bev && c.shadows.len() == 2);
                assert!(k == K::Sheet || eq(c.radius_px, 2.0));
            }
            P::Ceramic => {
                assert!(c.bg.a == 255 && eq(bw, 1.0) && !rim && !bev && c.shadows.len() == 4);
                assert!(c.shadows[2].inset && !c.shadows[3].inset);
                assert_eq!(c.shadows[3].offset, point(px(0.0), px(18.0)));
                assert_eq!(c.shadows[3].blur_radius, px(44.0));
                assert_eq!(c.shadows[3].spread_radius, px(-6.0));
            }
        }
    }

    #[test]
    fn all_24_preset_mode_combos_and_5_overlay_kinds_satisfy_chrome_invariants() {
        assert_eq!(P::ALL.len(), 8);
        let w = PlatformCapabilities::windows_runtime(26_100, false, true);
        for pid in P::ALL {
            for mode in [M::Light, M::Dark, M::Oled] {
                let mut cfg = DesignConfig::for_preset(pid);
                cfg.mode = mode;
                if pid == P::Tonal {
                    cfg.seed = SeedColor::Indigo;
                }
                let p = DesignPreset::resolve(cfg, w);
                for k in KINDS {
                    for bd in [BackdropCapability::Opaque, BackdropCapability::Mica] {
                        let c = resolve_overlay_chrome(&p.style, bd, k);
                        assert!(c.fg == p.style.colors.on_surface);
                        assert!(c.use_serif_title == (pid == P::Paper));
                        check(pid, mode, &c, bd, k);
                    }
                }
            }
        }
    }

    #[test]
    fn hard_offset_shadow_forces_opaque_bg_on_glass_mica_and_sheet_direction() {
        let w = PlatformCapabilities::windows_runtime(26_100, false, true);
        let b = DesignPreset::builder(P::Atmosphere).mode(M::Dark);
        let mut s = b.overlay_shadow(ShadowElevation::HardOffset).build().style;
        s.backdrop_alpha = DesignPreset::atmosphere(M::Dark, w).style.backdrop_alpha;
        for k in KINDS {
            let c = resolve_overlay_chrome(&s, BackdropCapability::Mica, k);
            assert!(c.bg.a == 255 && c.specular_rim.is_none() && c.shadows.len() == 1);
        }
        let sh = resolve_overlay_chrome(&s, BackdropCapability::Mica, K::Sheet);
        let dir = resolve_sheet_shadows(&s, &sh, Placement::Right);
        assert_eq!(dir[0].offset, point(px(-3.0), px(0.0)));
    }
}
