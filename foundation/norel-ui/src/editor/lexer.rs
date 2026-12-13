//! Line-local byte ranges keep unchanged rows reusable when earlier lines change length.
use super::CodeLanguage as Lang;
use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Mode {
    #[default]
    Code,
    Comment(usize),
    Quoted(u8, usize),
    Raw(usize),
    CppRaw([u8; 16], u8),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Line {
    pub shape: super::fold::Shape,
    pub end: Mode,
    pub spans: Vec<(Range<usize>, &'static str)>,
}

pub(super) fn scan(lang: Lang, text: &str, old: Mode) -> Line {
    let mut line = Line {
        end: old,
        ..Line::default()
    };
    if lang == Lang::PlainText {
        return line;
    }
    let mut at = 0;
    let mut previous = "";
    while at < text.len() {
        let start = at;
        let tail = &text[at..];
        let first = tail.as_bytes()[0];
        let kind = if line.end != Mode::Code {
            finish(lang, text, &mut at, &mut line.end)
        } else if first.is_ascii_whitespace() {
            at += 1;
            continue;
        } else if lang.line_comment().is_some_and(|s| tail.starts_with(s)) {
            at = text.len();
            "comment"
        } else if lang.web() && first == b'/' && !tail.starts_with("/*") && regex_start(previous) {
            at += regex_len(tail);
            "string"
        } else if let Some((mode, len)) = opener(lang, tail) {
            line.end = mode;
            at += len;
            let class = finish(lang, text, &mut at, &mut line.end);
            if lang == Lang::Json && text[at..].trim_start().starts_with(':') {
                "property"
            } else {
                class
            }
        } else if first.is_ascii_digit()
            || (lang == Lang::Json
                && first == b'-'
                && tail.as_bytes().get(1).is_some_and(u8::is_ascii_digit))
        {
            at += usize::from(first == b'-');
            at += number_len(&text.as_bytes()[at..]);
            "number"
        } else if first.is_ascii_alphabetic()
            || first == b'_'
            || first >= 128
            || (lang.web() && first == b'$')
        {
            at += tail
                .bytes()
                .take_while(|&b| {
                    b.is_ascii_alphanumeric() || b == b'_' || b >= 128 || (lang.web() && b == b'$')
                })
                .count();
            let word = &text[start..at];
            let class = classify(lang, word, previous, text[at..].trim_start());
            previous = word;
            if let Some(class) = class {
                line.spans.push((start..at, class));
            }
            continue;
        } else {
            if tail.starts_with("..") {
                at += if tail.starts_with("...") { 3 } else { 2 };
            } else if lang.web() && (tail.starts_with("++") || tail.starts_with("--")) {
                at += 2;
            } else {
                at += 1;
            }
            previous = &text[start..at];
            continue;
        };
        if kind != "comment" {
            previous = "value";
        }
        line.spans.push((start..at, kind));
    }
    line
}

fn classify(lang: Lang, word: &str, previous: &str, next: &str) -> Option<&'static str> {
    let literal = match lang {
        Lang::Python => matches!(word, "True" | "False" | "None"),
        Lang::Rust => matches!(word, "true" | "false" | "None"),
        Lang::C | Lang::Cpp => matches!(word, "true" | "false" | "NULL" | "nullptr"),
        _ => matches!(word, "true" | "false" | "null") || (lang.web() && word == "undefined"),
    };
    if literal {
        Some("constant")
    } else if lang == Lang::Json {
        None
    } else if previous == "#" && matches!(lang, Lang::C | Lang::Cpp) {
        Some("preproc")
    } else if previous == "." && !(lang == Lang::Rust && word == "await") && !next.starts_with('(')
    {
        Some("property")
    } else if lang.keyword(word) {
        Some("keyword")
    } else if lang.primitive(word) {
        Some("type")
    } else if matches!(previous, "fn" | "function" | "def")
        || next.starts_with('(')
        || (lang == Lang::Rust && next.starts_with('!') && !next.starts_with("!="))
    {
        Some("function")
    } else if word.starts_with(char::is_uppercase) {
        Some("type")
    } else {
        None
    }
}

// A lightweight lexical goal for expression starts. Comments take precedence,
// and a slash following a value is division. An unfinished regex ends at EOL.
fn regex_start(previous: &str) -> bool {
    matches!(
        previous,
        "" | "("
            | "["
            | "{"
            | "="
            | ","
            | ":"
            | ";"
            | "!"
            | "~"
            | "?"
            | "&"
            | "|"
            | "^"
            | "%"
            | "+"
            | "-"
            | "*"
            | "/"
            | ">"
            | "<"
            | "return"
            | "throw"
            | "yield"
            | "await"
            | "case"
            | "typeof"
            | "void"
            | "delete"
            | "in"
            | "of"
    )
}

fn regex_len(s: &str) -> usize {
    let mut class = false;
    let mut escape = false;
    for (i, b) in s.bytes().enumerate().skip(1) {
        if escape {
            escape = false;
            continue;
        }
        match b {
            b'\\' => escape = true,
            b'[' => class = true,
            b']' => class = false,
            b'/' if !class => {
                return i
                    + 1
                    + s.as_bytes()[i + 1..]
                        .iter()
                        .take_while(|b| b.is_ascii_alphabetic())
                        .count();
            }
            _ => {}
        }
    }
    s.len()
}

fn cpp_raw(s: &str) -> Option<(Mode, usize)> {
    let raw = ["R\"", "u8R\"", "uR\"", "UR\"", "LR\""]
        .iter()
        .find_map(|p| s.strip_prefix(p))?;
    let mut delim = [0; 16];
    for (i, b) in raw.bytes().enumerate().take(17) {
        if b == b'(' {
            return Some((Mode::CppRaw(delim, i as u8), s.len() - raw.len() + i + 1));
        }
        if !b.is_ascii_graphic() || matches!(b, b')' | b'\\') {
            return None;
        }
        *delim.get_mut(i)? = b;
    }
    None
}

fn opener(lang: Lang, s: &str) -> Option<(Mode, usize)> {
    if lang.line_comment() == Some("//") && s.starts_with("/*") {
        return Some((Mode::Comment(1), 2));
    }
    if lang == Lang::Cpp
        && let Some(raw) = cpp_raw(s)
    {
        return Some(raw);
    }
    if lang == Lang::Rust {
        if let Some(raw) = s
            .strip_prefix("br")
            .or_else(|| s.strip_prefix("cr"))
            .or_else(|| s.strip_prefix('r'))
        {
            let rest = raw.trim_start_matches('#');
            if rest.starts_with('"') {
                return Some((Mode::Raw(raw.len() - rest.len()), s.len() - rest.len() + 1));
            }
        }
        // A Rust lifetime like 'a or 'static must not consume the rest of the line.
        if let Some(rest) = s.strip_prefix('\'')
            && let Some(c) = rest.chars().next()
            && c != '\\'
            && !rest[c.len_utf8()..].starts_with('\'')
        {
            return None;
        }
    }
    let quote = s.as_bytes()[0];
    if quote == b'"' || (quote == b'\'' && lang != Lang::Json) || (quote == b'`' && lang.web()) {
        let width = if lang == Lang::Python && s.as_bytes().starts_with(&[quote; 3]) {
            3
        } else {
            1
        };
        return Some((Mode::Quoted(quote, width), width));
    }
    None
}

fn finish(lang: Lang, text: &str, at: &mut usize, mode: &mut Mode) -> &'static str {
    let class = if matches!(mode, Mode::Comment(_)) {
        "comment"
    } else {
        "string"
    };
    let bytes = text.as_bytes();
    while *at < bytes.len() {
        let rest = &bytes[*at..];
        *at += 1;
        match *mode {
            Mode::Comment(depth) if rest.starts_with(b"*/") => {
                *at += 1;
                if depth == 1 {
                    *mode = Mode::Code;
                    return class;
                }
                *mode = Mode::Comment(depth - 1);
            }
            Mode::Comment(depth) if lang == Lang::Rust && rest.starts_with(b"/*") => {
                *at += 1;
                *mode = Mode::Comment(depth + 1);
            }
            Mode::CppRaw(delim, n)
                if rest[0] == b')'
                    && rest[1..].starts_with(&delim[..n as usize])
                    && rest.get(1 + n as usize) == Some(&b'"') =>
            {
                *at += n as usize + 1;
                *mode = Mode::Code;
                return class;
            }
            Mode::Raw(n)
                if rest[0] == b'"'
                    && rest
                        .get(1..=n)
                        .is_some_and(|xs| xs.iter().all(|&b| b == b'#')) =>
            {
                *at += n;
                *mode = Mode::Code;
                return class;
            }
            Mode::Quoted(_, _) if rest[0] == b'\\' => *at = (*at + 1).min(bytes.len()),
            Mode::Quoted(q, count) if rest.starts_with(&[q; 3][..count]) => {
                *at += count - 1;
                *mode = Mode::Code;
                return class;
            }
            _ => {}
        }
    }
    // Recover from an unfinished single-line literal while the user is typing.
    if let Mode::Quoted(b'"' | b'\'', 1) = mode
        && !(lang == Lang::Rust && *mode == Mode::Quoted(b'"', 1))
    {
        *mode = Mode::Code;
    }
    class
}

fn number_len(bytes: &[u8]) -> usize {
    let radix = match bytes.get(..2) {
        Some(b"0x" | b"0X") => 16,
        Some(b"0b" | b"0B") => 2,
        Some(b"0o" | b"0O") => 8,
        _ => 10,
    };
    let mut i = if radix == 10 { 1 } else { 2 };
    let mut decimal = false;
    let mut exponent = false;
    while let Some(&b) = bytes.get(i) {
        match b {
            b'_' => {}
            b'.' if radix == 10
                && !decimal
                && !exponent
                && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) =>
            {
                decimal = true
            }
            b'e' | b'E' if radix == 10 && !exponent => {
                let j = i + 1 + usize::from(matches!(bytes.get(i + 1), Some(b'+' | b'-')));
                if !bytes.get(j).is_some_and(u8::is_ascii_digit) {
                    break;
                }
                i = j;
                exponent = true;
            }
            _ if char::from(b).is_digit(radix) => {}
            _ => break,
        }
        i += 1;
    }
    i
}
