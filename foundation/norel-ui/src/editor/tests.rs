use super::{
    CodeLanguage as Lang, CodeSnapshot,
    LineCommand::{self, *},
    lexer::{Mode, scan},
    lines::splice,
};
use std::ops::Range;

#[test]
fn detect_language_from_paths_and_fences() {
    for (path, lang) in [
        ("C:\\src\\A.RS", Lang::Rust),
        ("lib/config.d.ts", Lang::TypeScript),
        ("js", Lang::JavaScript),
        ("example.py", Lang::Python),
        ("app.JSON", Lang::Json),
        ("lib.hpp", Lang::Cpp),
        ("test.c", Lang::C),
        ("note.txt", Lang::PlainText),
    ] {
        assert_eq!(Lang::detect(path), lang);
        assert_eq!(Lang::detect(lang.name()), lang);
    }
    assert!(
        scan(Lang::PlainText, "let x = 42", Mode::Code)
            .spans
            .is_empty()
    );
}

fn tokens(lang: Lang, line: &str) -> Vec<(&str, &'static str)> {
    scan(lang, line, Mode::Code)
        .spans
        .into_iter()
        .map(|(range, token)| (&line[range], token))
        .collect()
}

#[test]
fn literals_protect_keywords_and_comment_markers() {
    assert_eq!(
        tokens(Lang::Json, r#"{"标题": "a\"//b", "n": 3.4e-5, "ok": true}"#),
        vec![
            (r#""标题""#, "property"),
            (r#""a\"//b""#, "string"),
            (r#""n""#, "property"),
            ("3.4e-5", "number"),
            (r#""ok""#, "property"),
            ("true", "constant")
        ]
    );
    assert_eq!(
        tokens(Lang::Rust, "fn f<'a>(x: &'a str) { let c = '🦀'; } // 备注"),
        vec![
            ("fn", "keyword"),
            ("f", "function"),
            ("str", "type"),
            ("let", "keyword"),
            ("'🦀'", "string"),
            ("// 备注", "comment")
        ]
    );
    assert_eq!(
        tokens(Lang::Rust, "0..10 1+2 0xff 1-3"),
        vec![
            ("0", "number"),
            ("10", "number"),
            ("1", "number"),
            ("2", "number"),
            ("0xff", "number"),
            ("1", "number"),
            ("3", "number")
        ]
    );
    assert_eq!(
        tokens(Lang::Python, "return 'if # x' # 你好"),
        vec![
            ("return", "keyword"),
            ("'if # x'", "string"),
            ("# 你好", "comment")
        ]
    );
    assert_eq!(
        tokens(Lang::TypeScript, "const x: number = obj.read(42);"),
        vec![
            ("const", "keyword"),
            ("number", "type"),
            ("read", "function"),
            ("42", "number")
        ]
    );
}

#[test]
fn multiline_modes_close_mid_row() {
    for (lang, first, second, class) in [
        (Lang::Python, "s = \"\"\"begin", "def\"\"\" + 2", "string"),
        (
            Lang::JavaScript,
            "const s = \x60begin",
            "let\x60 + 2",
            "string",
        ),
        (Lang::Rust, "r##\"//", "x\"## + 2", "string"),
        (Lang::Rust, "/* /*", "*/ let */ + 2", "comment"),
        (Lang::Cpp, "/* abc", "*/ + 2", "comment"),
    ] {
        let open = scan(lang, first, Mode::Code);
        assert_ne!(open.end, Mode::Code);
        let close = scan(lang, second, open.end);
        assert_eq!(close.end, Mode::Code);
        assert_eq!(close.spans[0].1, class);
        assert_eq!(close.spans[1].1, "number");
    }
}

fn apply(text: &str, selection: Range<usize>, cmd: LineCommand) -> (String, Range<usize>) {
    let mut output = text.to_owned();
    let Some(change) = splice(
        &CodeSnapshot::from(text),
        selection.clone(),
        cmd,
        Some("//"),
    ) else {
        return (output, selection);
    };
    let mut expected = text.to_owned();
    expected.replace_range(change.range.clone(), &change.text);
    let (change, selected) = change.for_history(&CodeSnapshot::from(text));
    let start = change.range.start;
    output.replace_range(change.range, &change.text);
    assert_eq!(expected, output);
    let units = |at| output[start..at].encode_utf16().count();
    assert_eq!(
        selected,
        units(change.selection.start)..units(change.selection.end)
    );
    assert!(output.get(change.selection.clone()).is_some());
    (output, change.selection)
}

#[test]
fn comment_toggle_preserves_whitespace_direction_independent_bounds_and_crlf() {
    let s = "  汉字\r\n\r\n\t🦀\r\nnext";
    let end = s.find("next").unwrap_or_default();
    let (t, selection) = apply(s, 0..end, ToggleComment);
    assert_eq!(t, "  // 汉字\r\n\r\n\t// 🦀\r\nnext");
    assert_eq!(&t[selection.end..], "next");
    assert_eq!(apply(&t, selection, ToggleComment), (s.into(), 0..end));
    assert_eq!(apply("  x", 2..2, ToggleComment), ("  // x".into(), 5..5));
    assert_eq!(apply("  // x", 5..5, ToggleComment), ("  x".into(), 2..2));
    assert_eq!(apply("", 0..0, ToggleComment), ("// ".into(), 3..3));
    assert!(
        splice(
            &CodeSnapshot::from("{}"),
            0..0,
            ToggleComment,
            Lang::Json.line_comment()
        )
        .is_none()
    );
}

#[test]
fn copy_delete_and_move_keep_complete_rows() {
    let s = "a\r\nb\r\nc";
    assert_eq!(apply(s, 0..3, Duplicate), ("a\r\na\r\nb\r\nc".into(), 3..6));
    assert_eq!(
        apply(s, 7..7, Duplicate),
        ("a\r\nb\r\nc\r\nc".into(), 10..10)
    );
    assert_eq!(apply(s, 6..6, Delete), ("a\r\nb".into(), 4..4));
    assert_eq!(apply(s, 0..6, Delete), ("c".into(), 0..0));
    assert_eq!(apply(s, 0..3, MoveDown), ("b\r\na\r\nc".into(), 3..6));
    assert_eq!(apply(s, 3..6, MoveDown), ("a\r\nc\r\nb".into(), 6..7));
    assert_eq!(apply(s, 3..7, MoveUp), ("b\r\nc\r\na".into(), 0..4));
    assert_eq!(apply(s, 0..0, MoveUp), (s.into(), 0..0));
    assert_eq!(apply(s, 6..6, MoveDown), (s.into(), 6..6));
    assert_eq!(
        apply("头\n🦀", 4..8, Duplicate),
        ("头\n🦀\n🦀".into(), 9..13)
    );
    assert_eq!(apply("a\n", 2..2, Delete), ("a".into(), 1..1));
}

#[test]
fn every_line_operation_returns_valid_utf8_selections() {
    let src = "🦀\r\n\n  名字\nb\r\n";
    let offsets: Vec<_> = (0..=src.len())
        .filter(|&i| {
            src.is_char_boundary(i) && !(src[..i].ends_with('\r') && src[i..].starts_with('\n'))
        })
        .collect();
    for &a in &offsets {
        for &b in offsets.iter().filter(|&&b| b >= a) {
            for cmd in [ToggleComment, Duplicate, Delete, MoveDown, MoveUp] {
                apply(src, a..b, cmd);
            }
        }
    }
}

#[test]
fn modes_keep_distinct_keywords_and_recover_after_an_open_quote() {
    for (lang, word) in [
        (Lang::C, "typedef"),
        (Lang::Cpp, "namespace"),
        (Lang::JavaScript, "export"),
        (Lang::TypeScript, "interface"),
        (Lang::Python, "yield"),
        (Lang::Rust, "trait"),
    ] {
        assert_eq!(tokens(lang, word), [(word, "keyword")]);
    }
    assert!(tokens(Lang::JavaScript, "interface").is_empty());
    assert_eq!(tokens(Lang::Json, "-1.0e+6"), [("-1.0e+6", "number")]);
    assert_eq!(scan(Lang::Python, "s = 'oops", Mode::Code).end, Mode::Code);
    assert_eq!(
        tokens(Lang::Rust, r##"r"hello" r#"🦀"#"##),
        [(r#"r"hello""#, "string"), (r##"r#"🦀"#"##, "string")]
    );
}

#[test]
fn python_comments_and_mixed_line_endings() {
    let doc = CodeSnapshot::from("  # one\n  #two\n");
    let Some(edit) = splice(
        &doc,
        0..doc.len(),
        ToggleComment,
        Lang::Python.line_comment(),
    ) else {
        panic!("expected a Python edit");
    };
    assert_eq!(edit.text, "  one\n  two");
    assert_eq!(edit.selection, 0..12);
    let (up, selection) = apply("a\r\nb\n中", 3..5, MoveUp);
    assert_eq!((&up[..], selection), ("b\r\na\n中", 0..3));
    let (down, selection) = apply("a\r\nb\n中", 0..3, MoveDown);
    assert_eq!((&down[..], selection), ("b\r\na\n中", 3..5));
}

#[test]
fn unicode_indentation_and_crlf_columns() {
    let text = "\u{3000}\u{a0}🦀\r\nend";
    assert_eq!(super::lines::line_columns(&CodeSnapshot::from(text), 0), 3);
    let (on, pos) = apply(text, 5..5, ToggleComment);
    assert_eq!(on, "\u{3000}\u{a0}// 🦀\r\nend");
    assert_eq!(apply(&on, pos, ToggleComment), (text.to_owned(), 5..5));
}

#[test]
fn regex_is_local_and_division_survives() {
    for s in [r"/https?:\/\//i", r"/\/\*/g", r"/[\/]/", "/`/"] {
        let text = format!("const ok = {s}; // end");
        let row = scan(Lang::TypeScript, &text, Mode::Code);
        assert_eq!(row.end, Mode::Code);
        assert_eq!(
            tokens(Lang::TypeScript, &text),
            vec![("const", "keyword"), (s, "string"), ("// end", "comment")]
        );
    }
    let s = "const x = 12 / 3 / 2; a++ / 2; let y = 's' / k / n;";
    assert!(
        !tokens(Lang::JavaScript, s)
            .iter()
            .any(|(t, k)| *k == "string" && t.starts_with('/'))
    );
    assert_eq!(
        scan(Lang::JavaScript, "return /[", Mode::Code).end,
        Mode::Code
    );
}
#[test]
fn raw_strings_and_member_punctuation() {
    let src = r##"cr#"C:\"#; let _ = fut.await;"##;
    assert_eq!(scan(Lang::Rust, src, Mode::Code).end, Mode::Code);
    assert!(tokens(Lang::Rust, src).contains(&("await", "keyword")));
    assert_eq!(
        tokens(Lang::Rust, "0..end ..Default::default() obj.name"),
        vec![
            ("0", "number"),
            ("Default", "type"),
            ("default", "function"),
            ("name", "property")
        ]
    );
    assert_eq!(tokens(Lang::JavaScript, "...props"), vec![]);
    let raw = scan(Lang::Cpp, r#"auto p = u8R"tag(" /* )""#, Mode::Code);
    assert_ne!(raw.end, Mode::Code);
    let end = scan(Lang::Cpp, r#"raw )tag"; // done"#, raw.end);
    assert_eq!(end.end, Mode::Code);
    assert_eq!(end.spans.last().map(|v| v.1), Some("comment"));
}

#[test]
fn equal_length_edits_near_or_far_from_cursor_stay_dirty() {
    let base = "界🦀".repeat(100);
    let mut changed = base.clone();
    changed.replace_range(0..3, "abc");
    let a = CodeSnapshot::from(base.as_str());
    let b = CodeSnapshot::from(changed.as_str());
    for caret in [0, 3, 70, base.len()] {
        assert!(!super::lines::differs(&a, &a, caret));
        assert!(super::lines::differs(&a, &b, caret));
        assert!(super::lines::differs(&b, &a, caret));
    }
}

#[test]
fn mismatched_bracket_preserves_enclosing_folds_and_python_trims_eof_blanks() {
    let lines = |lang, src: &str| {
        let mut mode = Mode::Code;
        let parsed: Vec<_> = src
            .split('\n')
            .map(|text| {
                let mut line = scan(lang, text, mode);
                line.shape = super::fold::Shape::read(lang, text, mode, &line);
                mode = line.end;
                line
            })
            .collect();
        super::fold::ranges(&parsed)
            .into_iter()
            .map(|r| (r.start_line, r.end_line))
            .collect::<Vec<_>>()
    };
    let rust = "mod app {\n    fn handler() {\n        let x = foo(\n            bar,\n        }\n    }\n}";
    assert_eq!(lines(Lang::Rust, rust), vec![(0, 5), (1, 4)]);
    let py = "def f():\n    pass\n\n";
    assert_eq!(lines(Lang::Python, py), vec![(0, 2)]);
}
