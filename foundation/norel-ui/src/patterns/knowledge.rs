//! Interactive Knowledge / Notes workspace pattern built on `norel-ui` primitives and
//! upstream `gpui-component` (`Input`, `Textarea`, `Checkbox`, `Button`, `Sheet`).

use std::rc::Rc;

use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, ScrollHandle,
    Styled as _, Subscription, Window, div, prelude::FluentBuilder as _, px,
};

use super::knowledge_data::{KnowledgeDoc, KnowledgeModel};
use super::knowledge_toc::render_knowledge_toolbar;
use super::knowledge_view::{render_document_stage, render_notebook_sidebar, render_toc_panel};
use super::pattern_chrome::{pattern_root_style, resolve_pattern_chrome};
use super::{
    StageTier, effective_stage_width, is_narrow_stage, is_wide_aux_stage, stage_width_probe,
};
use crate::drawer_reveal::NorelDrawerReveal;
use crate::theme_bridge::active_design_preset;

pub use super::knowledge_data::KnowledgeMode;

type DocSelectHandler = Rc<dyn Fn(u64, &mut Window, &mut App) + 'static>;
type DocChangeHandler = Rc<dyn Fn(&KnowledgeDoc, &mut Window, &mut App) + 'static>;

/// Three-tier responsive Knowledge / Notes pattern featuring a searchable bilingual notebook tree,
/// optimal-measure (`680px`) reading & checklist canvas, real-time `Textarea` Markdown editing,
/// live TOC + reading stats panel (`>= 960px`), and `< 680px` left `Notes` sheet folding.
pub struct KnowledgePattern {
    model: KnowledgeModel,
    mode: KnowledgeMode,
    sidebar_open: bool,
    toc_open: bool,
    doc_fade_gen: u64,
    stage_width: Option<f32>,
    search_input: Entity<InputState>,
    editor_state: Entity<TextareaState>,
    content_scroll: ScrollHandle,
    sidebar_scroll: ScrollHandle,
    toc_scroll: ScrollHandle,
    on_select: Option<DocSelectHandler>,
    on_change: Option<DocChangeHandler>,
    _subscriptions: Vec<Subscription>,
}

impl KnowledgePattern {
    /// Legacy demo when demo-data is enabled, otherwise an empty host view.
    #[must_use]
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        #[cfg(any(feature = "demo-data", test))]
        {
            Self::demo(window, cx)
        }
        #[cfg(not(any(feature = "demo-data", test)))]
        {
            Self::with_model(KnowledgeModel::from_docs(Vec::new()), window, cx)
        }
    }

    /// Creates a demo [`KnowledgePattern`] seeded with bilingual engineering & design notes.
    #[must_use]
    #[cfg(any(feature = "demo-data", test))]
    pub fn demo(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_model(KnowledgeModel::new_seeded(), window, cx)
    }

    /// Creates a caller-driven [`KnowledgePattern`] backed by a custom [`KnowledgeModel`].
    #[must_use]
    pub fn with_model(model: KnowledgeModel, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial_md = model
            .active_doc()
            .map_or_else(String::new, |doc| doc.markdown.clone());

        let search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(model.query().to_owned())
                .placeholder("Search notes (支持中英文检索)...")
        });
        let editor_state = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Write Markdown headings (#, ##), bullets (- ), or code fences...")
                .rows(16)
                .soft_wrap(true)
                .default_value(initial_md)
        });

        let search_sub = cx.subscribe_in(&search_input, window, |this, state, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.model.set_query(state.read(cx).value().to_string());
                cx.notify();
            }
        });
        let editor_sub =
            cx.subscribe_in(&editor_state, window, |this, state, event, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let next = state.read(cx).value().to_string();
                    let changed = this
                        .model
                        .active_doc()
                        .is_some_and(|doc| doc.markdown != next);
                    this.model.update_markdown(next);
                    if changed {
                        this.emit_doc_change(window, cx);
                    }
                    cx.notify();
                }
            });

        Self {
            model,
            mode: KnowledgeMode::Read,
            sidebar_open: true,
            toc_open: true,
            doc_fade_gen: 0,
            stage_width: None,
            search_input,
            editor_state,
            content_scroll: ScrollHandle::new(),
            sidebar_scroll: ScrollHandle::new(),
            toc_scroll: ScrollHandle::new(),
            on_select: None,
            on_change: None,
            _subscriptions: vec![search_sub, editor_sub],
        }
    }

    /// Registers a callback invoked whenever the user selects a different document.
    #[must_use]
    pub fn on_select(mut self, handler: impl Fn(u64, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked whenever the active document's Markdown or checklist changes.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(&KnowledgeDoc, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Returns the active presentation mode (`Read` or `Edit`).
    #[must_use]
    pub const fn active_mode(&self) -> KnowledgeMode {
        self.mode
    }

    /// Read-only access to the underlying [`KnowledgeModel`].
    #[must_use]
    pub const fn model(&self) -> &KnowledgeModel {
        &self.model
    }

    /// Synchronize host document and search state without firing on_change.
    pub fn set_model(
        &mut self,
        model: KnowledgeModel,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let changed_document = self.model.active_doc_id() != model.active_doc_id();
        self.model = model;
        let query = self.model.query().to_owned();
        let text = self
            .model
            .active_doc()
            .map(|d| d.markdown.clone())
            .unwrap_or_default();
        if self.search_input.read(cx).value().as_str() != query {
            self.search_input
                .update(cx, |s, cx| s.set_value(query, window, cx));
        }
        if changed_document || self.editor_state.read(cx).value().as_str() != text {
            self.editor_state
                .update(cx, |s, cx| s.set_value(text, window, cx));
        }
        if changed_document {
            self.doc_fade_gen = self.doc_fade_gen.saturating_add(1);
        }
        cx.notify();
    }

    /// Mutable access to the underlying [`KnowledgeModel`].
    pub fn model_mut(&mut self) -> &mut KnowledgeModel {
        &mut self.model
    }

    pub(super) fn search_input(&self) -> &Entity<InputState> {
        &self.search_input
    }

    pub(super) fn editor_state(&self) -> &Entity<TextareaState> {
        &self.editor_state
    }

    pub(super) fn content_scroll(&self) -> &ScrollHandle {
        &self.content_scroll
    }

    pub(super) fn sidebar_scroll(&self) -> &ScrollHandle {
        &self.sidebar_scroll
    }

    pub(super) fn toc_scroll(&self) -> &ScrollHandle {
        &self.toc_scroll
    }

    pub(super) const fn sidebar_open(&self) -> bool {
        self.sidebar_open
    }

    pub(super) const fn toc_open(&self) -> bool {
        self.toc_open
    }

    pub(super) const fn doc_fade_gen(&self) -> u64 {
        self.doc_fade_gen
    }

    pub(super) fn select_doc(&mut self, doc_id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let switched = self.model.active_doc_id() != doc_id;
        if self.model.select_doc(doc_id) {
            if switched {
                self.doc_fade_gen = self.doc_fade_gen.saturating_add(1);
            }
            if let Some(doc) = self.model.active_doc() {
                let md = doc.markdown.clone();
                self.editor_state
                    .update(cx, |state, cx| state.set_value(md, window, cx));
            }
            if let Some(cb) = self.on_select.clone() {
                cb(doc_id, window, cx);
            }
            cx.notify();
        }
    }

    pub(super) fn toggle_notebook(&mut self, notebook: &str, cx: &mut Context<Self>) {
        self.model.toggle_notebook(notebook);
        cx.notify();
    }

    pub(super) fn toggle_check(
        &mut self,
        item_id: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.model.toggle_check(item_id).is_some() {
            self.emit_doc_change(window, cx);
            cx.notify();
        }
    }

    fn emit_doc_change(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let (Some(doc), Some(cb)) = (self.model.active_doc().cloned(), self.on_change.clone()) {
            cb(&doc, window, cx);
        }
    }

    pub(super) fn set_mode(
        &mut self,
        next: KnowledgeMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.mode == next {
            return;
        }
        match next {
            KnowledgeMode::Read => {
                let latest = self.editor_state.read(cx).value().to_string();
                let changed = this_markdown_changed(&self.model, &latest);
                self.model.update_markdown(latest);
                if changed {
                    self.emit_doc_change(window, cx);
                }
            }
            KnowledgeMode::Edit => {
                if let Some(doc) = self.model.active_doc() {
                    let md = doc.markdown.clone();
                    self.editor_state
                        .update(cx, |state, cx| state.set_value(md, window, cx));
                }
            }
        }
        self.mode = next;
        self.doc_fade_gen = self.doc_fade_gen.saturating_add(1);
        cx.notify();
    }

    pub(super) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_open = !self.sidebar_open;
        cx.notify();
    }

    pub(super) fn toggle_toc(&mut self, cx: &mut Context<Self>) {
        self.toc_open = !self.toc_open;
        cx.notify();
    }

    fn set_stage_width(&mut self, width: f32, cx: &mut Context<Self>) {
        self.stage_width = Some(width);
        cx.notify();
    }
}

fn this_markdown_changed(model: &KnowledgeModel, next: &str) -> bool {
    model.active_doc().is_some_and(|doc| doc.markdown != next)
}

impl Render for KnowledgePattern {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let chrome = resolve_pattern_chrome(&preset.style);
        let stage_w = effective_stage_width(self.stage_width, window);
        let tier = StageTier::from_width(stage_w);
        let narrow = is_narrow_stage(stage_w);
        let wide_aux = is_wide_aux_stage(stage_w);
        let probe = stage_width_probe(cx.entity(), tier, Self::set_stage_width);

        let sidebar_drawer = NorelDrawerReveal::new(
            "kn-notebooks-drawer",
            !narrow && self.sidebar_open,
            px(236.0),
        )
        .trailing_gap(px(chrome.panel_gap))
        .child(render_notebook_sidebar(self, &preset, &chrome, cx));

        let toolbar = render_knowledge_toolbar(self, &preset, &chrome, narrow, wide_aux, cx);
        let stage = render_document_stage(self, &preset, narrow, cx);
        let toc_drawer =
            NorelDrawerReveal::new("kn-toc-drawer", wide_aux && self.toc_open, px(228.0))
                .leading_gap(px(chrome.panel_gap))
                .child(render_toc_panel(self, &preset, &chrome, cx));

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
                    .child(toolbar)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .min_h(px(0.0))
                            .flex()
                            .child(stage)
                            .child(toc_drawer),
                    ),
            )
    }
}
