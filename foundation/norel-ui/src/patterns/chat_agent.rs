//! Interactive AI Chat / Agent conversation pattern built on `norel-ui` primitives and
//! upstream `gpui-component` (`Input`, `Button`, `Sheet`, `NotificationList`).

use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{
    App, AppContext as _, ClipboardItem, Context, Entity, IntoElement, ParentElement as _, Render,
    ScrollHandle, SharedString, Styled as _, Subscription, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::pane::ToastLevel;
use norel_design::preset::DesignPreset;

use super::chat_agent_composer::{render_chat_header, render_composer};
use super::chat_agent_data::ChatAgentModel;
use super::chat_stream::{ChatSubmission, sync_markdown_state};
type SubmissionHandler = Rc<dyn Fn(ChatSubmission, &mut Window, &mut App)>;
use super::chat_agent_view::{render_message_card, render_thread_sidebar};
use super::pattern_chrome::{pattern_root_style, resolve_pattern_chrome, wrap_content_fade};
use super::{StageTier, effective_stage_width, is_narrow_stage, stage_width_probe};
use crate::drawer_reveal::NorelDrawerReveal;
use crate::markdown::MarkdownState;
use crate::root::NorelRoot;
use crate::smooth_scroll::NorelSmoothScroll;
use crate::theme_bridge::active_design_preset;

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
    stream_fade_gen: u64,
    stage_width: Option<f32>,
    composer_input: Entity<InputState>,
    markdown_states: HashMap<(u64, u64), (String, Entity<MarkdownState>)>,
    messages_scroll: ScrollHandle,
    sidebar_scroll: ScrollHandle,
    on_submit: Option<SubmissionHandler>,
    on_send: Option<ChatSendHandler>,
    on_select_thread: Option<ThreadSelectHandler>,
    _subscriptions: Vec<Subscription>,
}

impl ChatAgentPattern {
    /// Legacy demo when demo-data is enabled, otherwise an empty host view.
    #[must_use]
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        #[cfg(any(feature = "demo-data", test))]
        {
            Self::demo(window, cx)
        }
        #[cfg(not(any(feature = "demo-data", test)))]
        {
            Self::with_model(ChatAgentModel::from_threads(Vec::new()), window, cx)
        }
    }

    /// Creates a demo [`ChatAgentPattern`] seeded with bilingual engineering sessions.
    #[must_use]
    #[cfg(any(feature = "demo-data", test))]
    pub fn demo(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::build(ChatAgentModel::new_seeded(), window, cx)
    }

    /// Creates a caller-driven [`ChatAgentPattern`] backed by a custom [`ChatAgentModel`].
    #[must_use]
    pub fn with_model(model: ChatAgentModel, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut model = model;
        model.demo = false;
        Self::build(model, window, cx)
    }
    fn build(model: ChatAgentModel, window: &mut Window, cx: &mut Context<Self>) -> Self {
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
            stream_fade_gen: 0,
            stage_width: None,
            composer_input,
            markdown_states: HashMap::new(),
            messages_scroll: ScrollHandle::new(),
            sidebar_scroll: ScrollHandle::new(),
            on_submit: None,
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
        self.model.demo = false;
        self.on_submit = None;
        self.on_send = Some(Rc::new(handler));
        self
    }

    /// Host-driven submission with stable IDs. Invoked via deferred window callback so hosts
    /// may safely update this entity (e.g. `begin_reply`) directly inside the handler.
    #[must_use]
    pub fn on_submit(
        mut self,
        handler: impl Fn(ChatSubmission, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.model.demo = false;
        self.on_send = None;
        self.on_submit = Some(Rc::new(handler));
        self
    }

    /// Replace a host snapshot without disturbing the composer or emitting a send event.
    pub fn set_model(&mut self, mut model: ChatAgentModel, cx: &mut Context<Self>) {
        model.demo = false;
        self.model = model;
        self.markdown_states.clear();
        self.copied_message_id = None;
        cx.notify();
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

    pub(super) fn create_thread(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.model.create_thread();
        if let Some(cb) = &self.on_select_thread {
            cb(id, window, cx);
        }
        self.copied_message_id = None;
        self.stream_fade_gen = self.stream_fade_gen.saturating_add(1);
        self.messages_scroll.scroll_to_bottom();
        cx.notify();
    }

    pub(super) fn select_thread(
        &mut self,
        thread_id: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let changed = self.model.active_thread_id() != thread_id;
        if self.model.select_thread(thread_id) {
            self.copied_message_id = None;
            if changed {
                self.stream_fade_gen = self.stream_fade_gen.saturating_add(1);
            }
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

    pub(super) const fn sidebar_open(&self) -> bool {
        self.sidebar_open
    }

    pub(super) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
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
        let was_empty = self.model.thread_count() == 0;
        let submitted = if let Some(cb) = self.on_submit.clone() {
            self.model
                .submit(&prompt, mode, "")
                .map(|event| (cb, event))
        } else {
            None
        };
        if submitted.is_some()
            || (self.on_submit.is_none() && self.model.send_message(&prompt, mode).is_some())
        {
            self.composer_input
                .update(cx, |state, cx| state.set_value("", window, cx));
            self.copied_message_id = None;
            self.messages_scroll.scroll_to_bottom();
            let thread_id = self.model.active_thread_id();
            let select_cb = was_empty.then(|| self.on_select_thread.clone()).flatten();
            let send_cb = self.on_send.clone();
            if select_cb.is_some() || submitted.is_some() || send_cb.is_some() {
                window.defer(cx, move |w, cx| {
                    if let Some(cb) = select_cb {
                        cb(thread_id, w, cx);
                    }
                    if let Some((cb, event)) = submitted {
                        cb(event, w, cx);
                    }
                    if let Some(cb) = send_cb {
                        cb(&prompt, mode, w, cx);
                    }
                });
            }
            cx.notify();
        }
    }

    fn render_stream(
        &mut self,
        preset: &DesignPreset,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let mut cards = Vec::new();
        let active = self.model.active_thread().map(|t| t.id);
        let assistant_name = self.assistant_name.clone();
        let copied_id = self.copied_message_id;
        if let Some(thread_id) = active {
            let entries: Vec<_> = self
                .model
                .active_thread()
                .map(|t| {
                    t.messages
                        .iter()
                        .map(|m| (m.id, m.role, m.content.clone()))
                        .collect()
                })
                .unwrap_or_default();
            let mut states = HashMap::with_capacity(entries.len());
            for (msg_id, role, content) in entries {
                if role == super::chat_agent_data::MessageRole::Assistant {
                    let st = sync_markdown_state(
                        &mut self.markdown_states,
                        thread_id,
                        msg_id,
                        &content,
                        cx,
                    );
                    states.insert(msg_id, st);
                }
            }
            if let Some(thread) = self.model.active_thread() {
                for msg in &thread.messages {
                    cards.push(render_message_card(
                        thread.id,
                        msg,
                        states.get(&msg.id),
                        &assistant_name,
                        copied_id == Some(msg.id),
                        narrow,
                        preset,
                        cx,
                    ));
                }
            }
        }
        let pad_x = if narrow { px(10.0) } else { px(18.0) };
        let stream_stack = div()
            .w_full()
            .max_w(px(760.0))
            .mx_auto()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .children(cards);
        let faded_stream = wrap_content_fade(
            "chat-stream",
            self.stream_fade_gen,
            cx.reduce_motion(),
            stream_stack,
        );

        NorelSmoothScroll::new("chat-message-stream")
            .track_scroll(&self.messages_scroll)
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .px(pad_x)
            .py(px(14.0))
            .child(faded_stream)
    }
}

impl Render for ChatAgentPattern {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let chrome = resolve_pattern_chrome(&preset.style);
        let stage_w = effective_stage_width(self.stage_width, window);
        let tier = StageTier::from_width(stage_w);
        let narrow = is_narrow_stage(stage_w);
        let show_sidebar = !narrow && self.sidebar_open;
        let probe = stage_width_probe(cx.entity(), tier, Self::set_stage_width);

        let sidebar_drawer = NorelDrawerReveal::new("chat-sidebar-drawer", show_sidebar, px(236.0))
            .trailing_gap(px(chrome.panel_gap))
            .child(render_thread_sidebar(self, &preset, &chrome, cx));
        let header = render_chat_header(self, &preset, &chrome, narrow, show_sidebar, cx);
        let stream = self.render_stream(&preset, narrow, cx);
        let composer = render_composer(self, &preset, &chrome, narrow, show_sidebar, cx);

        pattern_root_style(div(), &chrome, &preset.style, cx)
            .relative()
            .flex()
            .overflow_hidden()
            .child(probe)
            .child(sidebar_drawer)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .flex()
                    .flex_col()
                    .when(chrome.panel_gap > 0.0, |d| d.gap(px(chrome.panel_gap)))
                    .child(header)
                    .child(stream)
                    .child(composer),
            )
    }
}
