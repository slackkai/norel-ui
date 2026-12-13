use std::{cell::Cell, ops::Range, rc::Rc};

use super::{
    CodeLanguage, fold,
    lexer::{Line, Mode, scan},
};
use gpui_kit::component::input::{
    EditorState, FoldRange, HighlightStyleResolver, InputEdit, InputHighlighter,
    InputHighlighterFactory, Rope, RopeExt,
};
use gpui_kit::{Context, HighlightStyle, SharedString, Window};

const MAX_LINE_BYTES: usize = 128 * 1024;

pub(super) fn factory() -> InputHighlighterFactory {
    Rc::new(|name| {
        let language = CodeLanguage::detect(name);
        (language != CodeLanguage::PlainText)
            .then(|| Box::new(Highlight::new(language)) as Box<dyn InputHighlighter>)
    })
}

struct Highlight {
    language: CodeLanguage,
    text: Rope,
    lines: Vec<Line>,
    folds: Vec<FoldRange>,
    generation: Rc<Cell<u64>>,
}

impl Highlight {
    fn new(language: CodeLanguage) -> Self {
        Self {
            language,
            text: Rope::new(),
            lines: Vec::new(),
            folds: Vec::new(),
            generation: Rc::new(Cell::new(0)),
        }
    }

    fn refresh(&mut self, edit: Option<InputEdit>, text: &Rope) -> bool {
        let count = text.lines_len();
        let mut structural = self.lines.len() != count || edit.is_none();
        let mut first = 0;
        let mut last = count.saturating_sub(1);
        // Preserve the tail, including its cached end states, across inserted/deleted lines.
        if let Some(e) = edit
            && e.start_position.row <= e.old_end_position.row
            && e.start_position.row <= e.new_end_position.row
            && e.old_end_position.row < self.lines.len()
            && e.new_end_position.row < count
            && self.lines.len() - e.old_end_position.row == count - e.new_end_position.row
            && self.text.len().checked_sub(e.old_end_byte) == text.len().checked_sub(e.new_end_byte)
        {
            first = e.start_position.row;
            last = e.new_end_position.row;
            if e.old_end_position.row != last {
                self.lines.splice(
                    first..=e.old_end_position.row,
                    (first..=last).map(|_| Line::default()),
                );
            }
        } else {
            self.lines.resize_with(count, Line::default);
        }
        let mut mode = first
            .checked_sub(1)
            .map_or(Mode::Code, |i| self.lines[i].end);
        for (i, line) in self.lines.iter_mut().enumerate().skip(first) {
            let source = text.slice_line(i);
            // Avoid allocating a token for every byte of a minified bundle.
            let next = if source.len() > MAX_LINE_BYTES {
                Line::default()
            } else {
                let owned;
                let slice = match source.as_str() {
                    Some(s) => s,
                    None => {
                        owned = source.to_string();
                        &owned
                    }
                };
                let mut next = scan(self.language, slice, mode);
                next.shape = fold::Shape::read(self.language, slice, mode, &next);
                next
            };
            structural |= line.shape != next.shape;
            let stable = line.end == next.end;
            mode = next.end;
            *line = next;
            // The first unchanged line may depend on the last changed line's end state.
            if i > last && stable {
                break;
            }
        }
        self.text = text.clone();
        if structural {
            self.folds = fold::ranges(&self.lines);
        }
        structural
    }
}

impl InputHighlighter for Highlight {
    fn language(&self) -> SharedString {
        self.language.name().into()
    }

    fn update(
        &mut self,
        edit: Option<InputEdit>,
        text: &Rope,
        folding: bool,
        _: &mut Window,
        cx: &mut Context<EditorState>,
    ) {
        let expected_gen = self.generation.get().wrapping_add(1);
        self.generation.set(expected_gen);
        let incremental = edit.is_some();
        if self.refresh(edit, text) && folding && incremental {
            // A delimiter edit can invalidate regions far beyond the edited line.
            // Reconcile those after GPUI merges its local candidates.
            let state = cx.weak_entity();
            let ranges = self.folds.clone();
            let gen_cell = self.generation.clone();
            let language = self.language;
            cx.defer(move |cx| {
                if gen_cell.get() != expected_gen {
                    return;
                }
                let _ = state.update(cx, |s, cx| {
                    if s.language_name() == language.name() && s.fold_candidates() != ranges {
                        let stale = s
                            .display_map()
                            .folded_ranges()
                            .iter()
                            .filter(|old| {
                                ranges
                                    .binary_search_by_key(&old.start_line, |f| f.start_line)
                                    .is_ok_and(|i| ranges[i].end_line != old.end_line)
                            })
                            .copied()
                            .collect::<Vec<_>>();
                        for old in stale {
                            s.set_folded(old.start_line, false, cx);
                        }
                        s.apply_highlighter_fold_candidates(ranges, cx);
                    }
                });
            });
        }
    }

    fn styles(
        &self,
        range: &Range<usize>,
        resolver: &dyn HighlightStyleResolver,
    ) -> Vec<(Range<usize>, HighlightStyle)> {
        let mut runs = Vec::new();
        if range.is_empty() {
            return runs;
        }
        let mut cursor = range.start;
        let first = self
            .text
            .offset_to_point(range.start.min(self.text.len()))
            .row;
        for (row, line) in self.lines.iter().enumerate().skip(first) {
            let base = self.text.line_start_offset(row);
            if base >= range.end {
                break;
            }
            let from = line
                .spans
                .partition_point(|(span, _)| base + span.end <= range.start);
            for (span, name) in &line.spans[from..] {
                let start = (base + span.start).max(range.start);
                if start >= range.end {
                    break;
                }
                let Some(style) = resolver.style(name) else {
                    continue;
                };
                if cursor < start {
                    runs.push((cursor..start, HighlightStyle::default()));
                }
                cursor = (base + span.end).min(range.end);
                runs.push((start..cursor, style));
            }
        }
        if cursor < range.end {
            runs.push((cursor..range.end, HighlightStyle::default()));
        }
        runs
    }

    fn fold_ranges(&self, _: &Rope) -> Vec<FoldRange> {
        self.folds.clone()
    }

    fn fold_ranges_for_edit(&self, range: Range<usize>, text: &Rope) -> Vec<FoldRange> {
        let first = text.offset_to_point(range.start.min(text.len())).row;
        let last = text.offset_to_point(range.end.min(text.len())).row;
        self.folds
            .iter()
            .take_while(|r| r.start_line <= last)
            .filter(|r| r.end_line >= first)
            .copied()
            .collect()
    }
}

/// Markdown fences use the same vocabulary, without allocating an editor or a Rope.
pub(crate) fn code_styles(
    language: CodeLanguage,
    code: &str,
    theme: &dyn HighlightStyleResolver,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let mut runs = Vec::new();
    if language == CodeLanguage::PlainText {
        return runs;
    }
    let mut mode = Mode::Code;
    let mut start = 0;
    for text in code.split('\n') {
        if text.len() > MAX_LINE_BYTES {
            mode = Mode::Code;
            start += text.len() + 1;
            continue;
        }
        let line = scan(language, text, mode);
        mode = line.end;
        for (span, name) in line.spans {
            if let Some(style) = theme.style(name) {
                runs.push((start + span.start..start + span.end, style));
            }
        }
        start += text.len() + 1;
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Theme;
    impl HighlightStyleResolver for Theme {
        fn style(&self, _: &str) -> Option<HighlightStyle> {
            Some(HighlightStyle::default())
        }
    }

    #[test]
    fn incremental_matches_full_scan_after_join_split_and_comment_edits() {
        let mut h = Highlight::new(CodeLanguage::Rust);
        h.refresh(None, &Rope::from("let n = 1;\nfn f() {}\n*/\n末尾"));
        for (start, end, change) in [
            (0, 0, "/*"),
            (0, 2, ""),
            (3, 3, "\n/*\n"),
            (3, 7, ""),
            (0, 0, "🦀\n"),
        ] {
            let mut value = h.text.to_string();
            value.replace_range(start..end, change);
            let text = Rope::from(value.as_str());
            let new = start + change.len();
            let edit = InputEdit {
                start_byte: start,
                old_end_byte: end,
                new_end_byte: new,
                start_position: h.text.offset_to_point(start),
                old_end_position: h.text.offset_to_point(end),
                new_end_position: text.offset_to_point(new),
            };
            h.refresh(Some(edit), &text);
            let mut rebuilt = Highlight::new(h.language);
            rebuilt.refresh(None, &text);
            assert_eq!(h.lines, rebuilt.lines);
            assert_eq!(h.folds, rebuilt.folds);
        }
    }

    fn blocks(language: CodeLanguage, text: &str) -> Vec<(usize, usize)> {
        let mut h = Highlight::new(language);
        h.refresh(None, &Rope::from(text));
        h.folds.iter().map(|r| (r.start_line, r.end_line)).collect()
    }

    #[test]
    fn nested_fold_headers_ignore_quoted_braces_and_comments() {
        let src = "fn main() {\n    if ok {\n        print!(\"}\"); // ]\n    }\n    /* {\n    )\n    */\n}";
        assert_eq!(blocks(CodeLanguage::Rust, src), [(0, 7), (1, 3), (4, 6)]);
        assert_eq!(
            blocks(
                CodeLanguage::Json,
                "{\r\n  \"[\": [\r\n    \"}\"\r\n  ]\r\n}"
            ),
            [(0, 4), (1, 3)]
        );
        for lang in [
            CodeLanguage::C,
            CodeLanguage::Cpp,
            CodeLanguage::JavaScript,
            CodeLanguage::TypeScript,
        ] {
            assert_eq!(blocks(lang, "call({\n  count: 1,\n});"), [(0, 2)]);
            assert!(blocks(lang, "[]\n{\n}\n(\nvalue").is_empty());
        }
    }

    #[test]
    fn python_suites_preserve_the_first_line_after_dedent_and_fold_through_eof() {
        let src = "def render(): # header\n    if ready:\n        show()\n    else:\n        pass\nnext()";
        assert_eq!(blocks(CodeLanguage::Python, src), [(0, 5), (1, 3), (3, 5)]);
        assert_eq!(blocks(CodeLanguage::Python, "if x:\n\tpass"), [(0, 2)]);
        assert_eq!(
            blocks(CodeLanguage::Python, "data = [\n  'a:',\n  2,\n]"),
            [(0, 3)]
        );
        assert!(blocks(CodeLanguage::Python, "# comment:\nempty = 'if x:'\npass").is_empty());
    }

    #[test]
    fn editing_a_delimiter_rebuilds_enclosing_ranges_but_typing_a_name_does_not() {
        let mut h = Highlight::new(CodeLanguage::Rust);
        h.refresh(None, &Rope::from("{\n x\n}\n{\n y\n}"));
        let mut replace = |offset: usize, ch: &str| {
            let mut next = h.text.to_string();
            next.replace_range(offset..offset + 1, ch);
            let text = Rope::from(next.as_str());
            let edit = InputEdit {
                start_byte: offset,
                old_end_byte: offset + 1,
                new_end_byte: offset + 1,
                start_position: h.text.offset_to_point(offset),
                old_end_position: h.text.offset_to_point(offset + 1),
                new_end_position: text.offset_to_point(offset + 1),
            };
            let structural = h.refresh(Some(edit), &text);
            (structural, h.folds.clone())
        };
        assert_eq!(
            replace(3, "z"),
            (false, vec![FoldRange::new(0, 2), FoldRange::new(3, 5)])
        );
        assert_eq!(replace(5, " "), (true, vec![FoldRange::new(3, 5)]));
        assert_eq!(
            replace(5, "}"),
            (true, vec![FoldRange::new(0, 2), FoldRange::new(3, 5)])
        );
    }

    #[test]
    fn fold_index_matches_rebuilds_across_structural_edits() {
        for language in [
            CodeLanguage::Rust,
            CodeLanguage::Python,
            CodeLanguage::TypeScript,
        ] {
            let mut h = Highlight::new(language);
            h.refresh(None, &Rope::from("fn f() {\n  if yes:\n    go()\n}\n"));
            let mut n = 17u32;
            let pieces = [
                "/*", "*/", "\n", "x", "  ", "{", "}", ":", "#", "\"", "[", "]", "",
            ];
            for i in 0..160 {
                n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let start = n as usize % (h.text.len() + 1);
                let end = (start + i % 3).min(h.text.len());
                let value = pieces[(n >> 15) as usize % pieces.len()];
                let mut raw = h.text.to_string();
                raw.replace_range(start..end, value);
                let text = Rope::from(raw.as_str());
                let new_end = start + value.len();
                let edit = InputEdit {
                    start_byte: start,
                    old_end_byte: end,
                    new_end_byte: new_end,
                    start_position: h.text.offset_to_point(start),
                    old_end_position: h.text.offset_to_point(end),
                    new_end_position: text.offset_to_point(new_end),
                };
                h.refresh(Some(edit), &text);
                let mut rebuilt = Highlight::new(language);
                rebuilt.refresh(None, &text);
                assert_eq!(h.folds, rebuilt.folds);
                assert_eq!(h.lines, rebuilt.lines);
            }
        }
    }

    #[test]
    fn huge_fence_rows_skip_tokens_and_reset_state() {
        let src = format!("/*\n{}\nlet n = 1;", "/".repeat(MAX_LINE_BYTES + 1));
        let tokens = code_styles(CodeLanguage::Rust, &src, &Theme);
        let actual: Vec<_> = tokens.iter().map(|(r, _)| &src[r.clone()]).collect();
        assert_eq!(actual, ["/*", "let", "1"]);
    }

    #[test]
    fn fences_reuse_the_editor_ranges_and_leave_unknown_tags_plain() {
        let src = "/* 中文\n let */\nlet n = -1;";
        let tokens = code_styles(CodeLanguage::Rust, src, &Theme);
        let actual: Vec<_> = tokens.iter().map(|(r, _)| &src[r.clone()]).collect();
        assert_eq!(actual, ["/* 中文", " let */", "let", "1"]);
        assert!(code_styles(CodeLanguage::PlainText, src, &Theme).is_empty());
    }

    #[test]
    fn style_runs_cover_clipped_multiline_ranges_including_gaps() {
        let mut h = Highlight::new(CodeLanguage::Rust);
        let src = "let 名 = 42;\n// 🦀\nreturn 0;";
        h.refresh(None, &Rope::from(src));
        let range = 1..src.len() - 3;
        let parts = h.styles(&range, &Theme);
        let mut pos = range.start;
        for (span, _) in parts {
            assert_eq!(span.start, pos);
            assert!(!span.is_empty() && src.get(span.clone()).is_some());
            pos = span.end;
        }
        assert_eq!(pos, range.end);
        assert!(h.styles(&(0..0), &Theme).is_empty());
    }
}
