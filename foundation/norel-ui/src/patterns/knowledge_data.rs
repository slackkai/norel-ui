//! Pure-Rust document tree, live bilingual search, Markdown parsing, TOC extraction,
//! reading statistics, and interactive checklist state for [`super::KnowledgePattern`].

#[cfg(any(feature = "demo-data", test))]
use super::knowledge_seed::seeded_docs;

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
    pub notebook: String,
    pub title: String,
    pub updated_at: String,
    pub tags: Vec<String>,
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
    collapsed_notebooks: Vec<String>,
}

impl KnowledgeModel {
    /// Seeds realistic English + 中文 design and engineering notes across 3 notebooks.
    #[must_use]
    #[cfg(any(feature = "demo-data", test))]
    pub fn new_seeded() -> Self {
        Self::from_docs(seeded_docs())
    }

    /// Creates a caller-driven [`KnowledgeModel`] initialized with custom [`KnowledgeDoc`]s.
    #[must_use]
    pub fn from_docs(docs: Vec<KnowledgeDoc>) -> Self {
        let active_doc_id = docs.first().map_or(0, |d| d.id);
        Self {
            docs,
            active_doc_id,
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

    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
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

    pub fn toggle_notebook(&mut self, notebook: &str) {
        if let Some(pos) = self
            .collapsed_notebooks
            .iter()
            .position(|n| n.as_str() == notebook)
        {
            self.collapsed_notebooks.remove(pos);
        } else {
            self.collapsed_notebooks.push(notebook.to_string());
        }
    }

    #[must_use]
    pub fn is_notebook_collapsed(&self, notebook: &str) -> bool {
        self.collapsed_notebooks
            .iter()
            .any(|n| n.as_str() == notebook)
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
    pub fn notebook_groups(&self) -> Vec<(&str, Vec<&KnowledgeDoc>)> {
        let mut groups: Vec<(&str, Vec<&KnowledgeDoc>)> = Vec::new();
        for doc in self.filtered_docs() {
            let nb = doc.notebook.as_str();
            if let Some((_, list)) = groups.iter_mut().find(|(existing, _)| *existing == nb) {
                list.push(doc);
            } else {
                groups.push((nb, vec![doc]));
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

    #[test]
    fn from_docs_supports_caller_supplied_owned_documents() {
        let docs = vec![KnowledgeDoc {
            id: 77,
            notebook: "Product Specs".into(),
            title: "Release Checklist".into(),
            updated_at: "2026-12-07".into(),
            tags: vec!["Release".into(), "QA".into()],
            callout_tone: CalloutTone::Tip,
            callout_title: "Ship Gate".into(),
            callout_body: "Verify all automated suites pass before tagging.".into(),
            markdown: "# Overview\n\nAll gates nominal.\n\n## Rollout".into(),
            checklist: vec![ChecklistItem {
                id: 1,
                label: "Tag release commit".into(),
                done: false,
            }],
        }];
        let mut model = KnowledgeModel::from_docs(docs);
        assert_eq!(model.active_doc_id(), 77);
        assert_eq!(model.notebook_groups().len(), 1);
        assert_eq!(model.active_toc().len(), 2);
        assert_eq!(model.toggle_check(1), Some(true));
        model.toggle_notebook("Product Specs");
        assert!(model.is_notebook_collapsed("Product Specs"));

        let empty = KnowledgeModel::from_docs(Vec::new());
        assert_eq!(empty.active_doc(), None);
        assert_eq!(empty.checklist_progress(), (0, 0));
    }
}
