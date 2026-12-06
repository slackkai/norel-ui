//! Interactive AI Chat / Agent conversation pattern built on `norel-ui` primitives and
//! upstream `gpui-component` (`Input`, `Button`, `Scrollbar`, `Sheet`, `NotificationList`).

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::{
    AppContext as _, ClipboardItem, Context, Entity, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, ScrollHandle, StatefulInteractiveElement as _,
    Styled as _, Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::pane::ToastLevel;
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfaceLevel;

use super::chat_agent_data::ChatAgentModel;
use super::chat_agent_view::{open_threads_sheet, render_message_card, render_thread_sidebar};
use super::{StageTier, effective_stage_width, is_narrow_stage, stage_width_probe};
use crate::root::NorelRoot;
use crate::stable_slot::NorelStableSlot;
use crate::surface::NorelSurface;
use crate::theme_bridge::{
    active_design_preset, density_control_size, norel_mono_font, rgba_to_hsla,
};

pub use super::chat_agent_data::AgentMode;

/// Multi-thread AI Agent chat pattern with collapsible `NorelExpand` tool/reasoning traces,
/// clipboard code cards, mode selector (`NorelStableSlot`), and `< 680px` left sheet folding.
pub struct ChatAgentPattern {
    model: ChatAgentModel,
    mode: AgentMode,
    sidebar_open: bool,
    copied_message_id: Option<u64>,
    stage_width: Option<f32>,
    composer_input: Entity<InputState>,
    messages_scroll: ScrollHandle,
    sidebar_scroll: ScrollHandle,
    _subscriptions: Vec<Subscription>,
}

impl ChatAgentPattern {
    /// Creates a new [`ChatAgentPattern`] seeded with realistic bilingual sessions.
    #[must_use]
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let composer_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Ask Norel Agent anything (Enter to send · 支持中文输入)...")
        });
        let sub = cx.subscribe_in(&composer_input, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { shift: false, .. }) {
                this.submit_composer(window, cx);
            }
        });

        Self {
            model: ChatAgentModel::new_seeded(),
            mode: AgentMode::Balanced,
            sidebar_open: true,
            copied_message_id: None,
            stage_width: None,
            composer_input,
            messages_scroll: ScrollHandle::new(),
            sidebar_scroll: ScrollHandle::new(),
            _subscriptions: vec![sub],
        }
    }

    /// Total number of conversation threads managed by this pattern.
    #[must_use]
    pub fn thread_count(&self) -> usize {
        self.model.thread_count()
    }

    /// Number of messages in the currently active thread.
    #[must_use]
    pub fn active_message_count(&self) -> usize {
        self.model.active_message_count()
    }

    pub(super) fn model(&self) -> &ChatAgentModel {
        &self.model
    }

    pub(super) fn sidebar_scroll(&self) -> &ScrollHandle {
        &self.sidebar_scroll
    }

    pub(super) fn create_thread(&mut self, cx: &mut Context<Self>) {
        self.model.create_thread();
        self.copied_message_id = None;
        self.messages_scroll.scroll_to_bottom();
        cx.notify();
    }

    pub(super) fn select_thread(&mut self, thread_id: u64, cx: &mut Context<Self>) {
        if self.model.select_thread(thread_id) {
            self.copied_message_id = None;
            cx.notify();
        }
    }

    pub(super) fn toggle_trace(&mut self, message_id: u64, cx: &mut Context<Self>) {
        if self.model.toggle_trace(message_id).is_some() {
            cx.notify();
        }
    }

    pub(super) fn copy_snippet(
        &mut self,
        message_id: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(snippet) = self.model.message_snippet(message_id) else {
            return;
        };
        let (title, code) = (snippet.title.clone(), snippet.code.clone());
        cx.write_to_clipboard(ClipboardItem::new_string(code));
        self.copied_message_id = Some(message_id);
        NorelRoot::push_toast(
            ToastLevel::Success,
            "Code Copied",
            format!("Copied {title} to system clipboard."),
            window,
            cx,
        );
        cx.notify();
    }

    fn set_mode(&mut self, mode: AgentMode, cx: &mut Context<Self>) {
        if self.mode != mode {
            self.mode = mode;
            cx.notify();
        }
    }

    fn cycle_mode(&mut self, cx: &mut Context<Self>) {
        self.mode = self.mode.next();
        cx.notify();
    }

    fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_open = !self.sidebar_open;
        cx.notify();
    }

    fn set_stage_width(&mut self, width: f32, cx: &mut Context<Self>) {
        self.stage_width = Some(width);
        cx.notify();
    }

    fn submit_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = self.composer_input.read(cx).value();
        if self
            .model
            .send_message(prompt.as_ref(), self.mode)
            .is_some()
        {
            self.composer_input
                .update(cx, |state, cx| state.set_value("", window, cx));
            self.copied_message_id = None;
            self.messages_scroll.scroll_to_bottom();
            cx.notify();
        }
    }

    fn render_header(
        &self,
        preset: &DesignPreset,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let colors = &preset.style.colors;
        let ctrl_size = density_control_size(preset.style.density);
        let mono_font = norel_mono_font(cx);
        let title = self
            .model
            .active_thread()
            .map_or("Conversation", |t| t.title.as_str())
            .to_string();
        let count_label = format!("{} msgs", self.model.active_message_count());
        let left_btn = if narrow {
            Button::new("chat-open-threads-sheet")
                .with_size(ctrl_size)
                .outline()
                .icon(IconName::PanelLeftOpen)
                .label("Threads")
                .on_click(cx.listener(|_, _, window, cx| {
                    let entity = cx.entity();
                    open_threads_sheet(entity, window, cx);
                }))
        } else {
            let icon = if self.sidebar_open {
                IconName::PanelLeftClose
            } else {
                IconName::PanelLeftOpen
            };
            Button::new("chat-toggle-sidebar")
                .with_size(ctrl_size)
                .ghost()
                .icon(icon)
                .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)))
        };

        NorelSurface::new(SurfaceLevel::Low)
            .rounded_none()
            .w_full()
            .px(px(12.0))
            .py(px(8.0))
            .border_b_1()
            .border_color(rgba_to_hsla(colors.outline_variant))
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .min_w(px(0.0))
                    .child(left_btn)
                    .child(
                        Icon::new(IconName::Bot)
                            .small()
                            .text_color(rgba_to_hsla(colors.primary)),
                    )
                    .child(
                        div()
                            .min_w(px(0.0))
                            .text_size(px(preset.style.typography.body_px))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba_to_hsla(colors.on_surface))
                            .child(title),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        NorelStableSlot::label(count_label, ["999 msgs"])
                            .end()
                            .font_family(mono_font)
                            .text_size(px(preset.style.typography.caption_px))
                            .text_color(rgba_to_hsla(colors.on_surface_muted)),
                    )
                    .when(narrow, |this| {
                        this.child(
                            Button::new("chat-header-new")
                                .with_size(ctrl_size)
                                .outline()
                                .icon(IconName::Plus)
                                .label("New")
                                .on_click(cx.listener(|this, _, _, cx| this.create_thread(cx))),
                        )
                    }),
            )
    }

    fn render_composer(
        &self,
        preset: &DesignPreset,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let colors = &preset.style.colors;
        let ctrl_size = density_control_size(preset.style.density);
        let active_mode = self.mode;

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
                                    .child(Input::new(&self.composer_input).with_size(ctrl_size)),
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
                                NorelStableSlot::label(
                                    active_mode.summary(),
                                    AgentMode::ALL_SUMMARIES,
                                )
                                .end()
                                .text_size(px(preset.style.typography.caption_px))
                                .text_color(rgba_to_hsla(colors.on_surface_muted)),
                            ),
                    ),
            )
    }

    fn render_stream(
        &self,
        preset: &DesignPreset,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let mut cards = Vec::new();
        if let Some(thread) = self.model.active_thread() {
            for msg in &thread.messages {
                cards.push(render_message_card(
                    msg,
                    self.copied_message_id == Some(msg.id),
                    narrow,
                    preset,
                    cx,
                ));
            }
        }
        let pad_x = if narrow { px(10.0) } else { px(18.0) };

        div()
            .relative()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .overflow_hidden()
            .child(
                div()
                    .id("chat-message-stream")
                    .size_full()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .overflow_y_scroll()
                    .track_scroll(&self.messages_scroll)
                    .px(pad_x)
                    .py(px(14.0))
                    .child(
                        div()
                            .w_full()
                            .max_w(px(760.0))
                            .mx_auto()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .children(cards),
                    ),
            )
            .child(Scrollbar::vertical(&self.messages_scroll))
    }
}

impl Render for ChatAgentPattern {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let stage_w = effective_stage_width(self.stage_width, window);
        let tier = StageTier::from_width(stage_w);
        let narrow = is_narrow_stage(stage_w);
        let probe = stage_width_probe(cx.entity(), tier, Self::set_stage_width);

        let sidebar =
            (!narrow && self.sidebar_open).then(|| render_thread_sidebar(self, &preset, cx));
        let header = self.render_header(&preset, narrow, cx);
        let stream = self.render_stream(&preset, narrow, cx);
        let composer = self.render_composer(&preset, narrow, cx);

        div()
            .relative()
            .size_full()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .flex()
            .overflow_hidden()
            .bg(rgba_to_hsla(preset.style.colors.surfaces.surface))
            .child(probe)
            .when_some(sidebar, |this, pane| this.child(pane))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .flex()
                    .flex_col()
                    .child(header)
                    .child(stream)
                    .child(composer),
            )
    }
}
