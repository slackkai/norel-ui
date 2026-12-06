//! User and Assistant message card views for [`super::ChatAgentPattern`].

use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::{
    AnyElement, App, Context, FontWeight, IntoElement, ParentElement as _, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::preset::{DesignPreset, PresetId};
use norel_design::spec::SurfaceLevel;

use super::chat_agent::ChatAgentPattern;
use super::chat_agent_data::{ChatMessage, MessageRole};
use super::chat_agent_trace::{render_code_snippet, render_trace_section};
use crate::surface::NorelSurface;
use crate::theme_bridge::{color_with_alpha, norel_mono_font, rgba_to_hsla};

pub(super) use super::chat_agent_sidebar::{open_threads_sheet, render_thread_sidebar};

/// Renders a single User or Assistant message with distinct `Precision` vs `Tonal` surfaces.
pub(super) fn render_message_card(
    msg: &ChatMessage,
    copied: bool,
    narrow: bool,
    preset: &DesignPreset,
    cx: &mut Context<ChatAgentPattern>,
) -> AnyElement {
    match msg.role {
        MessageRole::User => render_user_message(msg, narrow, preset, cx),
        MessageRole::Assistant => render_assistant_message(msg, copied, preset, cx),
    }
}

fn render_user_message(
    msg: &ChatMessage,
    narrow: bool,
    preset: &DesignPreset,
    cx: &App,
) -> AnyElement {
    let colors = &preset.style.colors;
    let is_tonal = preset.id == PresetId::Tonal;
    let mono = norel_mono_font(cx);
    let (bg, fg, meta_fg) = if is_tonal {
        (
            rgba_to_hsla(colors.primary_container),
            rgba_to_hsla(colors.on_primary_container),
            color_with_alpha(colors.on_primary_container, 0.72),
        )
    } else {
        (
            rgba_to_hsla(colors.surfaces.surface_container_high),
            rgba_to_hsla(colors.on_surface),
            rgba_to_hsla(colors.on_surface_muted),
        )
    };

    div()
        .w_full()
        .pl(if narrow { px(14.0) } else { px(56.0) })
        .flex()
        .justify_end()
        .child(
            div()
                .w_full()
                .max_w(px(580.0))
                .min_w(px(0.0))
                .p(px(12.0))
                .rounded(px(preset.style.radius.card))
                .bg(bg)
                .when(!is_tonal, |this| {
                    this.border_1()
                        .border_color(color_with_alpha(colors.primary, 0.45))
                })
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(Icon::new(IconName::User).xsmall().text_color(meta_fg))
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(meta_fg)
                                        .child("You"),
                                ),
                        )
                        .child(
                            div()
                                .font_family(mono)
                                .text_size(px(10.5))
                                .text_color(meta_fg)
                                .child(msg.timestamp.clone()),
                        ),
                )
                .child(
                    div()
                        .min_w(px(0.0))
                        .text_size(px(preset.style.typography.body_px))
                        .text_color(fg)
                        .child(msg.content.clone()),
                ),
        )
        .into_any_element()
}

fn render_assistant_message(
    msg: &ChatMessage,
    copied: bool,
    preset: &DesignPreset,
    cx: &mut Context<ChatAgentPattern>,
) -> AnyElement {
    let colors = &preset.style.colors;
    let mono = norel_mono_font(cx);
    let trace_block = (!msg.tool_steps.is_empty()).then(|| render_trace_section(msg, preset, cx));
    let snippet_block = msg
        .snippet
        .as_ref()
        .map(|s| render_code_snippet(msg.id, s, copied, preset, cx));

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .w_full()
        .min_w(px(0.0))
        .p(px(14.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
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
                        .child(
                            Icon::new(IconName::Bot)
                                .small()
                                .text_color(rgba_to_hsla(colors.primary)),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba_to_hsla(colors.on_surface))
                                .child("Norel Agent"),
                        )
                        .when_some(msg.mode, |this, mode| {
                            this.child(
                                div()
                                    .px(px(6.0))
                                    .py(px(1.0))
                                    .rounded(px(preset.style.radius.sm))
                                    .bg(rgba_to_hsla(colors.secondary_container))
                                    .text_color(rgba_to_hsla(colors.on_secondary_container))
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(mode.label()),
                            )
                        }),
                )
                .child(
                    div()
                        .font_family(mono)
                        .text_size(px(10.5))
                        .text_color(rgba_to_hsla(colors.on_surface_muted))
                        .child(msg.timestamp.clone()),
                ),
        )
        .when_some(trace_block, |this, el| this.child(el))
        .child(
            div()
                .min_w(px(0.0))
                .text_size(px(preset.style.typography.body_px))
                .text_color(rgba_to_hsla(colors.on_surface))
                .child(msg.content.clone()),
        )
        .when_some(snippet_block, |this, el| this.child(el))
        .into_any_element()
}
