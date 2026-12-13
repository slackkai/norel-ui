use super::{CodeEditorState, NorelCodeEditor};
use crate::{active_design_preset, rgba_to_hsla as hs};
use gpui_kit::component::input::{Position, RopeExt};
use gpui_kit::{
    App, Context, IntoElement, ParentElement as _, RenderOnce, Styled as _, WeakEntity, Window,
    div, px,
};
use std::rc::Rc;

#[derive(IntoElement)]
struct Summary {
    row: usize,
    input: WeakEntity<CodeEditorState>,
}

impl RenderOnce for Summary {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let st = active_design_preset(cx).style;
        let c = &st.colors;
        let hidden = self
            .input
            .upgrade()
            .and_then(|input| {
                let ranges = input.read(cx).display_map().folded_ranges();
                let i = ranges
                    .binary_search_by_key(&self.row, |r| r.start_line)
                    .ok()?;
                Some(ranges[i].end_line.saturating_sub(self.row + 1))
            })
            .unwrap_or(0);
        let unit = if hidden == 1 { "line" } else { "lines" };
        div()
            .ml(px(7.))
            .px(px(6.))
            .rounded(px(st.radius.sm.min(4.)))
            .bg(hs(c
                .surfaces
                .surface_container_lowest
                .blend(c.primary, 0.18)))
            .text_color(hs(c.on_surface))
            .text_size(px(st.typography.caption_px.max(11.)))
            .child(format!("⋯  {hidden} {unit}"))
    }
}

pub(super) fn install(state: &mut CodeEditorState, cx: &mut Context<CodeEditorState>) {
    let input = cx.weak_entity();
    state.set_fold_placeholder_renderer(
        Some(Rc::new(move |row| {
            Summary {
                row,
                input: input.clone(),
            }
            .into_any_element()
        })),
        cx,
    );
}

/// Keep a collapsed insertion point out of hidden text, including after a gutter click.
/// Preserves non-empty selections (e.g. Ctrl+A across a folded block ending at EOF).
pub(super) fn visible_caret(s: &CodeEditorState) -> Option<usize> {
    let folds = s.display_map().folded_ranges();
    if folds.is_empty() || s.is_composing() || !s.selected_range().is_empty() {
        return None;
    }
    let row = s.text().offset_to_point(s.cursor()).row;
    if !s.display_map().is_buffer_line_hidden(row) {
        return None;
    }
    let header = folds
        .iter()
        .take_while(|r| r.start_line < row)
        .find(|r| r.end_line > row)?
        .start_line;
    let end = s.text().line_end_offset(header);
    Some(end - usize::from(end > 0 && s.text().get_byte(end - 1) == Some(b'\r')))
}

pub(super) fn reveal(s: &mut CodeEditorState, offset: usize, cx: &mut Context<CodeEditorState>) {
    if !s.display_map().folded_ranges().is_empty() {
        let row = s.text().offset_to_point(offset.min(s.text().len())).row;
        s.unfold_at(Position::new(row as u32, 0), cx);
    }
}

impl NorelCodeEditor {
    /// Fold or unfold a block by its zero-based header row.
    pub fn set_folded(&mut self, row: usize, folded: bool, cx: &mut Context<Self>) -> bool {
        self.wheel.cancel();
        self.input.update(cx, |s, cx| {
            !s.is_composing() && s.set_folded(row, folded, cx)
        })
    }

    /// The innermost block at the caret, preferring a header on the current row.
    pub fn fold_at_cursor(&mut self, folded: bool, cx: &mut Context<Self>) -> bool {
        let s = self.input.read(cx);
        let row = s.text().offset_to_point(s.cursor()).row;
        let ranges = if folded {
            s.fold_candidates()
        } else {
            s.display_map().folded_ranges()
        };
        let end = ranges.partition_point(|r| r.start_line <= row);
        let map = s.display_map();
        let header = ranges[..end]
            .iter()
            .rev()
            .find(|r| row < r.end_line && (!folded || !map.is_folded_at(r.start_line)))
            .map(|r| r.start_line);
        header.is_some_and(|row| self.set_folded(row, folded, cx))
    }

    pub fn fold_all(&mut self, cx: &mut Context<Self>) {
        self.wheel.cancel();
        self.input.update(cx, |s, cx| {
            if !s.is_composing() {
                s.fold_all(cx);
            }
        });
    }

    pub fn unfold_all(&mut self, cx: &mut Context<Self>) {
        self.wheel.cancel();
        self.input.update(cx, |s, cx| s.unfold_all(cx));
    }
}
