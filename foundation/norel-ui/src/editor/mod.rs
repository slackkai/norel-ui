//! Host-owned source editing. Keep one entity per document to retain history and selection.
mod feedback;
mod fold;
mod folding;
mod highlight;
mod language;
mod lexer;
mod lines;
pub(crate) mod palette;
mod search;
#[cfg(test)]
mod tests;
mod toolbar;
mod view;
mod wheel;

pub use gpui_kit::component::input::{
    EditorState as CodeEditorState, Rope as CodeSnapshot, TabSize,
};
use gpui_kit::component::input::{InputEvent, Position, Redo, RopeExt as _, Undo};
use gpui_kit::{
    App, AppContext as _, Context, Entity, EntityInputHandler as _, EventEmitter, FocusHandle,
    Focusable, SharedString, Subscription, Window,
};
pub(crate) use highlight::code_styles;
pub use language::CodeLanguage;
pub use lines::LineCommand;
use std::ops::Range;

#[derive(Clone, Debug)]
pub enum CodeEditorEvent {
    /// Includes native typing, undo/redo, paste, search replacements and line commands.
    Changed,
    /// No disk access. Acknowledge the snapshot only after persistence succeeds.
    SaveRequested(CodeSnapshot),
    Focus,
    Blur,
}

pub struct NorelCodeEditor {
    input: Entity<CodeEditorState>,
    saved: CodeSnapshot,
    edit_gen: u64,
    clean_gen: Option<u64>,
    modified: bool,
    language: CodeLanguage,
    wrap: bool,
    status: bool,
    label: Option<SharedString>,
    numbers: bool,
    framed: bool,
    zoom: u16,
    tab: TabSize,
    wheel: wheel::Wheel,
    search: Entity<search::Panel>,
    _events: Subscription,
    caret: Entity<view::CaretLabel>,
    _selection: Subscription,
    feedback: feedback::Feedback,
}

impl EventEmitter<CodeEditorEvent> for NorelCodeEditor {}
impl Focusable for NorelCodeEditor {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl NorelCodeEditor {
    pub fn new(
        source: impl Into<SharedString>,
        language: CodeLanguage,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| {
            let mut state = CodeEditorState::new(w, cx)
                .language(language.name())
                .line_number(true)
                .indent_guides(true)
                .tab_size(default_tab(language))
                .soft_wrap(false)
                .cursor_surrounding_lines(Some(2))
                .active_line_only_when_focused(true)
                .folding(true)
                .smart_indent(true)
                .auto_close(true)
                .searchable(false)
                .replaceable(true)
                .default_value(source);
            folding::install(&mut state, cx);
            state.set_highlighter_factory(highlight::factory(), cx);
            state
        });
        let saved = input.read(cx).text().clone();
        let search = search::Panel::new(&input, cx);
        let events = cx.subscribe(&input, |this: &mut Self, _, event, cx| {
            let event = match event {
                InputEvent::Change => {
                    this.wheel.cancel();
                    this.edit_gen = this.edit_gen.wrapping_add(1);
                    this.modified = this.is_dirty(cx);
                    if !this.modified {
                        this.clean_gen = Some(this.edit_gen);
                    }
                    CodeEditorEvent::Changed
                }
                InputEvent::Focus => CodeEditorEvent::Focus,
                InputEvent::Blur => {
                    this.wheel.cancel();
                    CodeEditorEvent::Blur
                }
                InputEvent::PressEnter { .. } => return,
            };
            cx.emit(event);
            cx.notify();
        });
        let caret = cx.new(|_| view::CaretLabel(input.clone()));
        let feedback = feedback::Feedback::new(&input, cx);
        let mut old = (0, 0..0);
        let selection = cx.observe(&input, move |this, state, cx| {
            let state = state.read(cx);
            if let Some(pos) = folding::visible_caret(state) {
                this.input
                    .update(cx, |s, cx| s.set_selected_range(pos..pos, cx));
                return;
            }
            let current = (state.cursor(), state.selected_range());
            let moved = old != current;
            this.feedback.update(&this.input, moved, cx);
            if moved {
                this.wheel.cancel();
                old = current;
                if this.status {
                    this.caret.update(cx, |_, cx| cx.notify());
                }
            }
        });
        Self {
            input,
            saved,
            edit_gen: 0,
            clean_gen: Some(0),
            modified: false,
            language,
            wrap: false,
            status: true,
            label: None,
            numbers: true,
            framed: true,
            zoom: 100,
            tab: default_tab(language),
            wheel: wheel::Wheel::default(),
            search,
            _events: events,
            caret,
            _selection: selection,
            feedback,
        }
    }

    #[must_use]
    pub fn status_bar(mut self, enabled: bool) -> Self {
        self.status = enabled;
        self
    }

    /// Optional short context shown beside the caret position, e.g. the current branch.
    #[must_use]
    pub fn status_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Remove the outer border when embedding in a tab group or dock.
    #[must_use]
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// Text zoom percentage. The surrounding toolbars and status bar remain at UI scale.
    pub fn zoom_percent(&self) -> u16 {
        self.zoom
    }

    pub fn set_zoom_percent(&mut self, percent: u16, cx: &mut Context<Self>) {
        let zoom = percent.clamp(75, 200);
        if self.zoom != zoom {
            self.wheel.cancel();
            if !self.wrap {
                // Preserve the topmost logical row including its fractional offset,
                // using self.zoom so rapid steps before layout telescope cleanly.
                let base = crate::active_design_preset(cx).style.typography.mono_px;
                let (_, prev_line) = view::text_metrics(base, self.zoom);
                let (_, next_line) = view::text_metrics(base, zoom);
                self.input.update(cx, |s, cx| {
                    if s.line_height().is_some() && prev_line > 0. {
                        let y = s.scroll_y_f64();
                        if y < 0. {
                            s.set_scroll_y_f64(y * f64::from(next_line) / f64::from(prev_line), cx);
                        }
                    }
                });
            }
            self.zoom = zoom;
            cx.notify();
        }
    }

    fn adjust_zoom(&mut self, steps: i16, cx: &mut Context<Self>) {
        self.set_zoom_percent(self.zoom.saturating_add_signed(steps * 10), cx);
    }

    /// Escape hatch for search, completions and decorations provided by GPUI.
    pub fn state(&self) -> &Entity<CodeEditorState> {
        &self.input
    }

    pub fn language(&self) -> CodeLanguage {
        self.language
    }
    pub fn soft_wrap(&self) -> bool {
        self.wrap
    }
    pub fn line_numbers(&self) -> bool {
        self.numbers
    }
    pub fn read_only(&self, cx: &App) -> bool {
        !self.input.read(cx).is_editable()
    }
    pub fn text(&self, cx: &App) -> String {
        self.input.read(cx).text().to_string()
    }
    pub fn snapshot(&self, cx: &App) -> CodeSnapshot {
        self.input.read(cx).text().clone()
    }

    /// Cached dirty indicator for tabs. Updated when the edit notification is delivered.
    pub fn modified(&self) -> bool {
        self.modified
    }

    pub fn is_dirty(&self, cx: &App) -> bool {
        if self.clean_gen == Some(self.edit_gen) {
            return false;
        }
        let state = self.input.read(cx);
        lines::differs(state.text(), &self.saved, state.cursor())
    }

    /// Loading another document resets undo history, selection, search and the saved baseline.
    pub fn load(
        &mut self,
        source: impl Into<SharedString>,
        language: CodeLanguage,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.wheel.cancel();
        self.feedback.clear(cx);
        self.search.update(cx, |panel, cx| panel.reset(cx));
        self.tab = default_tab(language);
        self.input.update(cx, |state, cx| {
            state.unfold_all(cx);
            state.set_search_query("", true, cx);
            state.close_search(cx);
            state.set_value(source.into(), w, cx);
            state.set_tab_size(self.tab, cx);
        });
        self.set_language(language, cx);
        self.saved = self.snapshot(cx);
        self.clean_gen = Some(self.edit_gen);
        self.modified = false;
        cx.notify();
    }

    /// Change the syntax and editing rules without discarding history, text or the tab setting.
    pub fn set_language(&mut self, language: CodeLanguage, cx: &mut Context<Self>) {
        if language == self.language {
            return;
        }
        self.language = language;
        self.input.update(cx, |state, cx| {
            state.unfold_all(cx);
            state.apply_highlighter_fold_candidates(Vec::new(), cx);
            state.set_highlighter(language.name(), cx);
        });
        cx.notify();
    }

    pub fn set_tab_size(&mut self, mut tab: TabSize, cx: &mut Context<Self>) {
        tab.tab_size = tab.tab_size.clamp(1, 16);
        self.tab = tab;
        cx.notify();
        self.input
            .update(cx, |state, cx| state.set_tab_size(tab, cx));
    }

    pub fn set_read_only(&mut self, value: bool, cx: &mut Context<Self>) {
        self.input
            .update(cx, |state, cx| state.set_readonly(value, cx));
        cx.notify();
    }

    pub fn set_soft_wrap(&mut self, wrap: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.wheel.cancel();
        self.wrap = wrap;
        self.input
            .update(cx, |state, cx| state.set_soft_wrap(wrap, w, cx));
        cx.notify();
    }

    pub fn set_line_numbers(&mut self, visible: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.wheel.cancel();
        self.numbers = visible;
        self.input
            .update(cx, |state, cx| state.set_line_number(visible, w, cx));
        cx.notify();
    }

    pub fn request_save(&self, cx: &mut Context<Self>) {
        if self.can_edit(cx) {
            cx.emit(CodeEditorEvent::SaveRequested(self.snapshot(cx)));
        }
    }

    /// Retain the submitted snapshot, so edits made during an async save remain dirty.
    pub fn mark_saved(&mut self, snapshot: CodeSnapshot, cx: &mut Context<Self>) {
        self.saved = snapshot;
        self.clean_gen = None;
        self.modified = self.is_dirty(cx);
        if !self.modified {
            self.clean_gen = Some(self.edit_gen);
        }
        cx.notify();
    }

    /// Dispatch to this mounted buffer even if focus is temporarily on a toolbar button.
    pub fn undo(&self, w: &mut Window, cx: &mut Context<Self>) {
        if self.can_edit(cx) {
            self.focus_handle(cx).dispatch_action(&Undo, w, cx);
        }
    }

    pub fn redo(&self, w: &mut Window, cx: &mut Context<Self>) {
        if self.can_edit(cx) {
            self.focus_handle(cx).dispatch_action(&Redo, w, cx);
        }
    }

    /// Focus the editor and reveal a zero-based line and Unicode scalar column.
    /// Columns stop before the entire line terminator, including CRLF.
    pub fn go_to(&self, line: u32, column: u32, w: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |state, cx| {
            let doc = state.text();
            let row = (line as usize).min(doc.lines_len().saturating_sub(1));
            let line = row as u32;
            let limit = lines::line_columns(doc, row);
            let column = column.min(limit as u32);
            if !state.display_map().folded_ranges().is_empty() {
                state.unfold_at(Position::new(line, 0), cx);
            }
            state.set_cursor_position(Position::new(line, column), w, cx)
        });
    }

    /// The active selection, in UTF-8 bytes.
    pub fn selection(&self, cx: &App) -> Range<usize> {
        self.input.read(cx).selected_range()
    }

    pub fn select(&self, range: Range<usize>, cx: &mut Context<Self>) {
        self.input.update(cx, |state, cx| {
            folding::reveal(state, range.start, cx);
            folding::reveal(state, range.end, cx);
            state.set_selected_range(range, cx);
        });
    }

    fn can_edit(&self, cx: &App) -> bool {
        let state = self.input.read(cx);
        state.is_editable() && !state.is_composing()
    }

    pub fn replace_selection(
        &self,
        text: impl Into<SharedString>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.can_edit(cx) {
            return false;
        }
        self.input
            .update(cx, |state, cx| state.replace(text, w, cx));
        true
    }

    /// Applies to the primary selection. Each command creates one native undo step.
    pub fn edit_lines(&self, command: LineCommand, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.can_edit(cx) {
            return false;
        }
        self.input.update(cx, |state, cx| {
            let Some(change) = lines::splice(
                state.text(),
                state.selected_range(),
                command,
                self.language.line_comment(),
            ) else {
                return false;
            };
            let reversed = state.is_selection_reversed();
            // This is the public input transaction that takes both a replacement
            // range and its resulting selection. Never preselect the touched lines:
            // that would overwrite the selection saved for undo. Commit immediately.
            let doc = state.text();
            let (change, selected) = change.for_history(doc);
            let range = doc.offset_to_offset_utf16(change.range.start)
                ..doc.offset_to_offset_utf16(change.range.end);
            state.replace_and_mark_text_in_range(Some(range), &change.text, Some(selected), w, cx);
            state.unmark_text(w, cx);
            let search = state.search_session();
            if search.is_active() {
                state.set_search_query(search.query.clone(), search.case_insensitive, cx);
            }
            state.set_selected_range_with_direction(change.selection, reversed, cx);
            true
        })
    }
}

fn default_tab(language: CodeLanguage) -> TabSize {
    let tab_size = match language {
        CodeLanguage::Json | CodeLanguage::TypeScript | CodeLanguage::JavaScript => 2,
        _ => 4,
    };
    TabSize {
        tab_size,
        hard_tabs: false,
    }
}
