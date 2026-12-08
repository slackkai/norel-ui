//! Zero-dependency strict TOML subset lexer and parser for `norel.toml` contracts.

use super::{ContractParseError, ContractParseErrorKind as K};

#[derive(Debug, Clone, PartialEq)]
pub(super) enum TomlValue {
    Str(String),
    Bool(bool),
    Int(i64),
    Float(f64),
    StrArray(Vec<String>),
}

impl TomlValue {
    pub(super) const fn kind_name(&self) -> &'static str {
        match self {
            Self::Str(_) => "string",
            Self::Bool(_) => "boolean",
            Self::Int(_) => "integer",
            Self::Float(_) => "float",
            Self::StrArray(_) => "string array",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct TomlEntry {
    pub(super) key: String,
    pub(super) line: usize,
    pub(super) value: TomlValue,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct TomlSection {
    pub(super) name: String,
    pub(super) line: usize,
    pub(super) entries: Vec<TomlEntry>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct TomlDoc {
    pub(super) sections: Vec<TomlSection>,
}

pub(super) fn parse_toml(src: &str) -> Result<TomlDoc, ContractParseError> {
    let lines: Vec<&str> = src
        .strip_prefix('\u{FEFF}')
        .unwrap_or(src)
        .lines()
        .collect();
    let mut doc = TomlDoc::default();
    let mut idx = 0;

    while idx < lines.len() {
        let line_no = idx + 1;
        let trimmed = lines[idx].trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            idx += 1;
            continue;
        }
        if trimmed.starts_with('[') {
            let name = parse_header(trimmed, line_no)?;
            if doc.sections.iter().any(|s| s.name == name) {
                let msg = format!("duplicate section `[{name}]`");
                return Err(ContractParseError::new(line_no, K::DuplicateSection, msg));
            }
            doc.sections.push(TomlSection {
                name,
                line: line_no,
                entries: Vec::new(),
            });
            idx += 1;
            continue;
        }
        let Some(sec) = doc.sections.last_mut() else {
            return Err(syn(line_no, "key-value pair before any `[section]` header"));
        };
        let Some((raw_key, raw_rhs)) = trimmed.split_once('=') else {
            return Err(syn(line_no, "expected `key = value` assignment"));
        };
        let (key, rhs) = (raw_key.trim(), raw_rhs.trim_start());
        if !is_bare_key(key) {
            return Err(syn(line_no, format!("invalid key `{key}`")));
        }
        if sec.entries.iter().any(|e| e.key == key) {
            let msg = format!("duplicate key `{key}` in `[{}]`", sec.name);
            return Err(ContractParseError::new(line_no, K::DuplicateKey, msg));
        }
        if rhs.is_empty() || rhs.starts_with('#') {
            return Err(syn(line_no, format!("missing value for key `{key}`")));
        }
        let value = if rhs.starts_with('[') {
            parse_array(&lines, &mut idx, rhs, line_no)?
        } else {
            idx += 1;
            parse_scalar(rhs, line_no)?
        };
        sec.entries.push(TomlEntry {
            key: key.to_owned(),
            line: line_no,
            value,
        });
    }
    Ok(doc)
}

fn parse_header(trimmed: &str, line: usize) -> Result<String, ContractParseError> {
    if trimmed.starts_with("[[") {
        return Err(syn(line, "array-of-tables `[[...]]` is not supported"));
    }
    let close = trimmed[1..]
        .find(']')
        .ok_or_else(|| syn(line, "unterminated table header"))?;
    let (inner, rest) = (trimmed[1..1 + close].trim(), trimmed[2 + close..].trim());
    if !rest.is_empty() && !rest.starts_with('#') {
        return Err(syn(line, "unexpected trailing tokens after table header"));
    }
    if !is_bare_key(inner) {
        return Err(syn(line, format!("invalid table name `{inner}`")));
    }
    Ok(inner.to_owned())
}

fn parse_scalar(rhs: &str, line: usize) -> Result<TomlValue, ContractParseError> {
    if rhs.starts_with(['"', '\'']) {
        let (text, rest) = parse_string(rhs, line)?;
        let tail = rest.trim();
        if !tail.is_empty() && !tail.starts_with('#') {
            return Err(syn(line, "unexpected trailing tokens after string literal"));
        }
        return Ok(TomlValue::Str(text));
    }
    if rhs.starts_with('{') {
        return Err(syn(line, "inline tables `{...}` are not supported"));
    }
    match rhs.split('#').next().unwrap_or("").trim() {
        "" => Err(syn(line, "missing value")),
        "true" => Ok(TomlValue::Bool(true)),
        "false" => Ok(TomlValue::Bool(false)),
        raw => parse_number(raw, line),
    }
}

fn parse_string(input: &str, line: usize) -> Result<(String, &str), ContractParseError> {
    if input.starts_with("\"\"\"") || input.starts_with("'''") {
        return Err(syn(line, "multi-line strings are not supported"));
    }
    if let Some(rest) = input.strip_prefix('\'') {
        let Some(end) = rest.find('\'') else {
            return Err(syn(line, "unterminated literal string"));
        };
        if rest[..end].chars().any(|c| c.is_control() && c != '\t') {
            return Err(syn(line, "control character in literal string"));
        }
        return Ok((rest[..end].to_owned(), &rest[end + 1..]));
    }
    let rest = &input[1..];
    let mut out = String::new();
    let mut chars = rest.char_indices();
    while let Some((i, ch)) = chars.next() {
        match ch {
            '"' => return Ok((out, &rest[i + 1..])),
            '\\' => match chars.next().map(|(_, c)| c) {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some(bad) => return Err(syn(line, format!("unsupported escape `\\{bad}`"))),
                None => return Err(syn(line, "unterminated escape sequence")),
            },
            c if c.is_control() && c != '\t' => {
                return Err(syn(line, "control character in string"));
            }
            c => out.push(c),
        }
    }
    Err(syn(line, "unterminated basic string"))
}

fn parse_number(raw: &str, line: usize) -> Result<TomlValue, ContractParseError> {
    let body = raw.strip_prefix(['+', '-']).unwrap_or(raw);
    let dig = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let no_lz = |s: &str| s.len() == 1 || !s.starts_with('0');
    if let Some((ip, fp)) = body.split_once('.') {
        if !(dig(ip) && dig(fp) && no_lz(ip)) {
            return Err(syn(line, format!("invalid float `{raw}`")));
        }
        let val = raw.parse::<f64>().ok().filter(|v| v.is_finite());
        return val
            .map(TomlValue::Float)
            .ok_or_else(|| syn(line, format!("invalid float `{raw}`")));
    }
    if !(dig(body) && no_lz(body)) {
        return Err(syn(line, format!("invalid value `{raw}`")));
    }
    raw.parse::<i64>()
        .map(TomlValue::Int)
        .map_err(|_| syn(line, format!("integer out of range `{raw}`")))
}

fn parse_array(
    lines: &[&str],
    idx: &mut usize,
    first_rhs: &str,
    start_line: usize,
) -> Result<TomlValue, ContractParseError> {
    let (mut items, mut need_comma, mut slice) = (Vec::new(), false, &first_rhs[1..]);
    loop {
        let cur = *idx + 1;
        slice = slice.trim_start();
        if slice.is_empty() || slice.starts_with('#') {
            *idx += 1;
            slice = *lines
                .get(*idx)
                .ok_or_else(|| syn(start_line, "unterminated array"))?;
            continue;
        }
        if let Some(after) = slice.strip_prefix(']') {
            let tail = after.trim();
            if !tail.is_empty() && !tail.starts_with('#') {
                return Err(syn(cur, "unexpected trailing tokens after array"));
            }
            *idx += 1;
            return Ok(TomlValue::StrArray(items));
        }
        if need_comma {
            slice = slice
                .strip_prefix(',')
                .ok_or_else(|| syn(cur, "expected `,` or `]`"))?;
            need_comma = false;
            continue;
        }
        if slice.starts_with(',') {
            return Err(syn(cur, "unexpected `,` in array"));
        }
        if slice.starts_with('"') || slice.starts_with('\'') {
            let (text, rest) = parse_string(slice, cur)?;
            items.push(text);
            slice = rest;
            need_comma = true;
            continue;
        }
        let end = slice.find(|c: char| c.is_whitespace() || matches!(c, ',' | ']' | '#'));
        let tok = &slice[..end.unwrap_or(slice.len())];
        if matches!(tok, "true" | "false") || parse_number(tok, cur).is_ok() {
            let msg = format!("expected string element in array, found `{tok}`");
            return Err(ContractParseError::new(cur, K::TypeMismatch, msg));
        }
        return Err(syn(cur, "expected string element or `]` in array"));
    }
}

fn is_bare_key(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

fn syn(line: usize, msg: impl Into<String>) -> ContractParseError {
    ContractParseError::new(line, K::Syntax, msg)
}

/// Zero-dependency Levenshtein edit distance between two strings.
pub(super) fn edit_distance(a: &str, b: &str) -> usize {
    let b_chars: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b_chars.len()).collect();
    let mut curr = vec![0; b_chars.len() + 1];
    for (i, ac) in a.chars().enumerate() {
        curr[0] = i + 1;
        for (j, &bc) in b_chars.iter().enumerate() {
            let cost = usize::from(ac != bc);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b_chars.len()]
}

/// Finds the closest legal candidate by edit distance (`<= 2`) or prefix match (`>= 2` chars).
pub(super) fn closest_match<'a>(
    input: &str,
    candidates: impl IntoIterator<Item = &'a str>,
) -> Option<&'a str> {
    let mut best_edit: Option<(usize, &str)> = None;
    let mut best_prefix: Option<(usize, &str)> = None;
    for cand in candidates {
        let dist = edit_distance(input, cand);
        if dist <= 2 && best_edit.is_none_or(|(d, _)| dist < d) {
            best_edit = Some((dist, cand));
        }
        if input.len() >= 2 && (cand.starts_with(input) || input.starts_with(cand)) {
            let gap = cand.len().abs_diff(input.len());
            if best_prefix.is_none_or(|(g, _)| gap < g) {
                best_prefix = Some((gap, cand));
            }
        }
    }
    best_edit.or(best_prefix).map(|(_, c)| c)
}
