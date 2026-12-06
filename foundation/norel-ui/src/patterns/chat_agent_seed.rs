//! Deterministic conversation seeds and structured reply synthesis for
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
            &format!("Matched design & pattern rules for \"{topic}\""),
            "Scanned norel-design tokens, norel-ui primitives, and breakpoints",
            match mode {
                AgentMode::Fast => 18,
                AgentMode::Balanced => 34,
                AgentMode::Deep => 52,
            },
            ToolStepStatus::Cached,
        ),
        step(
            "layout_invariant_check",
            "Verified zero FastRoundedClip & 680px/960px stage folding",
            "Confirmed min_w(0) flex shrink and NorelStableSlot width reservation",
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
            "preset_contrast_probe",
            "Validated Precision hairline vs Tonal 5-level contrast",
            "Checked Light / Dark / OLED surface rungs against WCAG AA >= 4.5:1",
            if mode == AgentMode::Deep { 94 } else { 58 },
            ToolStepStatus::Done,
        ));
    }
    if mode == AgentMode::Deep {
        steps.push(step(
            "dual_backend_verify",
            "Cross-checked gpui-fast & gpui-pre rendering paths",
            "Zero vector path fallback, zero static rounded overflow_hidden, reduce_motion safe",
            112,
            ToolStepStatus::Done,
        ));
    }
    steps
}

pub(super) fn synthesize_reply_body(prompt: &str, mode: AgentMode, steps: usize) -> String {
    match mode {
        AgentMode::Fast => format!(
            "Quick answer ({steps} checks) for \"{prompt}\": keep rounded styling on NorelSurface without combining rounded(>0) + overflow_hidden, and use NorelStableSlot for dynamic labels."
        ),
        AgentMode::Balanced => format!(
            "Analyzed \"{prompt}\" across {steps} verified steps. Pair NorelSurface structural inset framing with Precision/Tonal tokens, and fold side panels into NorelRoot::open_sheet below 680px."
        ),
        AgentMode::Deep => format!(
            "Completed deep {steps}-step audit for \"{prompt}\". Both gpui-fast and gpui-pre stay fast when scroll viewports remain square, traces animate via NorelExpand, and buttons use NorelStableSlot."
        ),
    }
}

pub(super) fn synthesize_snippet(prompt: &str, mode: AgentMode) -> Option<CodeSnippet> {
    let lower = prompt.to_ascii_lowercase();
    let wants_code = mode == AgentMode::Deep
        || ["code", "rust", "clip", "layout", "slot"]
            .iter()
            .any(|k| lower.contains(k))
        || prompt.contains("代码")
        || prompt.contains("布局");
    wants_code.then(|| CodeSnippet {
        language: "rust".into(),
        title: "structural_inset_card.rs".into(),
        code: "NorelSurface::new(SurfaceLevel::Default)\n    .card()\n    .p(px(12.0))\n    .child(NorelStableSlot::label(mode.label(), AgentMode::ALL_LABELS))".into(),
    })
}

pub(super) fn seeded_threads() -> Vec<ChatThread> {
    vec![
        ChatThread {
            id: 1,
            title: "Layout & Clip Audit · 布局诊断".into(),
            updated_at: "10:18".into(),
            messages: vec![
                user_msg(1, "10:16", "Why does combining rounded cards with overflow_hidden drop resize FPS on gpui-fast? 怎么避免圆角裁剪回退？"),
                bot_msg(
                    2, "10:17", AgentMode::Deep,
                    "Combining rounded(>0) and overflow_hidden on a large scroll node triggers per-resize FastRoundedClip scene compilation (`rounded_clip_scene::compile`) on gpui-fast. Use NorelSurface Structural Inset Framing instead: keep scroll viewports non-rounded and pad inner rows cleanly.",
                    vec![
                        step("rg_workspace_scan", "Inspected 14 surface containers in foundation/norel-ui", "Verified NorelExpand outer clip remains strictly square (radius = 0px)", 28, ToolStepStatus::Cached),
                        step("d3d11_frame_profile", "Measured resize frame time at 720×520 and 1200×760", "0 static FastRoundedClip layers · p99 layout+paint 2.4 ms", 67, ToolStepStatus::Done),
                        step("verify_inset_framing", "Confirmed Precision 1px border & Tonal 20px card parity", "Row dividers inset cleanly with transparent resting fills", 41, ToolStepStatus::Done),
                    ],
                    true,
                    Some(CodeSnippet {
                        language: "rust".into(),
                        title: "inset_scroll_pattern.rs".into(),
                        code: "div().relative().flex_1().min_w(px(0.0)).min_h(px(0.0))\n    .overflow_hidden() // square viewport: zero FastRoundedClip\n    .child(scroll_body)\n    .child(Scrollbar::vertical(&scroll_handle))".into(),
                    }),
                ),
                user_msg(3, "10:18", "What about TabBar variants in toolbars?"),
                bot_msg(4, "10:18", AgentMode::Fast, "Always use TabBar::underline() (`radius == 0`, `inner_radius == 0`) instead of segmented or pill tabs, keeping toolbars crisp with zero static FastRoundedClip compilation passes.", vec![step("tab_bar_audit", "Checked TabBar::underline() clip geometry", "Confirmed radius == 0 across Compact / Standard / Comfortable", 19, ToolStepStatus::Cached)], false, None),
            ],
        },
        ChatThread {
            id: 2,
            title: "HCT Seed Palette & OLED".into(),
            updated_at: "09:45".into(),
            messages: vec![
                user_msg(10, "09:44", "How do User vs Assistant containers adapt between Precision and Tonal?"),
                bot_msg(11, "09:45", AgentMode::Balanced, "Precision separates roles with crisp 1px hairlines and 8px radii, while Tonal elevates Assistant turns onto borderless surface_container cards and User turns onto HCT primary_container fills.", vec![step("hct_tone_solver", "Resolved 5-level surface ladder across 5 seed colors", "Indigo, Cobalt, Sage, Terracotta, Rose · Dark & OLED verified", 36, ToolStepStatus::Done), step("wcag_contrast_gate", "Verified primary_container / on_primary_container >= 7.1:1", "Passed WCAG AAA for body copy on all curated seeds", 22, ToolStepStatus::Done)], false, None),
            ],
        },
        ChatThread {
            id: 3,
            title: "CJK IME & StableSlot 规范".into(),
            updated_at: "Yesterday".into(),
            messages: vec![
                user_msg(15, "18:20", "如何保证 Copy / Copied 与 Fast / Balanced / Deep 按钮切换时完全不抖动？"),
                bot_msg(16, "18:21", AgentMode::Balanced, "使用 NorelStableSlot::label(active, candidates) 在布局阶段按当前字体与字号实测所有候选文案的最大宽度，彻底消除硬编码像素宽与邻居抖动。", vec![step("stable_slot_audit", "Measured shaped glyph bounds under .SystemUIFont", "Zero sibling displacement across Copy/Copied and mode switches", 25, ToolStepStatus::Done)], false, None),
            ],
        },
    ]
}
