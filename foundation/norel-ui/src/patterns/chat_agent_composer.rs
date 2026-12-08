//! Composer bar and reasoning-mode selector for [`super::ChatAgentPattern`].

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::{IconName, Sizable as _};
use gpui_kit::{
    Context, IntoElement, ParentElement as _, Styled as _, div, prelude::FluentBuilder as _, px,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfaceLevel;

use super::chat_agent::ChatAgentPattern;
use super::chat_agent_data::AgentMode;
use crate::stable_slot::NorelStableSlot;
use crate::surface::NorelSurface;
use crate::theme_bridge::{density_control_size, rgba_to_hsla};

/// Renders the bottom prompt composer, send button, and responsive mode switcher.
pub(super) fn render_composer(
    pattern: &ChatAgentPattern,
    preset: &DesignPreset,
    narrow: bool,
    cx: &mut Context<ChatAgentPattern>,
) -> impl IntoElement + use<> {
    let colors = &preset.style.colors;
    let ctrl_size = density_control_size(preset.style.density);
    let active_mode = pattern.active_mode();

    let mode_controls = if narrow {
        div().flex().items_center().child(
            Button::new("chat-mode-cycle")
                .with_size(ctrl_size)
                .outline()
                .icon(IconName::Cpu)
                .child(NorelStableSlot::label(
                    active_mode.label(),
                    AgentMode::ALL_LABELS,
                ))
                .on_click(cx.listener(|this, _, _, cx| this.cycle_mode(cx))),
        )
    } else {
        let mut row = div().flex().items_center().gap(px(4.0));
        for mode in AgentMode::ALL {
            let selected = mode == active_mode;
            row = row.child(
                Button::new(("chat-mode", mode as usize))
                    .with_size(ctrl_size)
                    .when(selected, |b| b.secondary())
                    .when(!selected, |b| b.ghost())
                    .child(NorelStableSlot::label(mode.label(), AgentMode::ALL_LABELS))
                    .on_click(cx.listener(move |this, _, _, cx| this.set_mode(mode, cx))),
            );
        }
        row
    };

    NorelSurface::new(SurfaceLevel::Low)
        .rounded_none()
        .w_full()
        .px(px(12.0))
        .py(px(10.0))
        .border_t_1()
        .border_color(rgba_to_hsla(colors.outline_variant))
        .child(
            div()
                .w_full()
                .max_w(px(760.0))
                .mx_auto()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(160.0))
                                .child(Input::new(pattern.composer_input()).with_size(ctrl_size)),
                        )
                        .child(
                            Button::new("chat-send-btn")
                                .with_size(ctrl_size)
                                .primary()
                                .icon(IconName::ArrowUp)
                                .label("Send")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.submit_composer(window, cx)
                                })),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(mode_controls)
                        .child(
                            NorelStableSlot::label(active_mode.summary(), AgentMode::ALL_SUMMARIES)
                                .end()
                                .text_size(px(preset.style.typography.caption_px))
                                .text_color(rgba_to_hsla(colors.on_surface_muted)),
                        ),
                ),
        )
}
