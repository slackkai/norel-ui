//! Deterministic domain-neutral conversation seeds and structured reply synthesis for
//! [`super::ChatAgentPattern`].

use super::chat_agent_data::{
    AgentMode, ChatMessage, ChatThread, CodeSnippet, MessageRole, ToolStepStatus, ToolTraceStep,
};

pub(super) fn step(
    tool: &str,
    summary: &str,
    detail: &str,
    latency_ms: u32,
    status: ToolStepStatus,
) -> ToolTraceStep {
    ToolTraceStep {
        tool_name: tool.into(),
        summary: summary.into(),
        detail: detail.into(),
        latency_ms,
        status,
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

pub(super) fn synthesize_tool_steps(prompt: &str, mode: AgentMode) -> Vec<ToolTraceStep> {
    let topic = summarize_title(prompt);
    let mut steps = vec![
        step(
            "context_index",
            &format!("Indexed project architecture notes for \"{topic}\""),
            "Scanned API specifications, module boundaries, and latency budgets",
            match mode {
                AgentMode::Fast => 18,
                AgentMode::Balanced => 34,
                AgentMode::Deep => 52,
            },
            ToolStepStatus::Cached,
        ),
        step(
            "invariant_check",
            "Verified responsive layout and backpressure contracts",
            "Confirmed bounded queues, zero layout shift, and clean error propagation",
            match mode {
                AgentMode::Fast => 24,
                AgentMode::Balanced => 49,
                AgentMode::Deep => 86,
            },
            ToolStepStatus::Done,
        ),
    ];
    if matches!(mode, AgentMode::Balanced | AgentMode::Deep) {
        steps.push(step(
            "contrast_accessibility_probe",
            "Validated semantic contrast and keyboard navigation",
            "Checked Light / Dark / High-Contrast ratios against WCAG AA >= 4.5:1",
            if mode == AgentMode::Deep { 94 } else { 58 },
            ToolStepStatus::Done,
        ));
    }
    if mode == AgentMode::Deep {
        steps.push(step(
            "cross_platform_verify",
            "Cross-checked Windows, macOS, and Linux CI targets",
            "Memory-safe crates, panic-free error paths, deterministic unit tests green",
            112,
            ToolStepStatus::Done,
        ));
    }
    steps
}

pub(super) fn synthesize_reply_body(prompt: &str, mode: AgentMode, steps: usize) -> String {
    match mode {
        AgentMode::Fast => format!(
            "Quick answer ({steps} checks) for \"{prompt}\": isolate state transitions behind explicit immutable snapshots and reserve label widths dynamically to prevent sibling jitter."
        ),
        AgentMode::Balanced => format!(
            "Analyzed \"{prompt}\" across {steps} verified steps. Keep data models pure and testable, pass callbacks at the boundary, and fold secondary panels into drawers below 680px."
        ),
        AgentMode::Deep => format!(
            "Completed deep {steps}-step architecture review for \"{prompt}\". Decouple domain logic from presentation state, cap queue depth with explicit backpressure, and verify accessible contrast across all surface levels."
        ),
    }
}

pub(super) fn synthesize_snippet(prompt: &str, mode: AgentMode) -> Option<CodeSnippet> {
    let lower = prompt.to_ascii_lowercase();
    let wants_code = mode == AgentMode::Deep
        || ["code", "rust", "batch", "layout", "slot", "api"]
            .iter()
            .any(|k| lower.contains(k))
        || prompt.contains("代码")
        || prompt.contains("布局");
    wants_code.then(|| CodeSnippet {
        language: "rust".into(),
        title: "bounded_batch_worker.rs".into(),
        code: "pub fn flush_batch<T>(queue: &mut Vec<T>, limit: usize) -> Vec<T> {\n    let count = queue.len().min(limit);\n    queue.drain(..count).collect()\n}".into(),
    })
}

pub(super) fn seeded_threads() -> Vec<ChatThread> {
    vec![thread_telemetry(), thread_tokens(), thread_typography()]
}

fn thread_telemetry() -> ChatThread {
    ChatThread {
        id: 1,
        title: "Telemetry Pipeline & Latency · 延迟诊断".into(),
        updated_at: "10:18".into(),
        messages: vec![
            user_msg(
                1,
                "10:16",
                "Why did our telemetry ingestion worker hit p99 spikes under bursty traffic? 怎么降低批量写入抖动？",
            ),
            bot_msg(
                2,
                "10:17",
                AgentMode::Deep,
                "Unbounded channel buffering caused periodic allocation storms whenever downstream storage stalled. Switching to a fixed-capacity ring with bounded micro-batches stabilizes p99 latency and keeps memory flat under burst load.",
                vec![
                    step(
                        "trace_query",
                        "Inspected 14 ingestion spans across worker shards",
                        "Identified 42ms allocation spikes at 10k events/s",
                        28,
                        ToolStepStatus::Cached,
                    ),
                    step(
                        "flamegraph_diff",
                        "Compared p50/p99 frame budgets at 1x and 5x burst load",
                        "Bounded 256-item batches cut p99 latency from 38.4 ms to 2.4 ms",
                        67,
                        ToolStepStatus::Done,
                    ),
                    step(
                        "backpressure_audit",
                        "Verified graceful drop & retry telemetry counters",
                        "Zero silent queue drops; metrics surface saturation cleanly",
                        41,
                        ToolStepStatus::Done,
                    ),
                ],
                true,
                Some(CodeSnippet {
                    language: "rust".into(),
                    title: "bounded_batch_worker.rs".into(),
                    code: "pub fn drain_micro_batch<T>(buf: &mut Vec<T>, cap: usize) -> Vec<T> {\n    let take = buf.len().min(cap);\n    buf.drain(..take).collect()\n}".into(),
                }),
            ),
            user_msg(
                3,
                "10:18",
                "How should we size retry backoff for transient timeouts?",
            ),
            bot_msg(
                4,
                "10:18",
                AgentMode::Fast,
                "Use capped exponential backoff with full jitter (e.g. 50ms base, 2s ceiling, max 4 attempts) so synchronized clients never form a retry thundering herd.",
                vec![step(
                    "retry_budget_check",
                    "Simulated 200 concurrent clients under 5% packet loss",
                    "Full jitter reduced peak retry amplification by 74%",
                    19,
                    ToolStepStatus::Cached,
                )],
                false,
                None,
            ),
        ],
    }
}

fn thread_tokens() -> ChatThread {
    ChatThread {
        id: 2,
        title: "Design Tokens & Contrast Audit".into(),
        updated_at: "09:45".into(),
        messages: vec![
            user_msg(
                10,
                "09:44",
                "How should elevated cards and primary accents stay readable across Light, Dark, and OLED themes?",
            ),
            bot_msg(
                11,
                "09:45",
                AgentMode::Balanced,
                "Derive surface rungs from perceptual lightness steps instead of raw opacity overlays, and pair every semantic container role with an explicit foreground token verified at >= 4.5:1 contrast.",
                vec![
                    step(
                        "palette_solver",
                        "Evaluated 5-level surface ladders across 6 brand seeds",
                        "Verified Light, Dark, and pure-black OLED tonal separation",
                        36,
                        ToolStepStatus::Done,
                    ),
                    step(
                        "wcag_contrast_gate",
                        "Verified container / on_container ratios >= 7.1:1",
                        "Passed WCAG AAA for body copy across all tested palettes",
                        22,
                        ToolStepStatus::Done,
                    ),
                ],
                false,
                None,
            ),
        ],
    }
}

fn thread_typography() -> ChatThread {
    ChatThread {
        id: 3,
        title: "双语排版与稳定布局规范".into(),
        updated_at: "Yesterday".into(),
        messages: vec![
            user_msg(
                15,
                "18:20",
                "如何保证 Copy / Copied 与 Fast / Balanced / Deep 按钮切换时完全不抖动？",
            ),
            bot_msg(
                16,
                "18:21",
                AgentMode::Balanced,
                "在布局阶段按当前字体与字号实测所有候选文案的最大宽度并预留稳定内容槽，避免硬编码像素宽度，从而彻底消除中英文切换或状态变更时的邻居位移。",
                vec![step(
                    "layout_slot_audit",
                    "Measured shaped glyph bounds across CJK and Latin fonts",
                    "Zero sibling displacement across state toggles and locale switches",
                    25,
                    ToolStepStatus::Done,
                )],
                false,
                None,
            ),
        ],
    }
}
