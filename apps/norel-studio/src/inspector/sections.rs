//! Individual sections rendered inside the collapsible right-hand Inspector.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    Div, InteractiveElement as _, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use norel_design::{
    Density, DesignPreset, PresetId, ReduceMotionMode, RgbaColor, SeedColor, ThemeMode,
};
use norel_ui::NorelExpand;

use super::{
    CodeExportTab, InspectorAction, InspectorHandler, InspectorState, render_segmented_row,
    section_title,
};
use crate::theme_ext::{color_with_alpha, rgba_hsla};

pub(super) fn render_preset_section(
    state: &InspectorState,
    preset: &DesignPreset,
    on_action: InspectorHandler,
) -> Div {
    let colors = &preset.style.colors;
    let items = [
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

    v_flex()
        .gap(px(6.0))
        .min_w(px(0.0))
        .child(section_title("Preset", preset))
        .child(render_segmented_row(
            "inspector-preset",
            &items,
            preset,
            on_action,
        ))
        .child(
            div()
                .min_h(px(34.0))
                .text_size(px(preset.style.typography.caption_px))
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child(state.config.preset.description()),
        )
}

pub(super) fn render_seed_section(
    state: &InspectorState,
    preset: &DesignPreset,
    mono_font: &SharedString,
    on_action: InspectorHandler,
) -> Div {
    let colors = &preset.style.colors;
    let active_seed = state.config.seed;
    let outer_r = if matches!(preset.id, PresetId::Tonal) {
        15.0
    } else {
        6.0
    };
    let inner_r = if matches!(preset.id, PresetId::Tonal) {
        12.0
    } else {
        4.0
    };

    let mut swatches = h_flex()
        .w_full()
        .justify_between()
        .items_center()
        .gap(px(8.0));
    for (seed_ix, seed) in SeedColor::BUILTIN.into_iter().enumerate() {
        let selected = active_seed == seed;
        let handler = on_action.clone();
        let fill = rgba_hsla(seed.color());
        let ring = if selected {
            rgba_hsla(colors.on_surface)
        } else {
            rgba_hsla(colors.outline_variant)
        };
        let white = RgbaColor::from_hex(0xFF_FF_FF);
        let check_color = if seed.color().contrast_ratio(white) >= 4.5 {
            rgba_hsla(white)
        } else {
            rgba_hsla(RgbaColor::from_hex(0x11_13_18))
        };

        swatches = swatches.child(
            div()
                .id(("inspector-seed", seed_ix))
                .w(px(30.0))
                .h(px(30.0))
                .rounded(px(outer_r))
                .border_2()
                .border_color(ring)
                .p(px(2.0))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .on_click(move |_, window, cx| handler(InspectorAction::SetSeed(seed), window, cx))
                .child(
                    div()
                        .size_full()
                        .rounded(px(inner_r))
                        .bg(fill)
                        .flex()
                        .items_center()
                        .justify_center()
                        .children(
                            selected.then(|| {
                                Icon::new(IconName::Check).xsmall().text_color(check_color)
                            }),
                        ),
                ),
        );
    }

    v_flex()
        .gap(px(8.0))
        .min_w(px(0.0))
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .gap(px(8.0))
                .child(section_title("Seed Color", preset).flex_shrink_0())
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .text_right()
                        .whitespace_nowrap()
                        .child(state.cached_seed_label.clone()),
                ),
        )
        .child(swatches)
}

pub(super) fn render_mode_section(
    state: &InspectorState,
    preset: &DesignPreset,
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
        .child(section_title("Appearance", preset))
        .child(render_segmented_row(
            "inspector-mode",
            &items,
            preset,
            on_action,
        ))
}

pub(super) fn render_density_section(
    state: &InspectorState,
    preset: &DesignPreset,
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
        .child(section_title("Density", preset))
        .child(render_segmented_row(
            "inspector-density",
            &items,
            preset,
            on_action,
        ))
}

pub(super) fn render_motion_section(
    state: &InspectorState,
    preset: &DesignPreset,
    effective_reduced_motion: bool,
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
        .child(section_title("Motion", preset))
        .child(render_segmented_row(
            "inspector-motion",
            &items,
            preset,
            on_action,
        ))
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
    on_action: InspectorHandler,
) -> Div {
    let colors = &preset.style.colors;
    let toggle_handler = on_action.clone();
    let chevron = if state.show_export_drawer {
        IconName::ChevronDown
    } else {
        IconName::ChevronRight
    };

    // Defer building the export drawer subtree until first open so default/resize frames pay
    // zero serialization and zero closed-drawer element construction cost.
    let mut export_expand = NorelExpand::new("inspector-export-expand", state.show_export_drawer)
        .w_full()
        .min_w(px(0.0));
    if state.show_export_drawer || state.export_drawer_ever_opened {
        export_expand =
            export_expand.child(render_export_drawer(state, preset, mono_font, on_action));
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
                .child(section_title("Export Config", preset))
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
                    preset,
                    on_action,
                )))
                .child(
                    Button::new("inspector-copy-export")
                        .ghost()
                        .xsmall()
                        .icon(IconName::Copy)
                        .on_click(move |_, window, cx| {
                            copy_handler(InspectorAction::CopyExport, window, cx)
                        }),
                ),
        )
        .child(
            div()
                .w_full()
                .min_w(px(0.0))
                .p(px(10.0))
                .rounded(px(preset.style.radius.md))
                .bg(rgba_hsla(colors.surfaces.surface_container_lowest))
                .border_1()
                .border_color(color_with_alpha(colors.outline_variant, 0.65))
                .child(code_block),
        )
}
