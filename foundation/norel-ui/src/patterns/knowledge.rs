//! Interactive Knowledge / Notes workspace pattern built on `norel-ui` primitives and
//! upstream `gpui-component` (`Input`, `Textarea`, `Checkbox`, `Button`, `Scrollbar`, `Sheet`).

use std::rc::Rc;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::{
    App, AppContext as _, Context, Entity, FontWeight, IntoElement, ParentElement as _, Render,
    ScrollHandle, Styled as _, Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfaceLevel;

use super::knowledge_data::{KnowledgeDoc, KnowledgeModel};
use super::knowledge_view::{
    open_notes_sheet, render_document_stage, render_notebook_sidebar, render_toc_panel,
};
use super::{
    StageTier, effective_stage_width, is_narrow_stage, is_wide_aux_stage, stage_width_probe,
};
use crate::stable_slot::NorelStableSlot;
use crate::surface::NorelSurface;
use crate::theme_bridge::{
    active_design_preset, active_surface_bg, density_control_size, rgba_to_hsla,
};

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
    /// Creates a new [`KnowledgePattern`] seeded with bilingual engineering & design notes.
    #[must_use]
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::demo(window, cx)
    }

    /// Creates a demo [`KnowledgePattern`] seeded with bilingual engineering & design notes.
    #[must_use]
    pub fn demo(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_model(KnowledgeModel::new_seeded(), window, cx)
    }

    /// Creates a caller-driven [`KnowledgePattern`] backed by a custom [`KnowledgeModel`].
    #[must_use]
    pub fn with_model(model: KnowledgeModel, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial_md = model
            .active_doc()
            .map_or_else(String::new, |doc| doc.markdown.clone());

        let search_input = cx
            .new(|cx| InputState::new(window, cx).placeholder("Search notes (支持中英文检索)..."));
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

    pub(super) fn select_doc(&mut self, doc_id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if self.model.select_doc(doc_id) {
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

    fn toggle_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = self.mode.toggle();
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
        cx.notify();
    }

    fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_open = !self.sidebar_open;
        cx.notify();
    }

    fn toggle_toc(&mut self, cx: &mut Context<Self>) {
        self.toc_open = !self.toc_open;
        cx.notify();
    }

    fn set_stage_width(&mut self, width: f32, cx: &mut Context<Self>) {
        self.stage_width = Some(width);
        cx.notify();
    }

    fn render_toolbar(
        &self,
        preset: &DesignPreset,
        narrow: bool,
        wide_aux: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let colors = &preset.style.colors;
        let ctrl_size = density_control_size(preset.style.density);
        let (notebook, title) = self
            .model
            .active_doc()
            .map_or(("Notes".to_string(), "Untitled".to_string()), |d| {
                (d.notebook.clone(), d.title.clone())
            });

        let left_btn = if narrow {
            Button::new("know-open-notes-sheet")
                .with_size(ctrl_size)
                .outline()
                .icon(IconName::BookOpen)
                .label("Notes")
                .on_click(cx.listener(|_, _, window, cx| {
                    let entity = cx.entity();
                    open_notes_sheet(entity, window, cx);
                }))
        } else {
            let icon = if self.sidebar_open {
                IconName::PanelLeftClose
            } else {
                IconName::PanelLeftOpen
            };
            Button::new("know-toggle-sidebar")
                .with_size(ctrl_size)
                .ghost()
                .icon(icon)
                .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)))
        };

        NorelSurface::new(SurfaceLevel::Low)
            .rounded_none()
            .w_full()
            .px(px(12.0))
            .py(px(8.0))
            .border_b_1()
            .border_color(rgba_to_hsla(colors.outline_variant))
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .min_w(px(0.0))
                    .child(left_btn)
                    .when(!narrow, |this| {
                        this.child(
                            div()
                                .text_size(px(11.5))
                                .text_color(rgba_to_hsla(colors.on_surface_muted))
                                .whitespace_nowrap()
                                .child(notebook),
                        )
                        .child(
                            Icon::new(IconName::ChevronRight)
                                .xsmall()
                                .text_color(rgba_to_hsla(colors.on_surface_muted)),
                        )
                    })
                    .child(
                        div()
                            .min_w(px(0.0))
                            .text_size(px(preset.style.typography.body_px))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba_to_hsla(colors.on_surface))
                            .child(title),
                    ),
            )
            .child(self.render_toolbar_actions(preset, wide_aux, cx))
    }

    fn render_toolbar_actions(
        &self,
        preset: &DesignPreset,
        wide_aux: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let colors = &preset.style.colors;
        let ctrl_size = density_control_size(preset.style.density);
        let is_edit = self.mode == KnowledgeMode::Edit;
        let mode_btn = Button::new("know-mode-toggle")
            .with_size(ctrl_size)
            .when(is_edit, |b| b.primary())
            .when(!is_edit, |b| b.outline())
            .icon(if is_edit {
                IconName::Eye
            } else {
                IconName::Replace
            })
            .child(NorelStableSlot::label(
                if is_edit { "Read" } else { "Edit" },
                KnowledgeMode::ALL_LABELS,
            ))
            .on_click(cx.listener(|this, _, window, cx| this.toggle_mode(window, cx)));

        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.0))
            .child(
                NorelStableSlot::label(self.mode.label(), KnowledgeMode::ALL_LABELS)
                    .center()
                    .px(px(8.0))
                    .py(px(2.0))
                    .rounded(px(preset.style.radius.sm))
                    .bg(rgba_to_hsla(colors.secondary_container))
                    .text_color(rgba_to_hsla(colors.on_secondary_container))
                    .text_size(px(11.0))
                    .font_weight(FontWeight::MEDIUM),
            )
            .child(mode_btn)
            .when(wide_aux, |this| {
                let toc_icon = if self.toc_open {
                    IconName::PanelRightClose
                } else {
                    IconName::PanelRightOpen
                };
                this.child(
                    Button::new("know-toggle-toc")
                        .with_size(ctrl_size)
                        .ghost()
                        .icon(toc_icon)
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_toc(cx))),
                )
            })
    }
}

fn this_markdown_changed(model: &KnowledgeModel, next: &str) -> bool {
    model.active_doc().is_some_and(|doc| doc.markdown != next)
}

impl Render for KnowledgePattern {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let stage_w = effective_stage_width(self.stage_width, window);
        let tier = StageTier::from_width(stage_w);
        let narrow = is_narrow_stage(stage_w);
        let wide_aux = is_wide_aux_stage(stage_w);
        let probe = stage_width_probe(cx.entity(), tier, Self::set_stage_width);

        let sidebar =
            (!narrow && self.sidebar_open).then(|| render_notebook_sidebar(self, &preset, cx));
        let toolbar = self.render_toolbar(&preset, narrow, wide_aux, cx);
        let stage = render_document_stage(self, &preset, narrow, cx);
        let toc = (wide_aux && self.toc_open).then(|| render_toc_panel(self, &preset, cx));

        div()
            .relative()
            .size_full()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .flex()
            .overflow_hidden()
            .bg(rgba_to_hsla(active_surface_bg(SurfaceLevel::Canvas, cx)))
            .child(probe)
            .when_some(sidebar, |this, pane| this.child(pane))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .min_h(px(0.0))
                    .flex()
                    .flex_col()
                    .child(toolbar)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .min_h(px(0.0))
                            .flex()
                            .child(stage)
                            .when_some(toc, |this, pane| this.child(pane)),
                    ),
            )
    }
}
