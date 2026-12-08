//! Individual sections rendered inside the collapsible right-hand Inspector.

use gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    Div, InteractiveElement as _, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use norel_design::{Density, DesignPreset, PresetId, ReduceMotionMode, ThemeMode};
use norel_ui::{NorelButton, NorelExpand};

use super::controls::{inspector_inset_box, render_segmented_row, section_title};
use super::{CodeExportTab, InspectorAction, InspectorHandler, InspectorState};
use crate::theme_ext::{color_with_alpha, rgba_hsla};

pub(super) fn render_preset_section(
    state: &InspectorState,
    preset: &DesignPreset,
    serif_font: &SharedString,
    on_action: InspectorHandler,
) -> Div {
    let colors = &preset.style.colors;
    let row0 = [
        (
            PresetId::Precision.label(),
            state.config.preset == PresetId::Precision,
            InspectorAction::SetPreset(PresetId::Precision),
        ),
        (
            PresetId::Tonal.label(),
            state.config.preset == PresetId::Tonal,
            InspectorAction::SetPreset(PresetId::Tonal),
        ),
    ];
    let row1 = [
        (
            PresetId::Paper.label(),
            state.config.preset == PresetId::Paper,
            InspectorAction::SetPreset(PresetId::Paper),
        ),
        (
            PresetId::Atmosphere.label(),
            state.config.preset == PresetId::Atmosphere,
            InspectorAction::SetPreset(PresetId::Atmosphere),
        ),
    ];
    let row2 = [
        (
            PresetId::Tactile.label(),
            state.config.preset == PresetId::Tactile,
            InspectorAction::SetPreset(PresetId::Tactile),
        ),
        (
            PresetId::Swiss.label(),
            state.config.preset == PresetId::Swiss,
            InspectorAction::SetPreset(PresetId::Swiss),
        ),
    ];

    v_flex()
        .gap(px(6.0))
        .min_w(px(0.0))
        .child(section_title("Preset", preset, serif_font))
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(4.0))
                .child(render_segmented_row(
                    "inspector-preset-r0",
                    &row0,
                    on_action.clone(),
                ))
                .child(render_segmented_row(
                    "inspector-preset-r1",
                    &row1,
                    on_action.clone(),
                ))
                .child(render_segmented_row(
                    "inspector-preset-r2",
                    &row2,
                    on_action,
                )),
        )
        .child(
            div()
                .min_h(px(32.0))
                .text_size(px(preset.style.typography.caption_px))
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child(state.config.preset.description()),
        )
}

pub(super) fn render_mode_section(
    state: &InspectorState,
    preset: &DesignPreset,
    serif_font: &SharedString,
    on_action: InspectorHandler,
) -> Div {
    let items = [
        (
            ThemeMode::Light.label(),
            state.config.mode == ThemeMode::Light,
            InspectorAction::SetMode(ThemeMode::Light),
        ),
        (
            ThemeMode::Dark.label(),
            state.config.mode == ThemeMode::Dark,
            InspectorAction::SetMode(ThemeMode::Dark),
        ),
        (
            ThemeMode::Oled.label(),
            state.config.mode == ThemeMode::Oled,
            InspectorAction::SetMode(ThemeMode::Oled),
        ),
    ];

    v_flex()
        .gap(px(6.0))
        .min_w(px(0.0))
        .child(section_title("Appearance", preset, serif_font))
        .child(render_segmented_row("inspector-mode", &items, on_action))
}

pub(super) fn render_density_section(
    state: &InspectorState,
    preset: &DesignPreset,
    serif_font: &SharedString,
    on_action: InspectorHandler,
) -> Div {
    let effective = state.config.effective_density();
    let items = [
        (
            Density::Compact.label(),
            effective == Density::Compact,
            InspectorAction::SetDensity(Density::Compact),
        ),
        (
            Density::Standard.label(),
            effective == Density::Standard,
            InspectorAction::SetDensity(Density::Standard),
        ),
        (
            Density::Comfortable.label(),
            effective == Density::Comfortable,
            InspectorAction::SetDensity(Density::Comfortable),
        ),
    ];

    v_flex()
        .gap(px(6.0))
        .min_w(px(0.0))
        .child(section_title("Density", preset, serif_font))
        .child(render_segmented_row("inspector-density", &items, on_action))
}

pub(super) fn render_motion_section(
    state: &InspectorState,
    preset: &DesignPreset,
    effective_reduced_motion: bool,
    serif_font: &SharedString,
    on_action: InspectorHandler,
) -> Div {
    let colors = &preset.style.colors;
    let items = [
        (
            ReduceMotionMode::System.label(),
            state.config.reduce_motion == ReduceMotionMode::System,
            InspectorAction::SetReduceMotion(ReduceMotionMode::System),
        ),
        (
            ReduceMotionMode::Reduce.label(),
            state.config.reduce_motion == ReduceMotionMode::Reduce,
            InspectorAction::SetReduceMotion(ReduceMotionMode::Reduce),
        ),
        (
            ReduceMotionMode::Allow.label(),
            state.config.reduce_motion == ReduceMotionMode::Allow,
            InspectorAction::SetReduceMotion(ReduceMotionMode::Allow),
        ),
    ];

    let status = if effective_reduced_motion {
        "Active: animations reduced"
    } else {
        "Active: analytic springs enabled"
    };

    v_flex()
        .gap(px(6.0))
        .min_w(px(0.0))
        .child(section_title("Motion", preset, serif_font))
        .child(render_segmented_row("inspector-motion", &items, on_action))
        .child(
            div()
                .h(px(18.0))
                .text_size(px(preset.style.typography.caption_px))
                .text_color(rgba_hsla(colors.on_surface_muted))
                .whitespace_nowrap()
                .child(status),
        )
}

pub(super) fn render_export_section(
    state: &InspectorState,
    preset: &DesignPreset,
    mono_font: &SharedString,
    serif_font: &SharedString,
    translucent: bool,
    on_action: InspectorHandler,
) -> Div {
    let colors = &preset.style.colors;
    let toggle_handler = on_action.clone();
    let chevron = if state.show_export_drawer {
        IconName::ChevronDown
    } else {
        IconName::ChevronRight
    };

    let mut export_expand = NorelExpand::new("inspector-export-expand", state.show_export_drawer)
        .w_full()
        .min_w(px(0.0));
    if state.show_export_drawer || state.export_drawer_ever_opened {
        export_expand = export_expand.child(render_export_drawer(
            state,
            preset,
            mono_font,
            translucent,
            on_action,
        ));
    }

    v_flex()
        .gap(px(8.0))
        .min_w(px(0.0))
        .pt(px(4.0))
        .border_t_1()
        .border_color(color_with_alpha(colors.outline_variant, 0.5))
        .child(
            h_flex()
                .id("inspector-export-toggle")
                .w_full()
                .py(px(4.0))
                .justify_between()
                .items_center()
                .cursor_pointer()
                .on_click(move |_, window, cx| {
                    toggle_handler(InspectorAction::ToggleExportDrawer, window, cx)
                })
                .child(section_title("Export Config", preset, serif_font))
                .child(
                    Icon::new(chevron)
                        .small()
                        .text_color(rgba_hsla(colors.on_surface_muted)),
                ),
        )
        .child(export_expand)
}

fn render_export_drawer(
    state: &InspectorState,
    preset: &DesignPreset,
    mono_font: &SharedString,
    translucent: bool,
    on_action: InspectorHandler,
) -> Div {
    let colors = &preset.style.colors;
    let tabs = [
        (
            "JSON",
            state.export_tab == CodeExportTab::Json,
            InspectorAction::SetExportTab(CodeExportTab::Json),
        ),
        (
            "Rust",
            state.export_tab == CodeExportTab::RustSnippet,
            InspectorAction::SetExportTab(CodeExportTab::RustSnippet),
        ),
    ];
    let copy_handler = on_action.clone();
    let snippet = state.cached_export_text.clone();
    let code_block = div()
        .w_full()
        .min_w(px(0.0))
        .overflow_hidden()
        .font_family(mono_font.clone())
        .text_size(px(preset.style.typography.mono_px))
        .text_color(rgba_hsla(colors.on_surface))
        .child(snippet);

    v_flex()
        .gap(px(8.0))
        .min_w(px(0.0))
        .child(
            h_flex()
                .w_full()
                .gap(px(6.0))
                .items_center()
                .child(div().flex_1().min_w(px(0.0)).child(render_segmented_row(
                    "inspector-export-tab",
                    &tabs,
                    on_action,
                )))
                .child(
                    NorelButton::new("inspector-copy-export")
                        .ghost()
                        .xsmall()
                        .icon(IconName::Copy)
                        .on_click(move |_, window, cx| {
                            copy_handler(InspectorAction::CopyExport, window, cx)
                        }),
                ),
        )
        .child(
            inspector_inset_box(preset, translucent)
                .p(px(10.0))
                .child(code_block),
        )
}
