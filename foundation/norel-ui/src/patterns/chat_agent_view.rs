//! User and Assistant message card views for [`super::ChatAgentPattern`].
//!
//! All 6 Norel card paradigms (`HairlineBox`, `BorderlessTonal`, `EditorialRule`,
//! `SpecularGlass`, `BeveledChassis`, `HardOffsetCard`) are driven strictly from
//! `preset.style.card_style` with zero `PresetId` branches.

use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::{
    AnyElement, App, BoxShadow, Context, Entity, FontWeight, Hsla, IntoElement, ParentElement as _,
    SharedString, Styled as _, div, prelude::FluentBuilder as _, px,
};
use norel_design::color::RgbaColor;
use norel_design::preset::DesignPreset;
use norel_design::spec::{CardStyle, ShadowElevation, SurfaceLevel};

use super::chat_agent::ChatAgentPattern;
use super::chat_agent_data::{ChatMessage, MessageRole};
use super::chat_agent_trace::{render_code_snippet, render_trace_section};
use crate::surface::NorelSurface;
use crate::theme_bridge::{
    active_backdrop_status, active_surface_bg, color_with_alpha, hard_offset_box_shadow,
    norel_mono_font, rgba_to_hsla, shadow_box_shadows,
};

pub(super) use super::chat_agent_sidebar::{open_threads_sheet, render_thread_sidebar};

/// Renders a single User or Assistant message adapted across all 6 Norel card styles.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_message_card(
    thread_id: u64,
    msg: &ChatMessage,
    markdown: Option<&Entity<crate::markdown::MarkdownState>>,
    assistant_name: &SharedString,
    copied: bool,
    narrow: bool,
    preset: &DesignPreset,
    cx: &mut Context<ChatAgentPattern>,
) -> AnyElement {
    match msg.role {
        MessageRole::User => render_user_message(msg, narrow, preset, cx),
        MessageRole::Assistant => {
            render_assistant_message(thread_id, msg, markdown, assistant_name, copied, preset, cx)
        }
    }
}

struct UserBubbleVisual {
    bg: Hsla,
    fg: Hsla,
    meta_fg: Hsla,
    radius: f32,
    border: Option<(bool, Hsla)>,
    specular_rim: Option<Hsla>,
    bottom_bevel: Option<Hsla>,
    shadows: Vec<BoxShadow>,
}

fn resolve_user_bubble_visual(preset: &DesignPreset, cx: &App) -> UserBubbleVisual {
    let colors = &preset.style.colors;
    let is_dark = preset.style.mode.is_dark();
    let (effective_backdrop, _) = active_backdrop_status(cx);
    let border_alpha = if effective_backdrop.is_translucent() {
        preset.style.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let high_bg = rgba_to_hsla(active_surface_bg(SurfaceLevel::High, cx));
    let on_surf = rgba_to_hsla(colors.on_surface);
    let muted = rgba_to_hsla(colors.on_surface_muted);
    let card_r = preset.style.radius.card;

    match preset.style.card_style {
        CardStyle::BorderlessTonal => UserBubbleVisual {
            bg: rgba_to_hsla(colors.primary_container),
            fg: rgba_to_hsla(colors.on_primary_container),
            meta_fg: color_with_alpha(colors.on_primary_container, 0.72),
            radius: card_r,
            border: None,
            specular_rim: None,
            bottom_bevel: None,
            shadows: Vec::new(),
        },
        CardStyle::HairlineBox => UserBubbleVisual {
            bg: high_bg,
            fg: on_surf,
            meta_fg: muted,
            radius: card_r,
            border: Some((false, color_with_alpha(colors.primary, 0.45 * border_alpha))),
            specular_rim: None,
            bottom_bevel: None,
            shadows: Vec::new(),
        },
        CardStyle::EditorialRule => UserBubbleVisual {
            bg: high_bg,
            fg: on_surf,
            meta_fg: muted,
            radius: card_r,
            border: Some((
                false,
                color_with_alpha(colors.outline_variant, border_alpha),
            )),
            specular_rim: None,
            bottom_bevel: None,
            shadows: Vec::new(),
        },
        CardStyle::SpecularGlass => {
            let rim_alpha = if preset.style.specular_rim_alpha > 0.0 {
                preset.style.specular_rim_alpha
            } else if is_dark {
                0.18
            } else {
                0.78
            };
            UserBubbleVisual {
                bg: high_bg,
                fg: on_surf,
                meta_fg: muted,
                radius: card_r,
                border: Some((false, color_with_alpha(colors.primary, 0.38 * border_alpha))),
                specular_rim: Some(color_with_alpha(preset.style.specular_rim_color, rim_alpha)),
                bottom_bevel: None,
                shadows: shadow_box_shadows(ShadowElevation::Subtle, is_dark),
            }
        }
        CardStyle::BeveledChassis => {
            let rim_alpha = if is_dark { 0.14 } else { 0.72 };
            let bevel_alpha = if is_dark { 0.65 } else { 0.50 };
            UserBubbleVisual {
                bg: high_bg,
                fg: on_surf,
                meta_fg: muted,
                radius: card_r,
                border: Some((false, rgba_to_hsla(colors.outline))),
                specular_rim: Some(color_with_alpha(RgbaColor::from_hex(0xFF_FF_FF), rim_alpha)),
                bottom_bevel: Some(color_with_alpha(colors.outline, bevel_alpha)),
                shadows: shadow_box_shadows(ShadowElevation::Subtle, is_dark),
            }
        }
        CardStyle::HardOffsetCard => {
            let ink = rgba_to_hsla(colors.outline);
            UserBubbleVisual {
                bg: rgba_to_hsla(colors.primary_container),
                fg: rgba_to_hsla(colors.on_primary_container),
                meta_fg: color_with_alpha(colors.on_primary_container, 0.78),
                radius: 0.0,
                border: Some((true, ink)),
                specular_rim: None,
                bottom_bevel: None,
                shadows: vec![hard_offset_box_shadow(3.0, ink)],
            }
        }
    }
}

fn render_user_message(
    msg: &ChatMessage,
    narrow: bool,
    preset: &DesignPreset,
    cx: &App,
) -> AnyElement {
    let mono = norel_mono_font(cx);
    let vis = resolve_user_bubble_visual(preset, cx);
    let inset_x = (vis.radius * 0.45).clamp(2.0, 10.0);

    div()
        .w_full()
        .pl(if narrow { px(14.0) } else { px(56.0) })
        .flex()
        .justify_end()
        .child(
            div()
                .relative()
                .w_full()
                .max_w(px(580.0))
                .min_w(px(0.0))
                .p(px(12.0))
                .rounded(px(vis.radius))
                .bg(vis.bg)
                .when_some(vis.border, |this, (thick, color)| {
                    if thick {
                        this.border_2().border_color(color)
                    } else {
                        this.border_1().border_color(color)
                    }
                })
                .when(!vis.shadows.is_empty(), |this| this.shadow(vis.shadows))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .when_some(vis.specular_rim, |this, rim| {
                    this.child(
                        div()
                            .absolute()
                            .top_0()
                            .left(px(inset_x))
                            .right(px(inset_x))
                            .h(px(1.0))
                            .bg(rim),
                    )
                })
                .when_some(vis.bottom_bevel, |this, bevel| {
                    this.child(
                        div()
                            .absolute()
                            .bottom_0()
                            .left(px(inset_x))
                            .right(px(inset_x))
                            .h(px(2.0))
                            .bg(bevel),
                    )
                })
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
                                .child(Icon::new(IconName::User).xsmall().text_color(vis.meta_fg))
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(vis.meta_fg)
                                        .child("You"),
                                ),
                        )
                        .child(
                            div()
                                .font_family(mono)
                                .text_size(px(10.5))
                                .text_color(vis.meta_fg)
                                .child(msg.timestamp.clone()),
                        ),
                )
                .child(
                    div()
                        .min_w(px(0.0))
                        .text_size(px(preset.style.typography.body_px))
                        .text_color(vis.fg)
                        .child(msg.content.clone()),
                ),
        )
        .into_any_element()
}

fn render_assistant_message(
    thread_id: u64,
    msg: &ChatMessage,
    markdown: Option<&Entity<crate::markdown::MarkdownState>>,
    assistant_name: &SharedString,
    copied: bool,
    preset: &DesignPreset,
    cx: &mut Context<ChatAgentPattern>,
) -> AnyElement {
    let colors = &preset.style.colors;
    let mono = norel_mono_font(cx);
    let trace_block =
        (!msg.tool_steps.is_empty()).then(|| render_trace_section(thread_id, msg, preset, cx));
    let snippet_block = msg
        .snippet
        .as_ref()
        .map(|s| render_code_snippet(thread_id, msg.id, s, copied, preset, cx));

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
                                .child(assistant_name.clone()),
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
                .child(if let Some(state) = markdown {
                    crate::NorelMarkdown::from_state(state)
                } else {
                    let elem_key = thread_id.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ msg.id;
                    crate::NorelMarkdown::new(("chat-reply", elem_key), msg.content.clone())
                }),
        )
        .when_some(snippet_block, |this, el| this.child(el))
        .into_any_element()
}
