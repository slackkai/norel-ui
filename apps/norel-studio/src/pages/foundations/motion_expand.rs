//! Interruptible `NorelExpand` accordion and rapid-retarget `TabBar` / Reduced Motion strip
//! for the `Foundations / Motion & Feedback` lab.

use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    Div, FontWeight, InteractiveElement as _, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use norel_design::{DesignPreset, PresetId, ReduceMotionMode, SurfaceLevel};
use norel_ui::{NorelExpand, NorelFeedbackLayer, NorelStableSlot, NorelSurface};

use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{color_with_alpha, control_size, render_section_label, rgba_hsla};

/// Renders the interruptible `NorelExpand` spring accordion card.
pub(super) fn render_expand_accordion_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let open = state.expand_lab_open;
    let radius = px(preset.style.radius.md);

    let expanded_body = NorelSurface::new(SurfaceLevel::Low)
        .w_full()
        .mt(px(8.0))
        .p(px(12.0))
        .rounded(radius)
        .border_1()
        .border_color(color_with_alpha(colors.outline_variant, 0.5))
        .child(
            v_flex()
                .gap(px(6.0))
                .min_w(px(0.0))
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.primary))
                        .child(format!(
                            "NorelExpand · {}ms · ζ >= 1.0 · ε = 0.5px",
                            preset.motion.spring_control.response_ms
                        )),
                )
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child("Click rapidly mid-flight to reverse height & opacity with zero overshoot."),
                ),
        );

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(300.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .gap(px(6.0))
                .min_w(px(0.0))
                .child(render_section_label("NorelExpand Container", preset))
                .child(render_expand_header(preset, open, mono_font, on_action))
                .child(
                    NorelExpand::new("motion-lab-expand", open)
                        .w_full()
                        .min_w(px(0.0))
                        .child(expanded_body),
                ),
        )
}

fn render_expand_header(
    preset: &DesignPreset,
    open: bool,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelFeedbackLayer {
    let colors = &preset.style.colors;
    let radius = px(preset.style.radius.md);
    let chevron = if open {
        IconName::ChevronDown
    } else {
        IconName::ChevronRight
    };

    NorelFeedbackLayer::new("motion-expand-toggle")
        .w_full()
        .corner_radius(radius)
        .on_click(move |_, window, cx| on_action(DemoAction::ToggleExpandLab, window, cx))
        .child(
            h_flex()
                .w_full()
                .px(px(10.0))
                .py(px(8.0))
                .rounded(radius)
                .bg(rgba_hsla(colors.surfaces.surface_container_low))
                .border_1()
                .border_color(color_with_alpha(colors.outline_variant, 0.65))
                .justify_between()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .min_w(px(0.0))
                        .text_size(px(preset.style.typography.body_px))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba_hsla(colors.on_surface))
                        .truncate()
                        .child("Interruptible Spring Accordion"),
                )
                .child(
                    h_flex()
                        .gap(px(6.0))
                        .items_center()
                        .child(
                            NorelStableSlot::label(
                                if open { "Expanded" } else { "Collapsed" },
                                ["Expanded", "Collapsed"],
                            )
                            .end()
                            .text_size(px(preset.style.typography.caption_px))
                            .font_family(mono_font.clone())
                            .text_color(rgba_hsla(colors.on_surface_muted)),
                        )
                        .child(
                            Icon::new(chevron)
                                .small()
                                .text_color(rgba_hsla(colors.on_surface_muted)),
                        ),
                ),
        )
}

/// Renders the rapid-retarget `TabBar` and live `ReduceMotionMode` control strip.
pub(super) fn render_retarget_and_motion_strip(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    effective_reduced: bool,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let size = control_size(preset.style.density);
    let tab_handler = on_action.clone();

    v_flex()
        .gap(px(8.0))
        .min_w(px(0.0))
        .child(render_section_label(
            "Rapid-Retarget Tabs & Reduced Motion Strip",
            preset,
        ))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    h_flex()
                        .w_full()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            TabBar::new("motion-lab-tabs")
                                .segmented()
                                .with_size(size)
                                .selected_index(state.motion_tab)
                                .child(Tab::new().label("Fast"))
                                .child(Tab::new().label("Normal"))
                                .child(Tab::new().label("Slow"))
                                .on_click(move |idx, window, cx| {
                                    tab_handler(DemoAction::SetMotionTab(*idx), window, cx)
                                }),
                        )
                        .child(
                            h_flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(10.0))
                                .child(render_reduce_mode_selector(preset, on_action))
                                .child(
                                    NorelStableSlot::label(
                                        if effective_reduced {
                                            "effective: instant snap"
                                        } else {
                                            "effective: springs live"
                                        },
                                        ["effective: instant snap", "effective: springs live"],
                                    )
                                    .end()
                                    .text_size(px(preset.style.typography.caption_px))
                                    .font_family(mono_font.clone())
                                    .text_color(rgba_hsla(colors.on_surface_muted)),
                                ),
                        ),
                ),
        )
}

fn render_reduce_mode_selector(preset: &DesignPreset, on_action: DemoActionHandler) -> Div {
    let colors = &preset.style.colors;
    let active_mode = preset.interaction.reduce_motion;
    let outer_r = px(preset.style.radius.md.min(12.0));
    let inner_r = px((preset.style.radius.md - 2.0).clamp(3.0, 10.0));

    let mut mode_row = h_flex()
        .p(px(3.0))
        .gap(px(2.0))
        .rounded(outer_r)
        .bg(rgba_hsla(colors.surfaces.surface_container_high));

    for (idx, mode) in [
        ReduceMotionMode::System,
        ReduceMotionMode::Reduce,
        ReduceMotionMode::Allow,
    ]
    .into_iter()
    .enumerate()
    {
        let selected = active_mode == mode;
        let handler = on_action.clone();
        let (bg, fg) = if selected {
            if matches!(preset.id, PresetId::Tonal) {
                (
                    rgba_hsla(colors.secondary_container),
                    rgba_hsla(colors.on_secondary_container),
                )
            } else {
                (
                    rgba_hsla(colors.surfaces.surface),
                    rgba_hsla(colors.on_surface),
                )
            }
        } else {
            (
                color_with_alpha(colors.surfaces.surface_container_high, 0.0),
                rgba_hsla(colors.on_surface_muted),
            )
        };
        let mode_label = div()
            .font_weight(if selected {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            })
            .whitespace_nowrap()
            .child(mode.label());
        mode_row = mode_row.child(
            div()
                .id(("motion-reduce-mode", idx))
                .h(px(24.0))
                .px(px(10.0))
                .rounded(inner_r)
                .bg(bg)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(move |_, window, cx| {
                    handler(DemoAction::SetReduceMotionMode(mode), window, cx)
                })
                .child(
                    NorelStableSlot::new(
                        mode_label,
                        [
                            ReduceMotionMode::System.label(),
                            ReduceMotionMode::Reduce.label(),
                            ReduceMotionMode::Allow.label(),
                        ],
                    )
                    .center()
                    .text_size(px(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg),
                ),
        );
    }

    mode_row
}
