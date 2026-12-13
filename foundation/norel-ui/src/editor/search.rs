//! The panel owns only UI state. GPUI owns matching, byte offsets, replacement and undo.
mod view;

use super::{CodeEditorState, NorelCodeEditor, folding};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{
    App, AppContext as _, Context, Entity, Focusable as _, KeyDownEvent, Subscription, Task, Window,
};

struct Fields {
    query: Entity<InputState>,
    replacement: Entity<InputState>,
    _change: Subscription,
}

pub(super) struct Panel {
    input: Entity<CodeEditorState>,
    fields: Option<Fields>,
    open: bool,
    replace: bool,
    focus: bool,
    pub(super) framed: bool,
    pending: Option<Task<()>>,
    _sync: Subscription,
}

fn seed(selected: &str, previous: &str) -> String {
    if selected.is_empty() || selected.contains(['\n', '\r']) || selected.len() > 256 {
        previous.to_owned()
    } else {
        selected.to_owned()
    }
}

fn reveal_current(s: &mut CodeEditorState, cx: &mut Context<CodeEditorState>) {
    let m = &s.search_session().matcher;
    let Some(range) = m.matched_ranges().get(m.current_match_index()).cloned() else {
        return;
    };
    folding::reveal(s, range.start, cx);
    folding::reveal(s, range.end, cx);
    // Keep a collapsed caret while search owns the highlight so GPUI does not
    // triple-stack selection alpha on top of the active search match fill.
    s.set_selected_range(range.end..range.end, cx);
}

impl Panel {
    pub(super) fn new(input: &Entity<CodeEditorState>, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let mut previous = None;
            let sync = cx.observe(input, move |this: &mut Self, input, cx| {
                if !this.open {
                    return;
                }
                let state = input.read(cx);
                let m = &state.search_session().matcher;
                let now = (m.len(), m.current(), state.is_replaceable());
                if previous != Some(now) {
                    this.replace &= now.2;
                    previous = Some(now);
                    cx.notify();
                }
            });
            Self {
                input: input.clone(),
                fields: None,
                open: false,
                replace: false,
                focus: false,
                framed: true,
                pending: None,
                _sync: sync,
            }
        })
    }

    pub(super) fn composing(&self, cx: &App) -> bool {
        self.input.read(cx).is_composing()
            || self.fields.as_ref().is_some_and(|f| {
                f.query.read(cx).is_composing() || f.replacement.read(cx).is_composing()
            })
    }

    fn show(&mut self, replace: bool, cx: &mut Context<Self>) {
        if self.composing(cx) {
            return;
        }
        self.flush(cx);
        let s = self.input.read(cx);
        let selected = if s.selected_range().len() <= 256 && !self.open {
            s.selected_text().to_string()
        } else {
            String::new()
        };
        let query = seed(&selected, &s.search_session().query);
        let insensitive = s.search_session().case_insensitive;
        self.open = true;
        self.replace = replace && s.is_replaceable();
        self.focus = true;
        self.update_query(query, insensitive, cx);
    }

    fn query_changed(&mut self, cx: &mut Context<Self>) {
        let Some(fields) = &self.fields else {
            return;
        };
        self.pending = None;
        let query = fields.query.read(cx).value();
        let s = self.input.read(cx);
        if query.is_empty() || s.text().len() < 256 * 1024 {
            self.update_query(query.to_string(), s.search_session().case_insensitive, cx);
        } else {
            // The native matcher scans the full buffer. Coalesce bursts in large files.
            let delay = cx
                .background_executor()
                .timer(std::time::Duration::from_millis(80));
            self.pending = Some(cx.spawn(async move |this, cx| {
                delay.await;
                let _ = this.update(cx, |panel, cx| panel.flush(cx));
            }));
            cx.notify();
        }
    }

    fn flush(&mut self, cx: &mut Context<Self>) {
        if self.pending.take().is_none() || self.composing(cx) {
            return;
        }
        if let Some(f) = &self.fields {
            let value = f.query.read(cx).value().to_string();
            let insensitive = self.input.read(cx).search_session().case_insensitive;
            self.update_query(value, insensitive, cx);
        }
    }

    fn update_query(&mut self, query: String, insensitive: bool, cx: &mut Context<Self>) {
        self.input.update(cx, |s, cx| {
            let prev_selection = s.selected_range();
            let old = s.search_session();
            let owned = old.is_active()
                && old
                    .matcher
                    .matched_ranges()
                    .get(old.matcher.current_match_index())
                    == Some(&prev_selection);
            s.set_search_query(query, insensitive, cx);
            if !prev_selection.is_empty() {
                let m = &s.search_session().matcher;
                let total = m.len();
                if total > 1
                    && let Some(target) =
                        m.matched_ranges().iter().position(|r| *r == prev_selection)
                {
                    let cur = m.current_match_index();
                    let fwd = (target + total - cur) % total;
                    let bwd = (cur + total - target) % total;
                    if fwd.min(bwd) <= 256 {
                        if fwd <= bwd {
                            for _ in 0..fwd {
                                s.next_search_match(cx);
                            }
                        } else {
                            for _ in 0..bwd {
                                s.previous_search_match(cx);
                            }
                        }
                    }
                }
            }
            if owned && s.search_session().matcher.is_empty() {
                // No result: do not leave a selection that looks like a match.
                let at = s.selected_range().start;
                s.set_selected_range(at..at, cx);
            } else {
                reveal_current(s, cx);
            }
        });
        cx.notify();
    }

    fn step(&mut self, back: bool, cx: &mut Context<Self>) {
        if !self.open || self.composing(cx) {
            return;
        }
        if self.pending.is_some() {
            self.flush(cx);
            return;
        }
        self.input.update(cx, |s, cx| {
            if back {
                s.previous_search_match(cx);
            } else {
                s.next_search_match(cx);
            }
            reveal_current(s, cx);
        });
        cx.notify();
    }

    fn substitute(&mut self, all: bool, w: &mut Window, cx: &mut Context<Self>) {
        if !self.open || !self.replace || self.composing(cx) {
            return;
        }
        self.flush(cx);
        let Some(fields) = &self.fields else { return };
        let query = fields.query.read(cx).value();
        let replacement = fields.replacement.read(cx).value();
        self.input.update(cx, |s, cx| {
            if !s.is_replaceable() || query.is_empty() || s.search_session().query != query.as_ref()
            {
                return;
            }
            if all {
                s.replace_all_search_matches(&replacement, w, cx);
            } else {
                s.replace_current_search_match(&replacement, w, cx);
            }
            reveal_current(s, cx);
        });
        fields.replacement.update(cx, |s, cx| s.focus(w, cx));
        cx.notify();
    }

    pub(super) fn reset(&mut self, cx: &mut Context<Self>) {
        self.pending = None;
        self.fields = None;
        self.focus = false;
        self.open = false;
        self.replace = false;
        cx.notify();
    }

    fn close(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.pending = None;
        self.open = false;
        self.focus = false;
        self.input.update(cx, |s, cx| {
            let current = {
                let m = &s.search_session().matcher;
                m.matched_ranges().get(m.current_match_index()).cloned()
            };
            s.close_search(cx);
            if let Some(range) = current {
                s.set_selected_range(range, cx);
            }
            s.focus(w, cx);
        });
        cx.notify();
    }

    fn prepare(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let fields = self.fields.get_or_insert_with(|| {
            let query = cx.new(|cx| InputState::new(w, cx).placeholder("Find"));
            let replacement = cx.new(|cx| InputState::new(w, cx).placeholder("Replace"));
            let change = cx.subscribe(&query, |this: &mut Self, field, event: &InputEvent, cx| {
                if this.open
                    && matches!(event, InputEvent::Change)
                    && !field.read(cx).is_composing()
                {
                    this.query_changed(cx);
                }
            });
            Fields {
                query,
                replacement,
                _change: change,
            }
        });
        if self.focus || (!self.replace && fields.replacement.focus_handle(cx).is_focused(w)) {
            self.focus = false;
            let query = self.input.read(cx).search_session().query.clone();
            let target = if self.replace && !query.is_empty() {
                &fields.replacement
            } else {
                &fields.query
            };
            if fields.query.read(cx).value() != query {
                fields.query.update(cx, |s, cx| s.set_value(query, w, cx));
            }
            target.update(cx, |s, cx| {
                s.focus(w, cx);
                s.select_all(w, cx);
            });
        }
    }

    fn tab(&self, reverse: bool, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.replace {
            return false;
        }
        let Some(fields) = &self.fields else {
            return false;
        };
        if !reverse && fields.query.focus_handle(cx).is_focused(w) {
            w.focus(&fields.replacement.focus_handle(cx), cx);
            true
        } else if reverse && fields.replacement.focus_handle(cx).is_focused(w) {
            w.focus(&fields.query.focus_handle(cx), cx);
            true
        } else {
            false
        }
    }
}

impl NorelCodeEditor {
    /// Open the retained search panel. Read-only buffers always open in Find mode.
    pub fn find(&self, replace: bool, cx: &mut Context<Self>) {
        self.search.update(cx, |p, cx| p.show(replace, cx));
    }

    pub fn find_open(&self, cx: &App) -> bool {
        self.search.read(cx).open
    }

    pub fn close_find(&self, w: &mut Window, cx: &mut Context<Self>) {
        if self.find_open(cx) {
            self.search.update(cx, |p, cx| p.close(w, cx));
        }
    }

    pub(super) fn search_key(
        &mut self,
        event: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.wheel.cancel();
        let key = &event.keystroke;
        let m = key.modifiers;
        if m.alt || self.search.read(cx).composing(cx) {
            return;
        }
        match (m.control || m.platform, key.key.as_str()) {
            (true, "f" | "h") if !m.shift => self.find(key.key == "h", cx),
            (false, "f3") => self.search.update(cx, |p, cx| {
                if p.open {
                    p.step(m.shift, cx);
                } else {
                    p.show(false, cx);
                }
            }),
            (false, "escape") if self.find_open(cx) => self.close_find(w, cx),
            _ => return,
        }
        cx.stop_propagation();
    }
}

#[cfg(test)]
mod tests {
    use super::seed;

    #[test]
    fn query_seed_resumes_for_large_or_multiline_selections() {
        assert_eq!(seed("标题", "old"), "标题");
        for term in ["", "a\rb", "a\nb", &"界".repeat(90)] {
            assert_eq!(seed(term, "last"), "last");
        }
    }
}
