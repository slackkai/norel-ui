//! Pure eight-language dock chrome resolver for [`crate::dock_skin`] / [`crate::dock_tabs`]:
//! every decision derives from `StyleSpec` tokens, never from a preset identity.

use gpui_kit::base::{ResizeHandleContext, ResizeHandleState};
use gpui_kit::{AnyElement, Axis, Hsla, IntoElement, Styled as _, div, px, transparent_black};
use norel_design::color::RgbaColor;
use norel_design::pal::BackdropCapability;
use norel_design::spec::{BorderStyle, CardStyle, ShadowElevation, StyleSpec, SurfaceLevel};

use crate::theme_bridge::{color_with_alpha, rgba_to_hsla};

/// Inset that keeps a square, clipped body fully inside a rounded card of radius `r`.
pub(crate) fn concentric_inset_px(radius_px: f32, border_px: f32) -> f32 {
    (radius_px * 0.3).ceil() + border_px // 0.3 >= 1 - 1/sqrt(2) ~= 0.293
}

/// How a tab group's outer frame is painted (never rounded: base clips every group):
/// `All1` = 1px box, `Rules` = top + bottom rules only, `Gap` = border in the gutter colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GroupBorder {
    None,
    All1(Hsla),
    Rules(Hsla),
    Gap { px: f32, color: Hsla },
}

/// Active-tab painting language.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TabIndicator {
    Underline { thickness_px: f32, color: Hsla },
    InkBlock { bg: Hsla, fg: Hsla },
    ReverseVideo { bg: Hsla, fg: Hsla },
    Keycap { bg: Hsla, lip: Hsla, rim: Hsla },
    GlassPill { bg: Hsla, rim: Hsla },
    TonalPill { bg: Hsla, fg: Hsla },
}

/// Fully resolved dock chrome for one `StyleSpec` + backdrop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DockSkinVisual {
    pub gutter_bg: Hsla,
    pub group_bg: Hsla,
    pub group_border: GroupBorder,
    pub strip_bg: Hsla,
    pub strip_rule: Option<(f32, Hsla)>,
    pub strip_rim: Option<Hsla>,
    pub strip_height_px: f32,
    pub tab: TabIndicator,
    pub tab_radius_px: f32,
    pub tab_fg: Hsla,
    pub tab_fg_muted: Hsla,
    pub mono: bool,
    pub serif_title: bool,
    pub handle_rest: Option<(f32, Hsla)>,
    pub handle_active: (f32, Hsla),
    pub drop_fill: Hsla,
    pub drop_border: Option<(f32, Hsla)>,
}

/// Token-derived precedence rows (first match wins). Names are for readers only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DockLanguage {
    BoldInk,
    Mono,
    Beveled,
    Glass,
    Editorial,
    Sculpted,
    Tonal,
    Hairline,
}

fn classify(style: &StyleSpec) -> DockLanguage {
    use DockLanguage as L;
    let (bs, cs) = (style.border_style, style.card_style);
    let rows = [
        (bs == BorderStyle::BoldInk, L::BoldInk),
        (style.use_mono_ui, L::Mono),
        (bs == BorderStyle::BeveledChassis, L::Beveled),
        (cs == CardStyle::SpecularGlass, L::Glass),
        (
            bs == BorderStyle::EditorialRule || cs == CardStyle::EditorialRule,
            L::Editorial,
        ),
        (
            style.card_shadow == ShadowElevation::SoftSculpted,
            L::Sculpted,
        ),
        (
            bs == BorderStyle::None || cs == CardStyle::BorderlessTonal,
            L::Tonal,
        ),
    ];
    rows.into_iter()
        .find(|(hit, _)| *hit)
        .map_or(L::Hairline, |(_, lang)| lang)
}

fn solid(c: RgbaColor) -> Hsla {
    rgba_to_hsla(c.with_alpha(255))
}

/// Resolves the full dock chrome for `style` on `backdrop` (pure, unit-tested).
pub(crate) fn resolve_dock_skin_visual(
    style: &StyleSpec,
    backdrop: BackdropCapability,
) -> DockSkinVisual {
    let c = &style.colors;
    let s = c.surfaces;
    let surface = solid(s.surface);
    // Row 8 (Hairline) is the baseline every other row edits.
    let mut v = DockSkinVisual {
        gutter_bg: surface,
        group_bg: surface,
        group_border: GroupBorder::None,
        strip_bg: solid(s.surface_container_low),
        strip_rule: Some((1.0, solid(c.outline_variant))),
        strip_rim: None,
        strip_height_px: (style.spacing.control_height - 4.0).clamp(26.0, 34.0),
        tab: TabIndicator::Underline {
            thickness_px: 2.0,
            color: solid(c.primary),
        },
        tab_radius_px: 0.0,
        tab_fg: solid(c.on_surface),
        tab_fg_muted: solid(c.on_surface_muted),
        mono: style.use_mono_ui,
        serif_title: style.use_serif_headings,
        handle_rest: Some((1.0, solid(c.outline_variant))),
        handle_active: (2.0, solid(c.primary)),
        drop_fill: color_with_alpha(c.primary, 0.12),
        drop_border: Some((1.0, solid(c.primary))),
    };
    let lang = classify(style);
    apply_framed(&mut v, lang, style);
    apply_gapped(&mut v, lang, style, backdrop);
    v
}

fn specular_rim(style: &StyleSpec) -> Option<Hsla> {
    (style.specular_rim_alpha > 0.0)
        .then(|| color_with_alpha(style.specular_rim_color, style.specular_rim_alpha))
}

/// Rows 1, 2, 3 and 5: boxed / ruled groups separated by a painted handle line.
fn apply_framed(v: &mut DockSkinVisual, lang: DockLanguage, style: &StyleSpec) {
    let c = &style.colors;
    let s = c.surfaces;
    let (outline, variant, primary) =
        (solid(c.outline), solid(c.outline_variant), solid(c.primary));
    match lang {
        DockLanguage::BoldInk => {
            v.group_border = GroupBorder::All1(outline);
            v.strip_bg = solid(s.surface);
            v.strip_rule = Some((2.0, outline));
            let (bg, fg) = (outline, solid(s.surface));
            v.tab = TabIndicator::InkBlock { bg, fg };
            v.handle_rest = Some((1.0, outline));
            v.drop_fill = color_with_alpha(c.primary, 0.16);
            v.drop_border = Some((2.0, primary));
        }
        DockLanguage::Mono => {
            v.group_border = GroupBorder::All1(variant);
            let (bg, fg) = (primary, solid(c.on_primary));
            v.tab = TabIndicator::ReverseVideo { bg, fg };
            v.handle_rest = None;
            v.handle_active = (1.0, primary);
        }
        DockLanguage::Beveled => {
            let rim = specular_rim(style).unwrap_or_else(|| solid(s.surface_container_highest));
            v.gutter_bg = solid(s.surface_container_lowest);
            v.group_bg = solid(s.surface_container_low);
            v.group_border = GroupBorder::All1(outline);
            v.strip_bg = solid(s.surface_container);
            v.strip_rim = specular_rim(style);
            v.strip_rule = Some((1.0, outline));
            let (bg, lip) = (solid(s.surface_container_highest), outline);
            v.tab = TabIndicator::Keycap { bg, lip, rim };
            v.tab_radius_px = style.radius.button;
            v.handle_rest = Some((1.0, solid(s.surface_container_lowest)));
            v.drop_fill = color_with_alpha(c.primary, 0.14);
        }
        DockLanguage::Editorial => {
            let ink = solid(c.on_surface);
            v.group_border = GroupBorder::Rules(outline);
            v.strip_bg = solid(s.surface);
            v.tab = TabIndicator::Underline {
                thickness_px: 2.0,
                color: ink,
            };
            v.handle_active = (1.0, ink);
            v.drop_fill = color_with_alpha(c.primary, 0.10);
            v.drop_border = Some((1.0, ink));
        }
        _ => {}
    }
}

/// Rows 4, 6 and 7: floating groups separated by a 3px gutter-coloured gap.
fn apply_gapped(
    v: &mut DockSkinVisual,
    lang: DockLanguage,
    style: &StyleSpec,
    backdrop: BackdropCapability,
) {
    use DockLanguage as L;
    let c = &style.colors;
    let s = c.surfaces;
    let half = v.strip_height_px / 2.0;
    if !matches!(lang, L::Glass | L::Sculpted | L::Tonal) {
        return;
    }
    v.handle_rest = None;
    v.strip_rule = None;
    v.drop_border = None;
    v.group_bg = solid(s.surface_container_low);
    let bg = solid(c.secondary_container);
    let fg = solid(c.on_secondary_container);
    let pebble = TabIndicator::TonalPill { bg, fg };
    match lang {
        L::Glass => {
            let tr = backdrop.is_translucent();
            v.gutter_bg = rgba_to_hsla(style.surface_bg_for_backdrop(SurfaceLevel::Canvas, tr));
            v.group_bg = rgba_to_hsla(style.surface_bg_for_backdrop(SurfaceLevel::Low, tr));
            v.strip_rim = specular_rim(style);
            let bg = color_with_alpha(c.primary, 0.18);
            let rim = color_with_alpha(c.primary, 0.45);
            v.tab = TabIndicator::GlassPill { bg, rim };
            v.tab_radius_px = style.radius.md;
            v.handle_active = (2.0, color_with_alpha(c.primary, 0.80));
            v.drop_fill = color_with_alpha(c.primary, 0.20);
            v.drop_border = Some((1.0, color_with_alpha(c.primary, 0.60)));
        }
        L::Sculpted => {
            v.strip_rim = specular_rim(style);
            v.tab = pebble;
            v.tab_radius_px = style.radius.button.min(half);
            v.drop_fill = color_with_alpha(c.primary, 0.14);
        }
        _ => {
            v.tab = pebble;
            v.tab_radius_px = half;
            v.drop_fill = color_with_alpha(c.primary_container, 0.60);
        }
    }
    v.strip_bg = v.group_bg;
    let color = v.gutter_bg;
    v.group_border = GroupBorder::Gap { px: 3.0, color };
}

/// Paints a split divider's visible bar; event-driven state swaps only (0 % idle CPU).
pub(crate) fn paint_split_handle(handle: &ResizeHandleContext, v: &DockSkinVisual) -> AnyElement {
    let (t, color) = match handle.state() {
        ResizeHandleState::Idle => v.handle_rest.unwrap_or((1.0, transparent_black())),
        _ => v.handle_active,
    };
    let bar = div().flex_none().bg(color);
    match handle.axis() {
        Axis::Horizontal => bar.w(px(t)).h_full(),
        _ => bar.h(px(t)).w_full(),
    }
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignConfig, DesignPreset, PresetId};
    use norel_design::spec::ThemeMode;
    use std::collections::HashSet;

    // `PresetId::ALL`: Precision, Tonal, Paper, Atmosphere, Tactile, Swiss, Terminal, Ceramic.
    const INSET: [f32; 8] = [3.0, 6.0, 2.0, 6.0, 4.0, 2.0, 2.0, 6.0];
    const ROWS: &str = concat!(
        "Underline:None TonalPill:Gap Underline:Rules GlassPill:Gap ",
        "Keycap:All1 InkBlock:All1 ReverseVideo:All1 TonalPill:Gap"
    );

    fn style(id: PresetId, mode: ThemeMode) -> StyleSpec {
        let mut cfg = DesignConfig::for_preset(id);
        cfg.mode = mode;
        let caps = PlatformCapabilities::windows_runtime(26_100, false, true);
        DesignPreset::resolve(cfg, caps).style
    }

    #[test]
    fn concentric_inset_matches_frozen_table() {
        for (id, want) in PresetId::ALL.into_iter().zip(INSET) {
            let st = style(id, ThemeMode::Light);
            // `BorderStyle` order: None, Hairline, EditorialRule, BeveledChassis, BoldInk.
            let bw = [0.0, 1.0, 1.0, 1.0, 2.0][st.border_style as usize];
            let got = concentric_inset_px(st.radius.card, bw);
            assert!((got - want).abs() < 1e-4, "{id:?}: {got} != {want}");
        }
    }

    #[test]
    fn eight_presets_by_two_modes_hold_dock_invariants() {
        let mut rows = HashSet::new();
        for (i, id) in PresetId::ALL.into_iter().enumerate() {
            let row = ROWS.split(' ').nth(i).and_then(|r| r.split_once(':'));
            let (tab, border) = row.unwrap_or_default();
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                let st = style(id, mode);
                let (c, s) = (&st.colors, st.colors.surfaces);
                for bd in [BackdropCapability::Opaque, st.resolved_backdrop] {
                    let v = resolve_dock_skin_visual(&st, bd);
                    let glass = st.card_style == CardStyle::SpecularGlass && bd.is_translucent();
                    assert!(glass || v.group_bg.a >= 0.999, "{id:?} group_bg");
                    assert!(v.handle_active.0 == 1.0 || v.handle_active.0 == 2.0);
                    assert!((26.0..=34.0).contains(&v.strip_height_px));
                    assert!(format!("{:?}", v.tab).starts_with(tab), "{id:?} tab");
                    assert!(format!("{:?}", v.group_border).starts_with(border));
                    if let TabIndicator::InkBlock { bg, fg }
                    | TabIndicator::ReverseVideo { bg, fg } = v.tab
                    {
                        let pairs = [(c.outline, s.surface), (c.primary, c.on_primary)];
                        let (a, b) = pairs[usize::from(st.use_mono_ui)];
                        assert!(bg == solid(a) && fg == solid(b));
                        assert!(a.contrast_ratio(b) >= 4.5, "{id:?}/{mode:?} tab contrast");
                    }
                    rows.insert((tab, border, v.strip_rim.is_some()));
                }
            }
        }
        assert_eq!(rows.len(), 8, "every precedence row must be reachable");
    }
}
