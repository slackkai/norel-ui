//! Host-driven message submission and incremental replies.
use super::chat_agent_data::{AgentMode, ChatMessage, CodeSnippet, MessageRole, ToolTraceStep};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatSubmission {
    pub thread_id: u64,
    pub message_id: u64,
    pub prompt: String,
    pub mode: AgentMode,
}
/// A stream is bound to the originating thread even if the user switches tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChatStream {
    pub thread_id: u64,
    pub message_id: u64,
    // Hosts may replace the model and reuse the same persisted message IDs.
    nonce: u64,
}

impl ChatStream {
    pub(super) fn new(thread_id: u64, message_id: u64) -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            thread_id,
            message_id,
            nonce: NEXT.fetch_add(1, Ordering::Relaxed),
        }
    }
}

pub(super) fn user_msg(id: u64, ts: &str, content: &str) -> ChatMessage {
    ChatMessage {
        id,
        role: MessageRole::User,
        timestamp: ts.into(),
        mode: None,
        content: content.into(),
        tool_steps: Vec::new(),
        trace_expanded: false,
        snippet: None,
    }
}

pub(super) fn bot_msg(
    id: u64,
    ts: &str,
    mode: AgentMode,
    content: &str,
    tool_steps: Vec<ToolTraceStep>,
    trace_expanded: bool,
    snippet: Option<CodeSnippet>,
) -> ChatMessage {
    ChatMessage {
        id,
        role: MessageRole::Assistant,
        timestamp: ts.into(),
        mode: Some(mode),
        content: content.into(),
        tool_steps,
        trace_expanded,
        snippet,
    }
}

pub(super) fn summarize_title(prompt: &str) -> String {
    let mut out: String = prompt
        .chars()
        .take_while(|&c| c != '\n' && c != '\r')
        .take(28)
        .collect();
    if prompt.chars().count() > 28 {
        out.push('…');
    }
    out
}

pub(super) fn sync_markdown_state(
    cache: &mut std::collections::HashMap<
        (u64, u64),
        (String, gpui_kit::Entity<crate::markdown::MarkdownState>),
    >,
    thread_id: u64,
    msg_id: u64,
    content: &str,
    cx: &mut gpui_kit::App,
) -> gpui_kit::Entity<crate::markdown::MarkdownState> {
    use gpui_kit::AppContext as _;
    let key = (thread_id, msg_id);
    if let Some((cached, state)) = cache.get_mut(&key) {
        if cached.as_str() != content {
            if let Some(delta) = content.strip_prefix(cached.as_str()) {
                cached.push_str(delta);
                state.update(cx, |s, cx| s.push_str(delta, cx));
            } else {
                cached.clear();
                cached.push_str(content);
                state.update(cx, |s, cx| s.set_text(content, cx));
            }
        }
        return state.clone();
    }
    let state = cx.new(|cx| crate::markdown::MarkdownState::markdown(content, cx));
    cache.insert(key, (content.to_owned(), state.clone()));
    state
}
