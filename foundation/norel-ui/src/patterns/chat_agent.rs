//! Interactive AI Chat / Agent conversation pattern built on `norel-ui` primitives and
//! upstream `gpui-component` (`Input`, `Button`, `Scrollbar`, `Sheet`, `NotificationList`).

use std::rc::Rc;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::{
    App, AppContext as _, ClipboardItem, Context, Entity, FontWeight, IntoElement,
    ParentElement as _, Render, ScrollHandle, SharedString, Styled as _, Subscription, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::pane::ToastLevel;
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfaceLevel;

use super::chat_agent_composer::render_composer;
use super::chat_agent_data::ChatAgentModel;
use super::chat_agent_view::{open_threads_sheet, render_message_card, render_thread_sidebar};
use super::{StageTier, effective_stage_width, is_narrow_stage, stage_width_probe};
use crate::root::NorelRoot;
use crate::smooth_scroll::NorelSmoothScroll;
use crate::stable_slot::NorelStableSlot;
use crate::surface::NorelSurface;
use crate::theme_bridge::{
    active_design_preset, active_surface_bg, density_control_size, norel_mono_font, rgba_to_hsla,
};

pub use super::chat_agent_data::AgentMode;

type ChatSendHandler = Rc<dyn Fn(&str, AgentMode, &mut Window, &mut App) + 'static>;
type ThreadSelectHandler = Rc<dyn Fn(u64, &mut Window, &mut App) + 'static>;

/// Multi-thread AI Agent chat pattern with collapsible `NorelExpand` tool/reasoning traces,
/// clipboard code cards, mode selector (`NorelStableSlot`), and `< 680px` left sheet folding.
pub struct ChatAgentPattern {
    model: ChatAgentModel,
    assistant_name: SharedString,
    mode: AgentMode,
    sidebar_open: bool,
    copied_message_id: Option<u64>,
    stage_width: Option<f32>,
    composer_input: Entity<InputState>,
    messages_scroll: ScrollHandle,
    sidebar_scroll: ScrollHandle,
    on_send: Option<ChatSendHandler>,
    on_select_thread: Option<ThreadSelectHandler>,
    _subscriptions: Vec<Subscription>,
}

impl ChatAgentPattern {
    /// Creates a new [`ChatAgentPattern`] seeded with realistic bilingual sessions.
    #[must_use]
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::demo(window, cx)
    }

    /// Creates a demo [`ChatAgentPattern`] seeded with bilingual engineering sessions.
    #[must_use]
    pub fn demo(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_model(ChatAgentModel::new_seeded(), window, cx)
    }

    /// Creates a caller-driven [`ChatAgentPattern`] backed by a custom [`ChatAgentModel`].
    #[must_use]
    pub fn with_model(model: ChatAgentModel, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let composer_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Ask anything (Enter to send · 支持中文输入)...")
        });
        let sub = cx.subscribe_in(&composer_input, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { shift: false, .. }) {
                this.submit_composer(window, cx);
            }
        });

        Self {
            model,
            assistant_name: SharedString::from("Assistant"),
            mode: AgentMode::Balanced,
            sidebar_open: true,
            copied_message_id: None,
            stage_width: None,
            composer_input,
            messages_scroll: ScrollHandle::new(),
            sidebar_scroll: ScrollHandle::new(),
            on_send: None,
            on_select_thread: None,
            _subscriptions: vec![sub],
        }
    }

    /// Overrides the assistant display name shown on assistant message headers.
    #[must_use]
    pub fn assistant_name(mut self, name: impl Into<SharedString>) -> Self {
        self.assistant_name = name.into();
        self
    }

    /// Registers a callback invoked when the user submits a non-empty prompt.
    #[must_use]
    pub fn on_send(
        mut self,
        handler: impl Fn(&str, AgentMode, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_send = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked whenever the active conversation thread changes.
    #[must_use]
    pub fn on_select_thread(
        mut self,
        handler: impl Fn(u64, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select_thread = Some(Rc::new(handler));
        self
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

    /// Read-only access to the underlying [`ChatAgentModel`].
    #[must_use]
    pub const fn model(&self) -> &ChatAgentModel {
        &self.model
    }

    /// Mutable access to the underlying [`ChatAgentModel`] for host-driven streaming updates.
    pub fn model_mut(&mut self) -> &mut ChatAgentModel {
        &mut self.model
    }

    pub(super) const fn active_mode(&self) -> AgentMode {
        self.mode
    }

    pub(super) fn composer_input(&self) -> &Entity<InputState> {
        &self.composer_input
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

    pub(super) fn select_thread(
        &mut self,
        thread_id: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.model.select_thread(thread_id) {
            self.copied_message_id = None;
            if let Some(cb) = self.on_select_thread.clone() {
                cb(thread_id, window, cx);
            }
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

    pub(super) fn set_mode(&mut self, mode: AgentMode, cx: &mut Context<Self>) {
        if self.mode != mode {
            self.mode = mode;
            cx.notify();
        }
    }

    pub(super) fn cycle_mode(&mut self, cx: &mut Context<Self>) {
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

    pub(super) fn submit_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = self.composer_input.read(cx).value().trim().to_string();
        if prompt.is_empty() {
            return;
        }
        let mode = self.mode;
        if self.model.send_message(&prompt, mode).is_some() {
            self.composer_input
                .update(cx, |state, cx| state.set_value("", window, cx));
            self.copied_message_id = None;
            self.messages_scroll.scroll_to_bottom();
            if let Some(cb) = self.on_send.clone() {
                cb(&prompt, mode, window, cx);
            }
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
                    &self.assistant_name,
                    self.copied_message_id == Some(msg.id),
                    narrow,
                    preset,
                    cx,
                ));
            }
        }
        let pad_x = if narrow { px(10.0) } else { px(18.0) };

        NorelSmoothScroll::new("chat-message-stream")
            .track_scroll(&self.messages_scroll)
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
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
            )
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
        let composer = render_composer(self, &preset, narrow, cx);

        div()
            .relative()
            .size_full()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .flex()
            .overflow_hidden()
            .bg(rgba_to_hsla(active_surface_bg(SurfaceLevel::Canvas, cx)))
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
