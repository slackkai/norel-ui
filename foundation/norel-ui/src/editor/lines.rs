//! Compute a single undoable splice for a complete set of touched lines.
use gpui_kit::component::input::{Rope, RopeExt};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineCommand {
    ToggleComment,
    Duplicate,
    Delete,
    MoveUp,
    MoveDown,
}

#[derive(Debug)]
pub(super) struct Splice {
    pub range: Range<usize>,
    pub text: String,
    pub selection: Range<usize>,
}

fn body_end(doc: &Rope, row: usize) -> usize {
    let line = doc.slice_line(row);
    let n = line.len();
    let cr = row + 1 < doc.lines_len()
        && n > 0
        && line.is_char_boundary(n - 1)
        && line.char(n - 1) == '\r';
    doc.line_start_offset(row) + n - usize::from(cr)
}

// The input handler takes a selection relative to the inserted text. A duplicate
// or a whole-line selection can reach into the unchanged suffix. Include only
// that prefix of the suffix so both endpoints fit in the same undo step.
impl Splice {
    pub(super) fn for_history(mut self, doc: &Rope) -> (Self, Range<usize>) {
        let start = self.selection.start - self.range.start;
        let end = self.selection.end - self.range.start;
        if end > self.text.len() {
            let from = self.range.end;
            self.range.end += end - self.text.len();
            self.text
                .push_str(&doc.slice(from..self.range.end).to_string());
        }
        let a = self.text[..start].encode_utf16().count();
        let b = a + self.text[start..end].encode_utf16().count();
        (self, a..b)
    }
}

pub(super) fn line_columns(doc: &Rope, row: usize) -> usize {
    let line = doc.slice_line(row);
    let end = body_end(doc, row) - doc.line_start_offset(row);
    line.len_chars() - (line.len() - end)
}

// Equal-length overwrites near EOF should not walk the whole saved prefix.
// A local difference proves a change. Only full equality proves a clean buffer.
pub(super) fn differs(doc: &Rope, saved: &Rope, caret: usize) -> bool {
    if doc.len() != saved.len() {
        return true;
    }
    let caret = caret.min(doc.len());
    let mut start = caret.saturating_sub(64);
    let mut end = caret.saturating_add(64).min(doc.len());
    while start > 0 && !doc.is_char_boundary(start) {
        start -= 1;
    }
    while end < doc.len() && !doc.is_char_boundary(end) {
        end += 1;
    }
    !saved.is_char_boundary(start)
        || !saved.is_char_boundary(end)
        || doc.slice(start..end) != saved.slice(start..end)
        || doc != saved
}

pub(super) fn splice(
    doc: &Rope,
    selected: Range<usize>,
    command: LineCommand,
    prefix: Option<&str>,
) -> Option<Splice> {
    let first = doc.offset_to_point(selected.start).row;
    let head = doc.offset_to_point(selected.end);
    // A selection ending at column zero excludes that final row.
    let last = head.row - usize::from(head.column == 0 && first < head.row);
    let start = doc.line_start_offset(first);
    let end = body_end(doc, last);
    let next = doc.line_start_offset(last + 1);
    let body = || doc.slice(start..end).to_string();
    let mut range = start..end;
    let mut target = start;
    let text = match command {
        LineCommand::ToggleComment => return comments(range, &body(), selected, prefix?),
        LineCommand::Duplicate => {
            let eol = if end < next {
                doc.slice(end..next).to_string()
            } else if first > 0 {
                doc.slice(body_end(doc, first - 1)..start).to_string()
            } else if body_end(doc, first) < doc.line_start_offset(first + 1) {
                doc.slice(body_end(doc, first)..doc.line_start_offset(first + 1))
                    .to_string()
            } else {
                "\n".to_owned()
            };
            range.end = start;
            let copy = body() + &eol;
            target += copy.len();
            copy
        }
        LineCommand::Delete => {
            if next > end {
                range.end = next;
            } else if first > 0 {
                range.start = body_end(doc, first - 1);
            }
            if range.is_empty() {
                return None;
            }
            let caret = range.start;
            return Some(Splice {
                range,
                text: String::new(),
                selection: caret..caret,
            });
        }
        LineCommand::MoveUp => {
            let prev = first.checked_sub(1)?;
            target = doc.line_start_offset(prev);
            range.start = target;
            let split = body_end(doc, prev);
            format!(
                "{}{}{}",
                body(),
                doc.slice(split..start),
                doc.slice(target..split)
            )
        }
        LineCommand::MoveDown => {
            if last + 1 >= doc.lines_len() {
                return None;
            }
            range.end = body_end(doc, last + 1);
            target += range.end - end;
            format!(
                "{}{}{}",
                doc.slice(next..range.end),
                doc.slice(end..next),
                body()
            )
        }
    };
    let total = doc.len() - range.len() + text.len();
    let map = |i: usize| (target + i - start).min(total);
    let new_end = if selected.end == next && next > end && target + (end - start) < total {
        // Keep a whole-line selection even if its new line ending has a different width.
        if command == LineCommand::MoveUp {
            target + (end - start) + start - body_end(doc, first - 1)
        } else if command == LineCommand::MoveDown {
            doc.line_start_offset(last + 2)
        } else {
            map(selected.end)
        }
    } else {
        map(selected.end)
    };
    Some(Splice {
        range,
        text,
        selection: map(selected.start)..new_end,
    })
}

fn comments(
    range: Range<usize>,
    body: &str,
    selection: Range<usize>,
    prefix: &str,
) -> Option<Splice> {
    let non_empty = |line: &&str| !line.trim().is_empty();
    let remove = body
        .split('\n')
        .filter(non_empty)
        .all(|line| line.trim_start().starts_with(prefix))
        && !body.trim().is_empty();
    let mut text = String::with_capacity(body.len());
    let mut row_start = range.start;
    let mut edits = Vec::new();
    for line in body
        .split_inclusive('\n')
        .chain(body.is_empty().then_some(""))
    {
        let rest = line.trim_start();
        if rest.trim().is_empty() && !selection.is_empty() {
            text.push_str(line);
        } else {
            let indent = line.len() - rest.len();
            text.push_str(&line[..indent]);
            let offset = row_start + indent;
            if remove {
                let tail = rest.strip_prefix(prefix)?;
                let tail = tail.strip_prefix(' ').unwrap_or(tail);
                edits.push((offset, rest.len() - tail.len(), 0));
                text.push_str(tail);
            } else {
                edits.push((offset, 0, prefix.len() + 1));
                text.push_str(prefix);
                text.push(' ');
                text.push_str(rest);
            }
        }
        row_start += line.len();
    }
    if edits.is_empty() {
        return None;
    }
    let map = |pos: usize| {
        let mut new = pos;
        for &(at, removed, added) in &edits {
            if pos < at {
                break;
            }
            new = new + added - removed.min(pos - at);
        }
        new
    };
    let anchor = if selection.start == range.start && !selection.is_empty() {
        selection.start
    } else {
        map(selection.start)
    };
    Some(Splice {
        range,
        text,
        selection: anchor..map(selection.end),
    })
}
