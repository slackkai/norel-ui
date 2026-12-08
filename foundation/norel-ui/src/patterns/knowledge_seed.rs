//! Domain-neutral bilingual demo documents seeded by [`super::knowledge_data::KnowledgeModel`].

use super::knowledge_data::{CalloutTone, ChecklistItem, KnowledgeDoc};

fn chk(id: u64, label: &str, done: bool) -> ChecklistItem {
    ChecklistItem {
        id,
        label: label.into(),
        done,
    }
}

/// Returns five domain-neutral English + 中文 engineering, design-token, and typography notes.
pub(super) fn seeded_docs() -> Vec<KnowledgeDoc> {
    let mut docs = arch_docs();
    docs.extend(token_and_cjk_docs());
    docs
}

fn arch_docs() -> Vec<KnowledgeDoc> {
    vec![
        KnowledgeDoc {
            id: 1,
            notebook: "Architecture · 架构".into(),
            title: "System Boundaries & Latency · 架构规范".into(),
            updated_at: "2026-12-06".into(),
            tags: vec!["Architecture".into(), "Performance".into(), "Core".into()],
            callout_tone: CalloutTone::Info,
            callout_title: "Structural Separation".into(),
            callout_body: "Keep pure domain models free of presentation state so every state transition can be validated with fast, deterministic unit tests.".into(),
            markdown: "# Performance Invariants\n\nDesktop workspaces stay responsive at high refresh rates when list rows are virtualized, queues are bounded, and scroll containers avoid expensive full-scene re-compilation.\n\n## Visual Hierarchy · 表面层次\n\n- Crisp hairline themes separate regions with 1px structural dividers and compact radii.\n- Tonal surfaces establish depth using graduated background steps instead of heavy shadows.\n- Adaptive tab strips wrap cleanly on narrow screens without clipping labels.\n\n### Stable Label Reservation\n\n```rust\nNorelStableSlot::label(mode.label(), KnowledgeMode::ALL_LABELS)\n```\n\n动态标签按当前字体实测候选宽度，确保文案或状态切换时零抖动。".into(),
            checklist: vec![
                chk(101, "Keep pure data models isolated from rendering modules", true),
                chk(102, "Verify 720×520 narrow-stage drawer folding", true),
                chk(103, "Reserve candidate widths on stateful toolbar labels", false),
                chk(104, "Run clippy -D warnings across all workspace targets", false),
            ],
        },
        KnowledgeDoc {
            id: 2,
            notebook: "Architecture · 架构".into(),
            title: "Responsive Stage Tiers (680px / 960px)".into(),
            updated_at: "2026-12-05".into(),
            tags: vec!["Responsive".into(), "Layout".into(), "Drawers".into()],
            callout_tone: CalloutTone::Tip,
            callout_title: "Three-Tier Folding Contract".into(),
            callout_body: "Wide (>= 960px) shows all 3 columns, Medium (680–959px) hides auxiliary TOC, and Narrow (< 680px) folds sidebars into slide-over drawers.".into(),
            markdown: "# Stage Width Probe\n\nA zero-height passive observer measures actual stage width and triggers at most one deferred refresh when crossing 680px or 960px.\n\n## Flex Shrink Safety\n\n- Every flex column sets min_w(px(0.0)) and min_h(px(0.0)).\n- Top toolbars enable wrapping so controls reflow instead of clipping.\n- Reading canvases cap measure at 680px for comfortable eye scan.".into(),
            checklist: vec![
                chk(201, "Attach breakpoint observer to relative pattern container", true),
                chk(202, "Verify 0px horizontal clip at 720×520", false),
                chk(203, "Confirm right outline reappears cleanly at >= 960px", false),
            ],
        },
    ]
}

fn token_and_cjk_docs() -> Vec<KnowledgeDoc> {
    vec![
        KnowledgeDoc {
            id: 3,
            notebook: "Design Tokens".into(),
            title: "Perceptual Tonal Surfaces & OLED Contrast".into(),
            updated_at: "2026-12-04".into(),
            tags: vec!["Color".into(), "OLED".into(), "WCAG".into()],
            callout_tone: CalloutTone::Info,
            callout_title: "Perceptual Luminance".into(),
            callout_body: "Curated brand seeds project into Light, Dark, and pure-black OLED surface ladders while maintaining >= 4.5:1 text contrast.".into(),
            markdown: "# Five-Level Surface Ladder\n\nSurface elevation moves from lowest recess through highest overlay without relying on muddy alpha stacks.\n\n## Pure-Black OLED Mode\n\n- Canvas drops to #000000 while elevated cards step cleanly to dark tonal neutrals.\n- Interactive state layers preserve subtle primary tinting across themes.".into(),
            checklist: vec![
                chk(301, "Audit primary container readability across all brand seeds", true),
                chk(302, "Validate OLED contrast in Light/Dark toggle sweeps", true),
                chk(303, "Export updated design token configuration snippet", false),
            ],
        },
        KnowledgeDoc {
            id: 4,
            notebook: "Design Tokens".into(),
            title: "Spring Physics & Reduced Motion · 物理动效".into(),
            updated_at: "2026-12-03".into(),
            tags: vec!["Spring".into(), "Motion".into(), "A11y".into()],
            callout_tone: CalloutTone::Warning,
            callout_title: "Zero Overshoot on Height Containers".into(),
            callout_body: "Expandable panels clamp damping_ratio >= 1.0 and settle immediately when reduced motion is enabled or the window loses focus.".into(),
            markdown: "# Interruptible Springs\n\nHeight and toggle transitions integrate analytic spring velocity so rapid clicks reverse mid-flight without snapping.\n\n## Accessibility Policy\n\n- Honor reduced-motion preferences with zero idle animation frames.\n- Settle cleanly within 0.5px epsilon to keep idle CPU utilization at 0%.".into(),
            checklist: vec![
                chk(401, "Confirm critically-damped disclosure convergence", true),
                chk(402, "Test reduced-motion instant settle behavior", false),
            ],
        },
        KnowledgeDoc {
            id: 5,
            notebook: "Engineering Notes".into(),
            title: "双语排版与 CJK IME 输入实践".into(),
            updated_at: "2026-12-02".into(),
            tags: vec!["CJK".into(), "IME".into(), "Typography".into()],
            callout_tone: CalloutTone::Tip,
            callout_title: "原生系统字体回退".into(),
            callout_body: "优先采用系统原生界面字体与等宽字体组合，避免启动期全量枚举字体族，兼顾中英文混排清晰度与冷启动速度。".into(),
            markdown: "# 中英文混排规范\n\n在桌面知识库与对话流中，最佳阅读行宽控制在 680px 左右，既便于英文单词扫视，也能保证中文长段呼吸感。\n\n## IME 组合输入验证\n\n- 单行与多行编辑器均需支持完整中文 IME 候选窗定位与撤回栈。\n- 切换 Read / Edit 模式时实时同步 Markdown 正文、字数统计与目录大纲。".into(),
            checklist: vec![
                chk(501, "验证中英文关键词实时检索笔记树", true),
                chk(502, "测试多行编辑后切回 Read 立即刷新大纲", false),
            ],
        },
    ]
}
