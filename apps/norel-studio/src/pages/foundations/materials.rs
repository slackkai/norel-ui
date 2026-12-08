//! Foundations / Styles & Materials page: 8-preset live comparison cards rendered via
//! `NorelScope::from_preset` + `NorelSurface`, the Slice 3 Live Custom Theme Mixer, Nested
//! `NorelScope` Split Demo, HCT Data & Named Palettes, 6-`CardStyle` paradigms, 6-tier
//! `BackdropSurfaceAlpha` ladder, and host fallback diagnostics.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{App, Div, ParentElement as _, SharedString, Styled as _, div, px, relative};
use norel_design::{
    BackdropCapability, BackdropFallbackReason, BorderStyle, CardStyle, DesignConfig, DesignPreset,
    NorelScope, PlatformCapabilities, PresetId, RgbaColor, SurfaceLevel,
};
use norel_ui::{NorelSurface, scoped_ui_font};

use super::materials_alpha::render_policy_and_alpha_section;
use super::materials_matrix::render_host_and_fallback_matrix;
use super::materials_mixer::{
    render_custom_theme_mixer, render_data_and_named_palettes, render_nested_scope_split,
};
use super::materials_preview::{
    render_preset_card_header, render_preset_metrics, render_preset_switch_button,
};
use crate::pages::{DemoActionHandler, StudioDemoState};
use crate::theme_ext::{color_with_alpha, render_page_header, render_section_label, rgba_hsla};

/// Renders the `Foundations / Styles & Materials` page.
#[allow(clippy::too_many_arguments)]
pub fn render_styles_and_materials(
    preset: &DesignPreset,
    demo: &StudioDemoState,
    caps: PlatformCapabilities,
    effective_backdrop: BackdropCapability,
    fallback_reason: BackdropFallbackReason,
    mono_font: &SharedString,
    cx: &App,
    on_action: DemoActionHandler,
) -> Div {
    let spacing = &preset.style.spacing;
    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(spacing.xl))
        .child(render_page_header(
            "Styles & Materials",
            "Eight design languages via scoped surfaces, live custom theme mixer, nested mixed-mode scopes, HCT palettes, and backdrop diagnostics.",
            preset,
        ))
        .child(render_eight_preset_comparison(
            preset,
            demo.mixer.active_custom_applied,
            caps,
            mono_font,
            cx,
            on_action.clone(),
        ))
        .child(render_custom_theme_mixer(
            preset,
            demo,
            caps,
            mono_font,
            cx,
            on_action.clone(),
        ))
        .child(render_nested_scope_split(
            preset,
            demo,
            cx,
            on_action.clone(),
        ))
        .child(render_data_and_named_palettes(preset, mono_font))
        .child(render_policy_and_alpha_section(
            preset,
            effective_backdrop,
            mono_font,
            on_action,
        ))
        .child(render_host_and_fallback_matrix(
            preset,
            caps,
            effective_backdrop,
            fallback_reason,
            mono_font,
        ))
}

fn render_eight_preset_comparison(
    active: &DesignPreset,
    custom_applied: bool,
    caps: PlatformCapabilities,
    mono_font: &SharedString,
    cx: &App,
    on_action: DemoActionHandler,
) -> Div {
    let mut grid = div()
        .flex()
        .flex_wrap()
        .gap(px(12.0))
        .w_full()
        .min_w(px(0.0));

    for (idx, preset_id) in PresetId::ALL.into_iter().enumerate() {
        let preview = DesignPreset::resolve(DesignConfig::for_preset(preset_id), caps);
        let is_active = !custom_applied && active.id == preset_id;
        grid = grid.child(render_preset_preview_card(
            idx,
            preset_id,
            &preview,
            is_active,
            active,
            mono_font,
            cx,
            on_action.clone(),
        ));
    }

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label(
            "8-Preset Live Comparison (Native CardStyle & ButtonStyle)",
            active,
        ))
        .child(grid)
}

#[allow(clippy::too_many_arguments)]
fn render_preset_preview_card(
    idx: usize,
    preset_id: PresetId,
    preview: &DesignPreset,
    is_active: bool,
    active: &DesignPreset,
    mono_font: &SharedString,
    cx: &App,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let ps = &preview.style;
    let pc = &ps.colors;
    let mut scope = NorelScope::from_preset(preview);
    if is_active {
        if ps.border_style == BorderStyle::None {
            scope = scope.with_border(true);
        }
        scope = scope.with_accent(pc.primary);
    }

    let swatches: [RgbaColor; 5] = [
        pc.surfaces.surface,
        pc.surfaces.surface_container,
        pc.primary,
        pc.primary_container,
        pc.secondary_container,
    ];
    let swatch_r = if ps.card_style == CardStyle::HardOffsetCard {
        0.0
    } else if ps.radius.pill <= 4.0 {
        ps.radius.sm.min(2.0)
    } else {
        ps.radius.sm.clamp(2.0, 5.0)
    };
    let switch_btn =
        render_preset_switch_button(idx, preset_id, preview, is_active, active, on_action);

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .scope(scope)
        .font_family(scoped_ui_font(preview, cx))
        .min_w(px(230.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(10.0))
                .child(render_preset_card_header(preset_id, preview, is_active))
                .child(render_swatch_strip(&swatches, pc.outline_variant, swatch_r))
                .child(
                    div()
                        .min_h(px(36.0))
                        .text_size(px(ps.typography.caption_px))
                        .line_height(relative(1.4))
                        .text_color(rgba_hsla(pc.on_surface_muted))
                        .child(preset_id.description()),
                )
                .child(render_preset_metrics(preview, mono_font))
                .child(h_flex().w_full().pt(px(2.0)).child(switch_btn)),
        )
}

fn render_swatch_strip(swatches: &[RgbaColor; 5], border: RgbaColor, radius_px: f32) -> Div {
    let mut strip = h_flex().w_full().min_w(px(0.0)).gap(px(6.0));
    for color in swatches {
        strip = strip.child(
            div()
                .flex_1()
                .h(px(18.0))
                .rounded(px(radius_px))
                .bg(rgba_hsla(*color))
                .border_1()
                .border_color(color_with_alpha(border, 0.5)),
        );
    }
    strip
}
