//! Collapsible `NorelExpand` tool/reasoning traces and clipboard code snippet cards for
//! [`super::ChatAgentPattern`].

use gpui_kit::component::button::Button;
use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _,
    div, px,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfaceLevel;

use super::chat_agent::ChatAgentPattern;
use super::chat_agent_data::{ChatMessage, CodeSnippet, ToolStepStatus, ToolTraceStep};
use crate::expand::NorelExpand;
use crate::feedback::NorelFeedbackLayer;
use crate::stable_slot::NorelStableSlot;
use crate::surface::NorelSurface;
use crate::theme_bridge::{color_with_alpha, norel_mono_font, rgba_to_hsla};

fn scoped_key(thread_id: u64, msg_id: u64) -> u64 {
    thread_id.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ msg_id
}

pub(super) fn render_trace_section(
    thread_id: u64,
    msg: &ChatMessage,
    preset: &DesignPreset,
    cx: &mut Context<ChatAgentPattern>,
) -> AnyElement {
    let colors = &preset.style.colors;
    let mono = norel_mono_font(cx);
    let (msg_id, expanded) = (msg.id, msg.trace_expanded);
    let key = scoped_key(thread_id, msg_id);
    let step_rows: Vec<AnyElement> = msg
        .tool_steps
        .iter()
        .map(|s| render_trace_step(s, preset, &mono))
        .collect();
    let chevron = if expanded {
        IconName::ChevronDown
    } else {
        IconName::ChevronRight
    };

    div()
        .w_full()
        .min_w(px(0.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            NorelFeedbackLayer::new(("chat-trace-toggle", key))
                .corner_radius(px(preset.style.radius.md))
                .w_full()
                .px(px(10.0))
                .py(px(6.0))
                .bg(rgba_to_hsla(colors.surfaces.surface_container_low))
                .border_1()
                .border_color(color_with_alpha(colors.outline_variant, 0.7))
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_trace(msg_id, cx)))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(px(6.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .min_w(px(0.0))
                                .child(
                                    Icon::new(chevron)
                                        .xsmall()
                                        .text_color(rgba_to_hsla(colors.on_surface_muted)),
                                )
                                .child(
                                    Icon::new(IconName::SquareTerminal)
                                        .xsmall()
                                        .text_color(rgba_to_hsla(colors.primary)),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgba_to_hsla(colors.on_surface))
                                        .child(format!(
                                            "Tool Trace · {} steps · {} ms",
                                            msg.tool_steps.len(),
                                            msg.total_trace_ms()
                                        )),
                                ),
                        )
                        .child(
                            NorelStableSlot::label(
                                if expanded { "Hide" } else { "Inspect" },
                                ["Inspect", "Hide"],
                            )
                            .end()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgba_to_hsla(colors.primary)),
                        ),
                ),
        )
        .child(
            NorelExpand::new(("chat-trace-expand", key), expanded).child(
                NorelSurface::new(SurfaceLevel::Low)
                    .w_full()
                    .p(px(10.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .children(step_rows),
            ),
        )
        .into_any_element()
}

fn render_trace_step(
    step: &ToolTraceStep,
    preset: &DesignPreset,
    mono: &SharedString,
) -> AnyElement {
    let colors = &preset.style.colors;
    let (status_bg, status_fg) = match step.status {
        ToolStepStatus::Done => (
            rgba_to_hsla(colors.success_container),
            rgba_to_hsla(colors.on_success_container),
        ),
        ToolStepStatus::Cached => (
            rgba_to_hsla(colors.tertiary_container),
            rgba_to_hsla(colors.on_tertiary_container),
        ),
    };

    div()
        .w_full()
        .min_w(px(0.0))
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .min_w(px(0.0))
                        .child(
                            Icon::new(IconName::CircleCheck)
                                .xsmall()
                                .text_color(rgba_to_hsla(colors.success)),
                        )
                        .child(
                            div()
                                .font_family(mono.clone())
                                .text_size(px(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba_to_hsla(colors.on_surface))
                                .child(step.tool_name.clone()),
                        )
                        .child(
                            div()
                                .px(px(5.0))
                                .py(px(1.0))
                                .rounded(px(preset.style.radius.sm))
                                .bg(status_bg)
                                .text_color(status_fg)
                                .text_size(px(10.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(step.status.label()),
                        ),
                )
                .child(
                    div()
                        .font_family(mono.clone())
                        .text_size(px(10.5))
                        .text_color(rgba_to_hsla(colors.on_surface_muted))
                        .child(format!("{} ms", step.latency_ms)),
                ),
        )
        .child(
            div()
                .pl(px(20.0))
                .text_size(px(11.5))
                .text_color(rgba_to_hsla(colors.on_surface))
                .child(step.summary.clone()),
        )
        .child(
            div()
                .pl(px(20.0))
                .text_size(px(11.0))
                .text_color(rgba_to_hsla(colors.on_surface_muted))
                .child(step.detail.clone()),
        )
        .into_any_element()
}

pub(super) fn render_code_snippet(
    thread_id: u64,
    msg_id: u64,
    snippet: &CodeSnippet,
    copied: bool,
    preset: &DesignPreset,
    cx: &mut Context<ChatAgentPattern>,
) -> AnyElement {
    let colors = &preset.style.colors;
    let mono = norel_mono_font(cx);
    let key = scoped_key(thread_id, msg_id);

    NorelSurface::new(SurfaceLevel::Lowest)
        .w_full()
        .min_w(px(0.0))
        .rounded(px(preset.style.radius.md))
        .border_1()
        .border_color(rgba_to_hsla(colors.outline_variant))
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .px(px(10.0))
                .py(px(6.0))
                .border_b_1()
                .border_color(color_with_alpha(colors.outline_variant, 0.7))
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            Icon::new(IconName::SquareTerminal)
                                .xsmall()
                                .text_color(rgba_to_hsla(colors.on_surface_muted)),
                        )
                        .child(
                            div()
                                .font_family(mono.clone())
                                .text_size(px(11.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgba_to_hsla(colors.on_surface))
                                .child(snippet.title.clone()),
                        )
                        .child(
                            div()
                                .font_family(mono.clone())
                                .text_size(px(10.0))
                                .text_color(rgba_to_hsla(colors.on_surface_muted))
                                .child(snippet.language.clone()),
                        ),
                )
                .child(
                    Button::new(("chat-copy-snippet", key))
                        .xsmall()
                        .outline()
                        .icon(if copied {
                            IconName::Check
                        } else {
                            IconName::Copy
                        })
                        .child(NorelStableSlot::label(
                            if copied { "Copied" } else { "Copy" },
                            ["Copied", "Copy"],
                        ))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.copy_snippet(msg_id, window, cx)
                        })),
                ),
        )
        .child(
            div()
                .w_full()
                .min_w(px(0.0))
                .p(px(10.0))
                .font_family(mono)
                .text_size(px(preset.style.typography.mono_px))
                .text_color(rgba_to_hsla(colors.on_surface))
                .child(snippet.code.clone()),
        )
        .into_any_element()
}
