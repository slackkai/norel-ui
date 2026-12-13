//! Pure-Rust conversation state, multi-thread management, and reasoning traces for
//! [`super::ChatAgentPattern`].

#[cfg(any(feature = "demo-data", test))]
use super::chat_agent_seed as demo;
use super::chat_stream::{ChatStream, ChatSubmission, bot_msg, summarize_title, user_msg};

/// Reasoning depth and latency profile selected in the agent composer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AgentMode {
    Fast,
    #[default]
    Balanced,
    Deep,
}

impl AgentMode {
    pub const ALL: [Self; 3] = [Self::Fast, Self::Balanced, Self::Deep];
    pub const ALL_LABELS: [&'static str; 3] = ["Fast", "Balanced", "Deep"];
    pub const ALL_SUMMARIES: [&'static str; 3] =
        ["1-pass · low latency", "Tool-verified", "Multi-step audit"];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Fast => "Fast",
            Self::Balanced => "Balanced",
            Self::Deep => "Deep",
        }
    }

    #[must_use]
    pub const fn summary(self) -> &'static str {
        match self {
            Self::Fast => "1-pass · low latency",
            Self::Balanced => "Tool-verified",
            Self::Deep => "Multi-step audit",
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Fast => Self::Balanced,
            Self::Balanced => Self::Deep,
            Self::Deep => Self::Fast,
        }
    }
}

/// Author role for a message in a conversation stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageRole {
    User,
    Assistant,
}

/// Execution outcome of an individual tool invocation inside a reasoning trace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolStepStatus {
    Done,
    Cached,
}

impl ToolStepStatus {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Done => "OK",
            Self::Cached => "CACHED",
        }
    }
}

/// Single step inside an assistant message's collapsible tool/reasoning trace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolTraceStep {
    pub tool_name: String,
    pub summary: String,
    pub detail: String,
    pub latency_ms: u32,
    pub status: ToolStepStatus,
}

/// Optional monospace code block attached to an assistant reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeSnippet {
    pub language: String,
    pub title: String,
    pub code: String,
}

/// Individual user or assistant message inside a thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatMessage {
    pub id: u64,
    pub role: MessageRole,
    pub timestamp: String,
    pub mode: Option<AgentMode>,
    pub content: String,
    pub tool_steps: Vec<ToolTraceStep>,
    pub trace_expanded: bool,
    pub snippet: Option<CodeSnippet>,
}

impl ChatMessage {
    #[must_use]
    pub fn total_trace_ms(&self) -> u32 {
        self.tool_steps.iter().map(|s| s.latency_ms).sum()
    }
}

/// Conversation thread containing ordered user and assistant turns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatThread {
    pub id: u64,
    pub title: String,
    pub updated_at: String,
    pub messages: Vec<ChatMessage>,
}

impl ChatThread {
    #[must_use]
    pub fn preview(&self) -> &str {
        self.messages
            .last()
            .map_or("Start a conversation...", |m| m.content.as_str())
    }
}

/// Pure-Rust multi-thread conversation model for [`super::ChatAgentPattern`].
#[derive(Clone, Debug)]
pub struct ChatAgentModel {
    threads: Vec<ChatThread>,
    active_thread_id: u64,
    next_thread_id: u64,
    next_message_id: u64,
    pending: std::collections::HashSet<ChatStream>,
    pub(super) demo: bool,
    turn_clock_mins: u32,
}

impl ChatAgentModel {
    /// Seeds realistic bilingual engineering & architecture sessions with tool traces and code cards.
    #[must_use]
    #[cfg(any(feature = "demo-data", test))]
    pub fn new_seeded() -> Self {
        let mut model = Self::from_threads(demo::seeded_threads());
        model.demo = true;
        model
    }

    /// Creates a caller-driven [`ChatAgentModel`] initialized with custom conversation `threads`.
    #[must_use]
    pub fn from_threads(threads: Vec<ChatThread>) -> Self {
        let active_thread_id = threads.first().map_or(0, |t| t.id);
        let max_tid = threads.iter().map(|t| t.id).max().unwrap_or(0);
        let max_mid = threads
            .iter()
            .flat_map(|t| t.messages.iter())
            .map(|m| m.id)
            .max()
            .unwrap_or(0);
        Self {
            threads,
            active_thread_id,
            next_thread_id: max_tid.saturating_add(1).max(1),
            next_message_id: max_mid.saturating_add(1).max(1),
            pending: Default::default(),
            demo: false,
            turn_clock_mins: 10 * 60 + 24,
        }
    }

    #[must_use]
    pub fn threads(&self) -> &[ChatThread] {
        &self.threads
    }

    #[must_use]
    pub const fn active_thread_id(&self) -> u64 {
        self.active_thread_id
    }

    #[must_use]
    pub fn active_thread(&self) -> Option<&ChatThread> {
        self.threads.iter().find(|t| t.id == self.active_thread_id)
    }

    #[must_use]
    pub fn thread_count(&self) -> usize {
        self.threads.len()
    }

    #[must_use]
    pub fn active_message_count(&self) -> usize {
        self.active_thread().map_or(0, |t| t.messages.len())
    }

    /// Create a local empty conversation. Only the explicit demo includes a welcome turn.
    pub fn create_thread(&mut self) -> u64 {
        let tid = self.next_thread_id;
        self.next_thread_id = self.next_thread_id.saturating_add(1);
        let ts = self.next_timestamp();
        #[cfg(any(feature = "demo-data", test))]
        let messages = if self.demo {
            vec![demo::welcome(self.alloc_message_id(), &ts)]
        } else {
            vec![]
        };
        #[cfg(not(any(feature = "demo-data", test)))]
        let messages = vec![];
        self.threads.insert(
            0,
            ChatThread {
                id: tid,
                title: format!("New Session #{tid}"),
                updated_at: ts,
                messages,
            },
        );
        self.active_thread_id = tid;
        tid
    }

    /// Start a host reply without attributing the next delta to the currently selected tab.
    pub fn begin_reply(
        &mut self,
        thread_id: u64,
        mode: AgentMode,
        timestamp: impl Into<String>,
    ) -> Option<ChatStream> {
        let ix = self.threads.iter().position(|t| t.id == thread_id)?;
        let id = self.alloc_message_id();
        let ts = timestamp.into();
        let thread = &mut self.threads[ix];
        thread
            .messages
            .push(bot_msg(id, &ts, mode, "", vec![], false, None));
        thread.updated_at = ts;
        let stream = ChatStream::new(thread_id, id);
        self.pending.insert(stream);
        Some(stream)
    }

    /// Append text to a live reply. Late events after completion or cancellation are ignored.
    pub fn push_delta(&mut self, stream: ChatStream, text: &str) -> bool {
        if !self.pending.contains(&stream) {
            return false;
        }
        let Some(reply) = self
            .threads
            .iter_mut()
            .find(|t| t.id == stream.thread_id)
            .and_then(|t| {
                t.messages
                    .iter_mut()
                    .rev()
                    .find(|m| m.id == stream.message_id)
            })
        else {
            return false;
        };
        reply.content.push_str(text);
        true
    }

    /// Commit a host response with optional trace and snippet.
    pub fn finish_reply(
        &mut self,
        stream: ChatStream,
        steps: Vec<ToolTraceStep>,
        snippet: Option<CodeSnippet>,
    ) -> bool {
        if !self.pending.remove(&stream) {
            return false;
        }
        let Some(reply) = self
            .threads
            .iter_mut()
            .find(|t| t.id == stream.thread_id)
            .and_then(|t| t.messages.iter_mut().find(|m| m.id == stream.message_id))
        else {
            return false;
        };
        reply.tool_steps = steps;
        reply.snippet = snippet;
        true
    }

    /// Keep partial text and remove any empty placeholder. The host owns transport cancellation.
    pub fn cancel_reply(&mut self, stream: ChatStream) -> bool {
        if !self.pending.remove(&stream) {
            return false;
        }
        if let Some(thread) = self.threads.iter_mut().find(|t| t.id == stream.thread_id) {
            thread
                .messages
                .retain(|m| m.id != stream.message_id || !m.content.is_empty());
        }
        true
    }

    /// Switches active session to `thread_id`, returning `true` if found.
    pub fn select_thread(&mut self, thread_id: u64) -> bool {
        if self.threads.iter().any(|t| t.id == thread_id) {
            self.active_thread_id = thread_id;
            true
        } else {
            false
        }
    }

    fn locate_message(&self, message_id: u64) -> Option<(usize, usize)> {
        let active = self.active_thread_id;
        if let Some((ti, t)) = self
            .threads
            .iter()
            .enumerate()
            .find(|(_, t)| t.id == active)
            && let Some(mi) = t.messages.iter().position(|m| m.id == message_id)
        {
            return Some((ti, mi));
        }
        self.threads.iter().enumerate().find_map(|(ti, t)| {
            t.messages
                .iter()
                .position(|m| m.id == message_id)
                .map(|mi| (ti, mi))
        })
    }

    /// Toggles the collapsible reasoning/tool trace on `message_id`, preferring the active thread.
    pub fn toggle_trace(&mut self, message_id: u64) -> Option<bool> {
        let (ti, mi) = self.locate_message(message_id)?;
        let msg = &mut self.threads[ti].messages[mi];
        msg.trace_expanded = !msg.trace_expanded;
        Some(msg.trace_expanded)
    }

    /// Looks up the code snippet belonging to `message_id` for clipboard copy, preferring the active thread.
    #[must_use]
    pub fn message_snippet(&self, message_id: u64) -> Option<&CodeSnippet> {
        let (ti, mi) = self.locate_message(message_id)?;
        self.threads[ti].messages[mi].snippet.as_ref()
    }

    /// Returns the new user ID in host mode or the synthetic reply ID for the demo.
    pub fn send_message(&mut self, raw_text: &str, mode: AgentMode) -> Option<u64> {
        let trimmed = raw_text.trim();
        if trimmed.is_empty() {
            return None;
        }
        #[cfg(any(feature = "demo-data", test))]
        if self.demo {
            return self.demo_send(trimmed, mode);
        }
        self.submit(trimmed, mode, "").map(|s| s.message_id)
    }

    /// Append only the actual user message and return stable IDs for the host.
    pub fn submit(
        &mut self,
        text: &str,
        mode: AgentMode,
        timestamp: impl Into<String>,
    ) -> Option<ChatSubmission> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        if self.threads.is_empty() {
            self.create_thread();
        }
        let id = self.alloc_message_id();
        let thread = self
            .threads
            .iter_mut()
            .find(|t| t.id == self.active_thread_id)?;
        let ts = timestamp.into();
        if thread.messages.is_empty() && thread.title.starts_with("New Session #") {
            thread.title = summarize_title(text);
        }
        if !ts.is_empty() {
            thread.updated_at = ts.clone();
        }
        thread.messages.push(user_msg(id, &ts, text));
        Some(ChatSubmission {
            thread_id: thread.id,
            message_id: id,
            prompt: text.to_owned(),
            mode,
        })
    }

    #[cfg(any(feature = "demo-data", test))]
    fn demo_send(&mut self, trimmed: &str, mode: AgentMode) -> Option<u64> {
        let (user_id, reply_id) = (self.alloc_message_id(), self.alloc_message_id());
        let (user_ts, reply_ts) = (self.next_timestamp(), self.next_timestamp());
        let steps = demo::synthesize_tool_steps(trimmed, mode);
        let snippet = demo::synthesize_snippet(trimmed, mode);
        let reply_text = demo::synthesize_reply_body(trimmed, mode, steps.len());

        let thread = self
            .threads
            .iter_mut()
            .find(|t| t.id == self.active_thread_id)?;
        if thread.title.starts_with("New Session #") {
            thread.title = summarize_title(trimmed);
        }
        thread.updated_at = reply_ts.clone();
        thread.messages.push(user_msg(user_id, &user_ts, trimmed));
        thread.messages.push(bot_msg(
            reply_id,
            &reply_ts,
            mode,
            &reply_text,
            steps,
            mode != AgentMode::Fast,
            snippet,
        ));
        Some(reply_id)
    }

    fn alloc_message_id(&mut self) -> u64 {
        let id = self.next_message_id;
        self.next_message_id = self.next_message_id.saturating_add(1);
        id
    }

    fn next_timestamp(&mut self) -> String {
        if !self.demo {
            return String::new();
        }
        self.turn_clock_mins = (self.turn_clock_mins + 1) % (24 * 60);
        format!(
            "{:02}:{:02}",
            self.turn_clock_mins / 60,
            self.turn_clock_mins % 60
        )
    }
}

#[cfg(test)]
#[path = "chat_tests.rs"]
mod tests;
