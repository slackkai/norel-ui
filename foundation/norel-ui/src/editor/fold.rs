//! Fold boundaries are buffer rows. GPUI keeps both boundary rows visible.
use super::{
    CodeLanguage,
    lexer::{Line, Mode},
};
use gpui_kit::component::input::FoldRange;

#[derive(Default, Debug, PartialEq, Eq)]
pub(super) struct Shape {
    brackets: Vec<u8>,
    indent: Option<usize>,
    suite: bool,
    block_comment: bool,
    non_blank: bool,
}

fn pair(open: u8, close: u8) -> bool {
    matches!((open, close), (b'{', b'}') | (b'[', b']') | (b'(', b')'))
}

impl Shape {
    pub(super) fn read(language: CodeLanguage, text: &str, before: Mode, line: &Line) -> Self {
        let mut shape = Self {
            block_comment: matches!(line.end, Mode::Comment(_)),
            non_blank: !text.trim().is_empty(),
            ..Self::default()
        };
        let mut at = 0;
        let mut end = text.len();
        // Only the gaps between tokens can contain structural delimiters.
        for (span, kind) in &line.spans {
            shape.consume(&text[at..span.start]);
            at = span.end;
            if *kind == "comment" && language == CodeLanguage::Python {
                end = span.start;
                break;
            }
        }
        if at < end {
            shape.consume(&text[at..end]);
        }
        if language == CodeLanguage::Python && before == Mode::Code {
            let body = text[..end].trim_end();
            if !body.is_empty() {
                let mut indent = 0;
                for c in body.bytes() {
                    match c {
                        b' ' => indent += 1,
                        b'\t' => indent += 8 - indent % 8,
                        _ => break,
                    }
                }
                shape.indent = Some(indent);
                shape.suite = body.ends_with(':') && line.end == Mode::Code;
            }
        }
        shape
    }

    fn consume(&mut self, s: &str) {
        for c in s.bytes() {
            match c {
                b'{' | b'[' | b'(' => self.brackets.push(c),
                b'}' | b']' | b')' => {
                    if self.brackets.last().is_some_and(|&open| pair(open, c)) {
                        self.brackets.pop();
                    } else {
                        self.brackets.push(c);
                    }
                }
                _ => {}
            }
        }
    }
}

pub(super) fn ranges(lines: &[Line]) -> Vec<FoldRange> {
    let mut folds = Vec::new();
    let mut brackets = Vec::new();
    let mut suites = Vec::new();
    let mut comment = None;
    let mut add = |start: usize, end| {
        if end > start + 1 {
            folds.push(FoldRange::new(start, end));
        }
    };
    for (row, line) in lines.iter().enumerate() {
        let shape = &line.shape;
        if shape.block_comment {
            comment.get_or_insert(row);
        } else if let Some(start) = comment.take() {
            add(start, row);
        }

        if let Some(indent) = shape.indent
            && brackets.is_empty()
        {
            while let Some(&(depth, start)) = suites.last() {
                if depth < indent {
                    break;
                }
                suites.pop();
                add(start, row);
            }
        }
        for &c in &shape.brackets {
            if matches!(c, b'{' | b'[' | b'(') {
                brackets.push((c, row));
            } else if let Some(pos) = brackets.iter().rposition(|&(open, _)| pair(open, c)) {
                let (_, start) = brackets[pos];
                brackets.truncate(pos);
                add(start, row);
            }
        }
        if let Some(indent) = shape.indent
            && shape.suite
            && brackets.is_empty()
        {
            suites.push((indent, row));
        }
    }
    let eof = lines
        .iter()
        .rposition(|line| line.shape.non_blank)
        .map_or(0, |i| i + 1);
    for (_, start) in suites {
        add(start, eof);
    }
    // One gutter control per row, preferring the outer block.
    folds.sort_unstable_by_key(|range| (range.start_line, core::cmp::Reverse(range.end_line)));
    folds.dedup_by_key(|range| range.start_line);
    folds
}
