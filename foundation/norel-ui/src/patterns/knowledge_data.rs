//! Pure-Rust document tree, live bilingual search, Markdown parsing, TOC extraction,
//! reading statistics, and interactive checklist state for [`super::KnowledgePattern`].

/// Active presentation mode for [`super::KnowledgePattern`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum KnowledgeMode {
    #[default]
    Read,
    Edit,
}

impl KnowledgeMode {
    pub const ALL_LABELS: [&'static str; 2] = ["Read", "Edit"];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Read => "Read",
            Self::Edit => "Edit",
        }
    }

    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Read => Self::Edit,
            Self::Edit => Self::Read,
        }
    }
}

/// Semantic accent tone for a document's callout banner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalloutTone {
    Info,
    Tip,
    Warning,
}

/// Checkable task item rendered below the document body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChecklistItem {
    pub id: u64,
    pub label: String,
    pub done: bool,
}

/// Extracted heading entry for the live Table of Contents panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TocHeading {
    pub level: u8,
    pub text: String,
}

/// Structured block parsed from a note's live Markdown body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkdownBlock {
    Heading { level: u8, text: String },
    Paragraph(String),
    Bullet(String),
    Code(String),
}

/// Single document inside a notebook folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeDoc {
    pub id: u64,
    pub notebook: &'static str,
    pub title: String,
    pub updated_at: &'static str,
    pub tags: Vec<&'static str>,
    pub callout_tone: CalloutTone,
    pub callout_title: String,
    pub callout_body: String,
    pub markdown: String,
    pub checklist: Vec<ChecklistItem>,
}

/// Pure-Rust knowledge base model managing notebooks, search, Markdown edits, and checklists.
#[derive(Clone, Debug)]
pub struct KnowledgeModel {
    docs: Vec<KnowledgeDoc>,
    active_doc_id: u64,
    query: String,
    collapsed_notebooks: Vec<&'static str>,
}

impl KnowledgeModel {
    /// Seeds realistic English + 中文 design and engineering notes across 3 notebooks.
    #[must_use]
    pub fn new_seeded() -> Self {
        let mut docs = arch_docs();
        docs.extend(token_and_cjk_docs());
        Self {
            docs,
            active_doc_id: 1,
            query: String::new(),
            collapsed_notebooks: Vec::new(),
        }
    }

    #[must_use]
    pub const fn active_doc_id(&self) -> u64 {
        self.active_doc_id
    }

    #[must_use]
    pub fn active_doc(&self) -> Option<&KnowledgeDoc> {
        self.docs.iter().find(|d| d.id == self.active_doc_id)
    }

    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
    }

    pub fn select_doc(&mut self, doc_id: u64) -> bool {
        if self.docs.iter().any(|d| d.id == doc_id) {
            self.active_doc_id = doc_id;
            true
        } else {
            false
        }
    }

    pub fn toggle_notebook(&mut self, notebook: &'static str) {
        if let Some(pos) = self.collapsed_notebooks.iter().position(|&n| n == notebook) {
            self.collapsed_notebooks.remove(pos);
        } else {
            self.collapsed_notebooks.push(notebook);
        }
    }

    #[must_use]
    pub fn is_notebook_collapsed(&self, notebook: &'static str) -> bool {
        self.collapsed_notebooks.contains(&notebook)
    }

    #[must_use]
    pub fn filtered_docs(&self) -> Vec<&KnowledgeDoc> {
        let needle = self.query.trim().to_lowercase();
        if needle.is_empty() {
            return self.docs.iter().collect();
        }
        self.docs
            .iter()
            .filter(|d| {
                d.title.to_lowercase().contains(&needle)
                    || d.notebook.to_lowercase().contains(&needle)
                    || d.callout_body.to_lowercase().contains(&needle)
                    || d.markdown.to_lowercase().contains(&needle)
                    || d.tags.iter().any(|t| t.to_lowercase().contains(&needle))
            })
            .collect()
    }

    #[must_use]
    pub fn notebook_groups(&self) -> Vec<(&'static str, Vec<&KnowledgeDoc>)> {
        let mut groups: Vec<(&'static str, Vec<&KnowledgeDoc>)> = Vec::new();
        for doc in self.filtered_docs() {
            if let Some((_, list)) = groups.iter_mut().find(|(nb, _)| *nb == doc.notebook) {
                list.push(doc);
            } else {
                groups.push((doc.notebook, vec![doc]));
            }
        }
        groups
    }

    pub fn toggle_check(&mut self, item_id: u64) -> Option<bool> {
        let doc = self.docs.iter_mut().find(|d| d.id == self.active_doc_id)?;
        let item = doc.checklist.iter_mut().find(|i| i.id == item_id)?;
        item.done = !item.done;
        Some(item.done)
    }

    #[must_use]
    pub fn checklist_progress(&self) -> (usize, usize) {
        self.active_doc().map_or((0, 0), |d| {
            (
                d.checklist.iter().filter(|i| i.done).count(),
                d.checklist.len(),
            )
        })
    }

    #[must_use]
    pub fn reading_stats(&self) -> (usize, usize) {
        self.active_doc()
            .map_or((0, 0), |d| compute_reading_stats(&d.markdown))
    }

    #[must_use]
    pub fn active_toc(&self) -> Vec<TocHeading> {
        self.active_doc()
            .map_or_else(Vec::new, |d| extract_toc(&d.markdown))
    }

    pub fn update_markdown(&mut self, text: impl Into<String>) {
        if let Some(doc) = self.docs.iter_mut().find(|d| d.id == self.active_doc_id) {
            doc.markdown = text.into();
        }
    }
}

/// Parses lightweight Markdown (headings, bullets, fenced code blocks, paragraphs) for reading.
#[must_use]
pub fn parse_markdown_blocks(markdown: &str) -> Vec<MarkdownBlock> {
    let (mut blocks, mut para, mut code_lines) = (Vec::new(), Vec::new(), None::<Vec<&str>>);
    for raw in markdown.lines() {
        let trimmed = raw.trim();
        if trimmed.starts_with("```") {
            flush_paragraph(&mut para, &mut blocks);
            if let Some(lines) = code_lines.take() {
                blocks.push(MarkdownBlock::Code(lines.join("\n")));
            } else {
                code_lines = Some(Vec::new());
            }
            continue;
        }
        if let Some(lines) = code_lines.as_mut() {
            lines.push(raw);
        } else if trimmed.is_empty() {
            flush_paragraph(&mut para, &mut blocks);
        } else if let Some((level, heading)) = parse_heading_line(trimmed) {
            flush_paragraph(&mut para, &mut blocks);
            blocks.push(MarkdownBlock::Heading {
                level,
                text: heading.to_string(),
            });
        } else if let Some(bullet) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            flush_paragraph(&mut para, &mut blocks);
            blocks.push(MarkdownBlock::Bullet(bullet.trim().to_string()));
        } else {
            para.push(trimmed);
        }
    }
    flush_paragraph(&mut para, &mut blocks);
    if let Some(lines) = code_lines {
        blocks.push(MarkdownBlock::Code(lines.join("\n")));
    }
    blocks
}

/// Extracts `#`, `##`, and `###` headings outside fenced code blocks for the TOC panel.
#[must_use]
pub fn extract_toc(markdown: &str) -> Vec<TocHeading> {
    let (mut toc, mut in_code) = (Vec::new(), false);
    for raw in markdown.lines() {
        let trimmed = raw.trim();
        if trimmed.starts_with("```") {
            in_code = !in_code;
        } else if !in_code && let Some((level, text)) = parse_heading_line(trimmed) {
            toc.push(TocHeading {
                level,
                text: text.to_string(),
            });
        }
    }
    toc
}

/// Counts Latin words + CJK characters and estimates reading time (`~220` units/min).
#[must_use]
pub fn compute_reading_stats(markdown: &str) -> (usize, usize) {
    let (mut units, mut in_latin) = (0usize, false);
    for ch in markdown.chars() {
        if is_cjk_char(ch) {
            if in_latin {
                units += 1;
                in_latin = false;
            }
            units += 1;
        } else if ch.is_alphanumeric() {
            in_latin = true;
        } else if in_latin {
            units += 1;
            in_latin = false;
        }
    }
    if in_latin {
        units += 1;
    }
    (
        units,
        if units == 0 {
            0
        } else {
            units.div_ceil(220).max(1)
        },
    )
}

fn parse_heading_line(line: &str) -> Option<(u8, &str)> {
    line.strip_prefix("### ")
        .map(|r| (3, r.trim()))
        .or_else(|| line.strip_prefix("## ").map(|r| (2, r.trim())))
        .or_else(|| line.strip_prefix("# ").map(|r| (1, r.trim())))
}

fn flush_paragraph(para: &mut Vec<&str>, blocks: &mut Vec<MarkdownBlock>) {
    if !para.is_empty() {
        blocks.push(MarkdownBlock::Paragraph(para.join(" ")));
        para.clear();
    }
}

const fn is_cjk_char(ch: char) -> bool {
    matches!(ch as u32, 0x4E00..=0x9FFF | 0x3400..=0x4DBF | 0xF900..=0xFAFF)
}

fn chk(id: u64, label: &str, done: bool) -> ChecklistItem {
    ChecklistItem {
        id,
        label: label.into(),
        done,
    }
}

fn arch_docs() -> Vec<KnowledgeDoc> {
    vec![
        KnowledgeDoc {
            id: 1, notebook: "Architecture · 架构", title: "Norel Architecture Rules · 架构铁律".into(),
            updated_at: "2026-12-06", tags: vec!["GPUI", "Zero-Clip", "Core"],
            callout_tone: CalloutTone::Info, callout_title: "Structural Inset Framing".into(),
            callout_body: "Never combine rounded(>0) + overflow_hidden on large scroll viewports. Keep scroll frames square and let NorelSurface cards carry clean corner geometry.".into(),
            markdown: "# Rendering Invariants\n\nNorel desktop workspaces must stay smooth at 120 Hz across gpui-fast and gpui-pre without static FastRoundedClip scene compilation overhead.\n\n## Surface Discipline · 表面层次\n\n- Precision relies on crisp 1px outline_variant hairlines and tight 4–8px radii.\n- Tonal relies on borderless 5-level HCT surface rungs and generous 20px cards.\n- Always use TabBar::underline() instead of segmented or pill clip frames.\n\n### Layout Slot Verification\n\n```rust\nNorelStableSlot::label(mode.label(), KnowledgeMode::ALL_LABELS)\n```\n\n动态标签统一交由 NorelStableSlot 按当前字体实时测量，保证切换时零抖动。".into(),
            checklist: vec![
                chk(101, "Audit scroll containers for zero static FastRoundedClip", true),
                chk(102, "Verify 720×520 narrow-stage sheet folding", true),
                chk(103, "Replace dynamic button labels with NorelStableSlot", false),
                chk(104, "Run clippy -D warnings on gpui-fast and gpui-pre", false),
            ],
        },
        KnowledgeDoc {
            id: 2, notebook: "Architecture · 架构", title: "Responsive Stage Tiers (680px / 960px)".into(),
            updated_at: "2026-12-05", tags: vec!["Responsive", "Layout", "Sheets"],
            callout_tone: CalloutTone::Tip, callout_title: "Three-Tier Folding Contract".into(),
            callout_body: "Wide (>= 960px) shows all 3 columns, Medium (680–959px) hides auxiliary TOC, and Narrow (< 680px) folds sidebars into NorelRoot::open_sheet.".into(),
            markdown: "# Stage Width Probe\n\nA zero-height passive canvas observer measures actual stage width and triggers at most one deferred notify when crossing 680px or 960px.\n\n## Flex Shrink Safety\n\n- Every flex column sets min_w(px(0.0)) and min_h(px(0.0)).\n- Top toolbars enable flex_wrap() so controls wrap instead of clipping.\n- Reading canvases cap measure at 680px for comfortable eye scan.".into(),
            checklist: vec![
                chk(201, "Mount stage_width_probe on .relative() pattern root", true),
                chk(202, "Verify 0px horizontal clip at 720×520", false),
                chk(203, "Confirm right TOC reappears cleanly at >= 960px", false),
            ],
        },
    ]
}

fn token_and_cjk_docs() -> Vec<KnowledgeDoc> {
    vec![
        KnowledgeDoc {
            id: 3, notebook: "Design Tokens", title: "HCT Tonal Surfaces & OLED Contrast".into(),
            updated_at: "2026-12-04", tags: vec!["HCT", "OLED", "WCAG"],
            callout_tone: CalloutTone::Info, callout_title: "Perceptual Luminance".into(),
            callout_body: "All five curated seed colors (Indigo, Cobalt, Sage, Terracotta, Rose) project into Light, Dark, and pure-black OLED ladders with >= 4.5:1 text contrast.".into(),
            markdown: "# Five-Level Surface Ladder\n\nSurface elevation moves from surface_container_lowest through surface_container_highest without heavy drop shadows.\n\n## Pure-Black OLED Mode\n\n- Canvas drops to #000000 while elevated cards step cleanly to dark tonal neutrals.\n- Interactive state layers preserve subtle primary tinting in Tonal mode.".into(),
            checklist: vec![
                chk(301, "Check primary_container readability across all 5 seeds", true),
                chk(302, "Validate OLED contrast in Light/Dark toggle sweeps", true),
                chk(303, "Export updated DesignConfig Rust snippet", false),
            ],
        },
        KnowledgeDoc {
            id: 4, notebook: "Design Tokens", title: "Spring Physics & Reduced Motion · 物理动效".into(),
            updated_at: "2026-12-03", tags: vec!["Spring", "Motion", "A11y"],
            callout_tone: CalloutTone::Warning, callout_title: "Zero Overshoot on Height Containers".into(),
            callout_body: "NorelExpand clamps damping_ratio >= 1.0 and snaps immediately when reduce_motion is enabled or the window is inactive.".into(),
            markdown: "# Interruptible Springs\n\nHeight and switch animations integrate analytic spring velocity so rapid toggles reverse mid-flight without snapping.\n\n## Accessibility Policy\n\n- Respect ReduceMotionMode::Reduce with zero idle animation frames.\n- Settle cleanly within 0.5px epsilon to keep GPU utilization at 0% idle.".into(),
            checklist: vec![
                chk(401, "Confirm critically-damped NorelExpand convergence", true),
                chk(402, "Test ReduceMotionMode::Reduce instant settle", false),
            ],
        },
        KnowledgeDoc {
            id: 5, notebook: "Engineering Notes", title: "双语排版与 CJK IME 输入实践".into(),
            updated_at: "2026-12-02", tags: vec!["CJK", "IME", "Typography"],
            callout_tone: CalloutTone::Tip, callout_title: "原生系统字体回退".into(),
            callout_body: "Windows 默认采用 .SystemUIFont 与 Consolas，避免启动期全量枚举 DirectWrite 字体族，兼顾中英文混排清晰度与冷启动速度。".into(),
            markdown: "# 中英文混排规范\n\n在桌面知识库与对话流中，最佳阅读行宽控制在 680px 左右，既便于英文单词扫视，也能保证中文长段呼吸感。\n\n## IME 组合输入验证\n\n- 上游 Input 与 Textarea 支持完整中文 IME 候选窗定位与撤回栈。\n- 切换 Read / Edit 模式时实时同步 Markdown 正文、字数统计与目录大纲。".into(),
            checklist: vec![
                chk(501, "验证中英文关键词实时检索笔记树", true),
                chk(502, "测试 Textarea 编辑后切回 Read 立即刷新大纲", false),
            ],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_filters_bilingual_notes_across_titles_tags_and_body() {
        let mut model = KnowledgeModel::new_seeded();
        assert_eq!(model.filtered_docs().len(), 5);
        model.set_query("OLED");
        assert_eq!(model.filtered_docs().len(), 1);
        model.set_query("中英文");
        assert_eq!(model.filtered_docs().len(), 1);
        assert_eq!(model.filtered_docs()[0].id, 5);
        model.set_query("");
        assert_eq!(model.notebook_groups().len(), 3);
    }

    #[test]
    fn checklist_toggle_updates_progress_counts() {
        let mut model = KnowledgeModel::new_seeded();
        assert_eq!(model.checklist_progress(), (2, 4));
        assert_eq!(model.toggle_check(103), Some(true));
        assert_eq!(model.checklist_progress(), (3, 4));
        assert_eq!(model.toggle_check(101), Some(false));
        assert_eq!(model.checklist_progress(), (2, 4));
        assert_eq!(model.toggle_check(9999), None);
    }

    #[test]
    fn markdown_edit_updates_reading_stats_and_toc_immediately() {
        let mut model = KnowledgeModel::new_seeded();
        assert_eq!(model.active_toc().len(), 3);
        model
            .update_markdown("# Alpha\n\nHello world 你好世界\n\n```md\n# Ignored\n```\n\n## Beta");
        let toc = model.active_toc();
        assert_eq!(toc.len(), 2);
        assert_eq!(toc[0].text, "Alpha");
        assert_eq!(toc[1].text, "Beta");
        let (words, minutes) = model.reading_stats();
        assert!(words >= 9);
        assert_eq!(minutes, 1);
    }

    #[test]
    fn notebook_collapse_and_doc_selection_work_deterministically() {
        let mut model = KnowledgeModel::new_seeded();
        model.toggle_notebook("Design Tokens");
        assert!(model.is_notebook_collapsed("Design Tokens"));
        model.toggle_notebook("Design Tokens");
        assert!(!model.is_notebook_collapsed("Design Tokens"));
        assert!(model.select_doc(5));
        assert_eq!(model.active_doc_id(), 5);
        assert!(!model.select_doc(999));
        assert_eq!(model.active_doc_id(), 5);
    }
}
