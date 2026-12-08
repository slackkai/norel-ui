//! Pure-Rust conversation state, multi-thread management, and reasoning traces for
//! [`super::ChatAgentPattern`].

use super::chat_agent_seed::{
    bot_msg, seeded_threads, step, summarize_title, synthesize_reply_body, synthesize_snippet,
    synthesize_tool_steps, user_msg,
};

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
    turn_clock_mins: u32,
}

impl ChatAgentModel {
    /// Seeds realistic bilingual engineering & architecture sessions with tool traces and code cards.
    #[must_use]
    pub fn new_seeded() -> Self {
        Self::from_threads(seeded_threads())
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

    /// Creates a fresh thread, seeds a welcome assistant turn, and activates it.
    pub fn create_thread(&mut self) -> u64 {
        let tid = self.next_thread_id;
        self.next_thread_id = self.next_thread_id.saturating_add(1);
        let mid = self.alloc_message_id();
        let ts = self.next_timestamp();
        let welcome = bot_msg(
            mid,
            &ts,
            AgentMode::Balanced,
            "New session ready. Ask about system architecture, API contracts, latency budgets, or bilingual layouts — 新会话已就绪。",
            vec![step(
                "workspace_context",
                "Loaded project architecture & design notes",
                "Indexed specifications · 0 warnings",
                14,
                ToolStepStatus::Cached,
            )],
            false,
            None,
        );
        self.threads.insert(
            0,
            ChatThread {
                id: tid,
                title: format!("New Session #{tid}"),
                updated_at: ts,
                messages: vec![welcome],
            },
        );
        self.active_thread_id = tid;
        tid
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

    /// Toggles the collapsible reasoning/tool trace on `message_id`.
    pub fn toggle_trace(&mut self, message_id: u64) -> Option<bool> {
        for thread in &mut self.threads {
            if let Some(msg) = thread.messages.iter_mut().find(|m| m.id == message_id) {
                msg.trace_expanded = !msg.trace_expanded;
                return Some(msg.trace_expanded);
            }
        }
        None
    }

    /// Looks up the code snippet belonging to `message_id` for clipboard copy.
    #[must_use]
    pub fn message_snippet(&self, message_id: u64) -> Option<&CodeSnippet> {
        self.threads
            .iter()
            .flat_map(|t| t.messages.iter())
            .find(|m| m.id == message_id)?
            .snippet
            .as_ref()
    }

    /// Appends a user turn and synthesizes a deterministic assistant reply with tool trace.
    pub fn send_message(&mut self, raw_text: &str, mode: AgentMode) -> Option<u64> {
        let trimmed = raw_text.trim();
        if trimmed.is_empty() {
            return None;
        }
        let (user_id, reply_id) = (self.alloc_message_id(), self.alloc_message_id());
        let (user_ts, reply_ts) = (self.next_timestamp(), self.next_timestamp());
        let steps = synthesize_tool_steps(trimmed, mode);
        let snippet = synthesize_snippet(trimmed, mode);
        let reply_text = synthesize_reply_body(trimmed, mode, steps.len());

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
        self.turn_clock_mins = (self.turn_clock_mins + 1) % (24 * 60);
        format!(
            "{:02}:{:02}",
            self.turn_clock_mins / 60,
            self.turn_clock_mins % 60
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_model_has_threads_and_messages() {
        let model = ChatAgentModel::new_seeded();
        assert_eq!(model.thread_count(), 3);
        assert_eq!(model.active_thread_id(), 1);
        assert!(model.active_message_count() >= 4);
    }

    #[test]
    fn create_and_select_threads_updates_active_session() {
        let mut model = ChatAgentModel::new_seeded();
        let created = model.create_thread();
        assert_eq!(model.thread_count(), 4);
        assert_eq!(model.active_thread_id(), created);
        assert_eq!(model.active_message_count(), 1);
        assert!(model.select_thread(2));
        assert_eq!(model.active_thread_id(), 2);
        assert!(!model.select_thread(999));
        assert_eq!(model.active_thread_id(), 2);
    }

    #[test]
    fn toggle_trace_flips_expanded_state_on_assistant_message() {
        let mut model = ChatAgentModel::new_seeded();
        assert_eq!(model.toggle_trace(2), Some(false));
        assert_eq!(model.toggle_trace(2), Some(true));
        assert_eq!(model.toggle_trace(9999), None);
    }

    #[test]
    fn send_message_across_modes_appends_user_and_assistant_with_traces() {
        let mut model = ChatAgentModel::new_seeded();
        let tid = model.create_thread();
        assert_eq!(model.active_thread_id(), tid);
        assert_eq!(model.send_message("   ", AgentMode::Fast), None);

        let fast_id = model.send_message("Check clip latency", AgentMode::Fast);
        let bal_id = model.send_message("Explain token contrast", AgentMode::Balanced);
        let deep_id = model.send_message("Audit rust layout code", AgentMode::Deep);
        assert!(fast_id.is_some() && bal_id.is_some() && deep_id.is_some());
        assert_eq!(model.active_message_count(), 7);

        if let Some(thread) = model.active_thread() {
            assert_eq!(thread.title, "Check clip latency");
            let fast = thread.messages.iter().find(|m| Some(m.id) == fast_id);
            let deep = thread.messages.iter().find(|m| Some(m.id) == deep_id);
            assert!(fast.is_some_and(|m| m.tool_steps.len() == 2 && !m.trace_expanded));
            assert!(deep.is_some_and(|m| m.tool_steps.len() == 4
                && m.trace_expanded
                && m.snippet.is_some()));
        }
    }

    #[test]
    fn from_threads_supports_caller_supplied_conversations_without_id_collisions() {
        let threads = vec![ChatThread {
            id: 42,
            title: "Custom Architecture Review".into(),
            updated_at: "11:00".into(),
            messages: vec![ChatMessage {
                id: 100,
                role: MessageRole::User,
                timestamp: "11:00".into(),
                mode: None,
                content: "Summarize storage contract".into(),
                tool_steps: Vec::new(),
                trace_expanded: false,
                snippet: None,
            }],
        }];
        let mut model = ChatAgentModel::from_threads(threads);
        assert_eq!(model.thread_count(), 1);
        assert_eq!(model.active_thread_id(), 42);
        assert_eq!(model.active_message_count(), 1);

        let reply_id = model.send_message("Check batch API", AgentMode::Balanced);
        assert!(reply_id.is_some_and(|id| id > 100));
        assert_eq!(model.active_message_count(), 3);

        let next_tid = model.create_thread();
        assert!(next_tid > 42);
        assert_eq!(model.thread_count(), 2);

        let empty = ChatAgentModel::from_threads(Vec::new());
        assert_eq!(empty.thread_count(), 0);
        assert_eq!(empty.active_message_count(), 0);
    }
}
