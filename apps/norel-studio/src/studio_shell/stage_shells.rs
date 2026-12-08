//! Six-topology [`ShellLayoutKind`] spatial shell composer for [`super::StudioShell`].
//!
//! Coordinates `NorelNavRail`, the center stage viewport, and the spring-animated
//! [`NorelDrawerReveal`] Inspector pane across all eight design languages with zero
//! permanent `.rounded().overflow_hidden()` clipping and zero trailing dead gaps.

use gpui_kit::component::h_flex;
use gpui_kit::{AnyElement, App, Div, ParentElement as _, Pixels, Styled as _, div, px};
use norel_design::{DesignPreset, RgbaColor, ShellLayoutKind, SurfaceLevel};
use norel_ui::{
    NorelDrawerReveal, NorelNavRail, PatternInset, active_backdrop_status, active_island_bg,
    active_surface_bg, island_box_shadows, resolve_pattern_chrome,
};

use crate::theme_ext::{color_with_alpha, resolve_specular_rim, rgba_hsla, specular_rim_overlay};

const COMPACT_ISLAND_VIEWPORT_PX: f32 = 800.0;

/// Pads a pattern stage by the shared concentric [`PatternInset`] so pattern corner radii
/// (`resolve_pattern_chrome(..).corner_radius`) sit exactly concentric with the shell curve.
fn pattern_stage_inset(stage: Div, inset: PatternInset) -> Div {
    stage
        .pt(px(inset.top))
        .pr(px(inset.right))
        .pb(px(inset.bottom))
        .pl(px(inset.left))
}

pub(super) fn floating_island_gap_px(preset: &DesignPreset, viewport_w: Pixels) -> f32 {
    if viewport_w < px(COMPACT_ISLAND_VIEWPORT_PX) {
        4.0
    } else {
        preset.style.spacing.island_gap_px.max(8.0)
    }
}

pub(super) fn hardware_chassis_gap_px(preset: &DesignPreset, viewport_w: Pixels) -> f32 {
    if viewport_w < px(COMPACT_ISLAND_VIEWPORT_PX) {
        4.0
    } else {
        preset.style.spacing.island_gap_px.max(6.0)
    }
}

/// Computes the animated leading seam gap handed to [`NorelDrawerReveal`] so closing the
/// Inspector collapses the stage-to-inspector gap smoothly to `0px` with zero dead trailing gap.
pub(super) fn inspector_leading_gap(preset: &DesignPreset, viewport_w: Pixels) -> Pixels {
    match preset.style.shell_layout {
        ShellLayoutKind::FloatingIsland => px(floating_island_gap_px(preset, viewport_w)),
        ShellLayoutKind::HardwareChassis => px(hardware_chassis_gap_px(preset, viewport_w)),
        ShellLayoutKind::DockedGrid
        | ShellLayoutKind::TonalBlocks
        | ShellLayoutKind::EditorialCanvas
        | ShellLayoutKind::SwissGrid => px(0.0),
    }
}

/// Composes the outer 3-pane Studio shell body for the active [`ShellLayoutKind`].
pub(super) fn render_shell_body(
    preset: &DesignPreset,
    viewport_w: Pixels,
    is_pattern: bool,
    nav_rail: NorelNavRail,
    stage: AnyElement,
    inspector_drawer: NorelDrawerReveal,
    cx: &App,
) -> Div {
    match preset.style.shell_layout {
        ShellLayoutKind::DockedGrid
        | ShellLayoutKind::EditorialCanvas
        | ShellLayoutKind::SwissGrid => h_flex()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .w_full()
            .overflow_hidden()
            .child(nav_rail)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .h_full()
                    .overflow_hidden()
                    .child(stage),
            )
            .child(inspector_drawer),
        ShellLayoutKind::TonalBlocks => {
            render_tonal_blocks_body(preset, is_pattern, nav_rail, stage, inspector_drawer, cx)
        }
        ShellLayoutKind::FloatingIsland => render_floating_island_body(
            preset,
            viewport_w,
            is_pattern,
            nav_rail,
            stage,
            inspector_drawer,
            cx,
        ),
        ShellLayoutKind::HardwareChassis => render_hardware_chassis_body(
            preset,
            viewport_w,
            is_pattern,
            nav_rail,
            stage,
            inspector_drawer,
            cx,
        ),
    }
}

fn render_tonal_blocks_body(
    preset: &DesignPreset,
    is_pattern: bool,
    nav_rail: NorelNavRail,
    stage: AnyElement,
    inspector_drawer: NorelDrawerReveal,
    cx: &App,
) -> Div {
    let chrome = resolve_pattern_chrome(&preset.style);
    let canvas_bg = rgba_hsla(active_surface_bg(SurfaceLevel::Canvas, cx));
    let mut inner_stage = div()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .w_full()
        .overflow_hidden();
    if is_pattern {
        inner_stage = pattern_stage_inset(inner_stage, chrome.stage_inset);
    }

    // Structural Inset Framing: symmetric top-rounded canvas (`chrome.shell_radius`) sits on the
    // outer container WITHOUT `.overflow_hidden()`, keeping clipping on the square inner viewport
    // (zero FastRoundedClip); patterns round their blocks concentrically inside it.
    let shell_r = px(chrome.shell_radius);
    h_flex()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .w_full()
        .overflow_hidden()
        .child(nav_rail)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .h_full()
                .rounded_tl(shell_r)
                .rounded_tr(shell_r)
                .bg(canvas_bg)
                .child(inner_stage.child(stage)),
        )
        .child(inspector_drawer)
}

fn render_floating_island_body(
    preset: &DesignPreset,
    viewport_w: Pixels,
    is_pattern: bool,
    nav_rail: NorelNavRail,
    stage: AnyElement,
    inspector_drawer: NorelDrawerReveal,
    cx: &App,
) -> Div {
    let style = &preset.style;
    let island_gap = floating_island_gap_px(preset, viewport_w);
    let translucent = active_backdrop_status(cx).0.is_translucent();
    let border_alpha = if translucent {
        style.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let island_bg = rgba_hsla(active_island_bg(cx));
    let island_border = color_with_alpha(style.colors.outline_variant, border_alpha);
    let rim_color = resolve_specular_rim(style);
    let shadows = island_box_shadows(style);
    let chrome = resolve_pattern_chrome(style);

    let mut inner_stage = div()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .w_full()
        .overflow_hidden();
    if is_pattern {
        inner_stage = pattern_stage_inset(inner_stage, chrome.stage_inset);
    } else {
        inner_stage = inner_stage.py(px(4.0));
    }

    // Structural Inset Framing: outer rounded glass island never chains `.overflow_hidden()`.
    let stage_island = div()
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .h_full()
        .rounded(px(chrome.shell_radius))
        .bg(island_bg)
        .border_1()
        .border_color(island_border)
        .shadow(shadows)
        .child(inner_stage.child(stage))
        .child(specular_rim_overlay(
            chrome.shell_radius - chrome.shell_border,
            rim_color,
        ));

    // Gap between stage and Inspector is animated by `NorelDrawerReveal::leading_gap(...)` so
    // closing the Inspector leaves `0px` dead trailing space.
    h_flex()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .w_full()
        .overflow_hidden()
        .child(nav_rail)
        .child(
            h_flex()
                .flex_1()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .h_full()
                .p(px(island_gap))
                .child(stage_island)
                .child(inspector_drawer),
        )
}

fn render_hardware_chassis_body(
    preset: &DesignPreset,
    viewport_w: Pixels,
    is_pattern: bool,
    nav_rail: NorelNavRail,
    stage: AnyElement,
    inspector_drawer: NorelDrawerReveal,
    cx: &App,
) -> Div {
    let style = &preset.style;
    let seam_gap = hardware_chassis_gap_px(preset, viewport_w);
    let seam_bg = rgba_hsla(active_surface_bg(SurfaceLevel::Lowest, cx));
    let panel_bg = rgba_hsla(active_surface_bg(SurfaceLevel::Canvas, cx));
    let panel_border = rgba_hsla(style.colors.outline);
    let rim_color = resolve_specular_rim(style);
    let lip_alpha = if style.mode.is_dark() { 0.42 } else { 0.22 };
    let bottom_lip = color_with_alpha(RgbaColor::from_hex(0x0A_0B_0E), lip_alpha);
    let shadows = island_box_shadows(style);
    let chrome = resolve_pattern_chrome(style);
    let inner_r = chrome.shell_radius - chrome.shell_border;

    let mut inner_stage = div()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .w_full()
        .overflow_hidden();
    if is_pattern {
        inner_stage = pattern_stage_inset(inner_stage, chrome.stage_inset);
    } else {
        inner_stage = inner_stage.py(px(2.0));
    }

    // Structural Inset Framing: outer beveled chassis panel never chains `.overflow_hidden()`.
    let stage_panel = div()
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .h_full()
        .rounded(px(chrome.shell_radius))
        .bg(panel_bg)
        .border_1()
        .border_color(panel_border)
        .shadow(shadows)
        .child(inner_stage.child(stage))
        .child(specular_rim_overlay(inner_r, rim_color))
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(px(inner_r))
                .border_b_2()
                .border_color(bottom_lip),
        );

    // Gap between stage and Inspector is animated by `NorelDrawerReveal::leading_gap(...)` so
    // closing the Inspector leaves `0px` dead trailing seam.
    h_flex()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .w_full()
        .overflow_hidden()
        .child(nav_rail)
        .child(
            h_flex()
                .flex_1()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .h_full()
                .bg(seam_bg)
                .p(px(seam_gap))
                .child(stage_panel)
                .child(inspector_drawer),
        )
}

#[cfg(test)]
mod tests {
    use norel_design::{DesignConfig, PlatformCapabilities, PresetId};

    use super::*;

    #[test]
    fn inspector_leading_gap_matches_topology_and_compact_viewport() {
        let caps = PlatformCapabilities::default();
        let wide = px(1280.0);
        let narrow = px(720.0);

        for id in [
            PresetId::Precision,
            PresetId::Tonal,
            PresetId::Paper,
            PresetId::Swiss,
            PresetId::Terminal,
        ] {
            let preset = DesignPreset::resolve(DesignConfig::for_preset(id), caps);
            assert_eq!(inspector_leading_gap(&preset, wide), px(0.0));
            assert_eq!(inspector_leading_gap(&preset, narrow), px(0.0));
        }

        for id in [PresetId::Atmosphere, PresetId::Ceramic] {
            let preset = DesignPreset::resolve(DesignConfig::for_preset(id), caps);
            assert!(
                f32::from(inspector_leading_gap(&preset, wide)) >= 8.0,
                "{id:?} should keep >= 8px wide floating island gap"
            );
            assert_eq!(inspector_leading_gap(&preset, narrow), px(4.0));
        }

        let ceramic = DesignPreset::resolve(DesignConfig::for_preset(PresetId::Ceramic), caps);
        assert_eq!(inspector_leading_gap(&ceramic, wide), px(12.0));

        let tactile = DesignPreset::resolve(DesignConfig::for_preset(PresetId::Tactile), caps);
        assert!(f32::from(inspector_leading_gap(&tactile, wide)) >= 6.0);
        assert_eq!(inspector_leading_gap(&tactile, narrow), px(4.0));
    }

    #[test]
    fn pattern_stage_inset_is_concentric_with_every_shell_curve() {
        let caps = PlatformCapabilities::default();
        let cases = [
            (PresetId::Precision, 0.0, 0.0),
            (PresetId::Tonal, 20.0, 12.0),
            (PresetId::Paper, 0.0, 0.0),
            (PresetId::Atmosphere, 14.0, 8.0),
            (PresetId::Tactile, 8.0, 4.0),
            (PresetId::Swiss, 0.0, 0.0),
            (PresetId::Terminal, 0.0, 0.0),
            (PresetId::Ceramic, 14.0, 8.0),
        ];
        assert_eq!(cases.len(), PresetId::ALL.len());
        for (id, outer, expected_inner) in cases {
            let preset = DesignPreset::resolve(DesignConfig::for_preset(id), caps);
            let m = resolve_pattern_chrome(&preset.style);
            assert_eq!(m.shell_radius, outer, "{id:?} shell radius");
            assert_eq!(m.corner_radius, expected_inner, "{id:?} inner radius");
            let inner = m.shell_radius - m.shell_border - m.stage_inset.top;
            assert!((inner.max(0.0) - m.corner_radius).abs() < 1e-6);
        }
    }

    #[test]
    fn island_shadows_project_soft_sculpted_glaze_only_for_ceramic() {
        let caps = PlatformCapabilities::default();
        for id in PresetId::ALL {
            let preset = DesignPreset::resolve(DesignConfig::for_preset(id), caps);
            let shadows = island_box_shadows(&preset.style);
            if id == PresetId::Ceramic {
                assert_eq!(shadows.len(), 3, "Ceramic island uses 3-layer SoftSculpted");
                assert!(shadows[2].inset, "Ceramic 3rd shadow is top glaze inset");
            } else {
                assert_eq!(shadows.len(), 1, "{id:?} island uses 1-layer Subtle shadow");
                assert!(!shadows[0].inset);
            }
        }
    }
}
