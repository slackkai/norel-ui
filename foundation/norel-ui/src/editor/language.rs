/// Built-in lexical modes. Unknown names and extensions fall back to unstyled text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CodeLanguage {
    #[default]
    PlainText,
    Rust,
    JavaScript,
    TypeScript,
    Python,
    Json,
    C,
    Cpp,
}

impl CodeLanguage {
    /// Accept a language name, a Markdown fence tag, or a path such as "src/main.rs".
    #[must_use]
    pub fn detect(name: &str) -> Self {
        let suffix = name
            .trim()
            .rsplit(['/', '\\', '.'])
            .next()
            .unwrap_or_default();
        match suffix.to_ascii_lowercase().as_str() {
            "rust" | "rs" => Self::Rust,
            "javascript" | "js" | "jsx" | "cjs" | "mjs" => Self::JavaScript,
            "typescript" | "ts" | "tsx" | "cts" | "mts" => Self::TypeScript,
            "python" | "py" | "pyi" | "pyw" => Self::Python,
            "json" => Self::Json,
            "c" | "h" => Self::C,
            "cpp" | "c++" | "cxx" | "cc" | "hpp" | "hxx" | "hh" => Self::Cpp,
            _ => Self::PlainText,
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::JavaScript => "javascript",
            Self::TypeScript => "typescript",
            Self::Python => "python",
            Self::Json => "json",
            Self::C => "c",
            Self::Cpp => "cpp",
            Self::PlainText => "text",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::JavaScript => "JavaScript",
            Self::TypeScript => "TypeScript",
            Self::Python => "Python",
            Self::Json => "JSON",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::PlainText => "Plain Text",
        }
    }

    #[must_use]
    pub const fn line_comment(self) -> Option<&'static str> {
        match self {
            Self::Json | Self::PlainText => None,
            Self::Python => Some("#"),
            _ => Some("//"),
        }
    }

    pub(super) fn web(self) -> bool {
        matches!(self, Self::JavaScript | Self::TypeScript)
    }

    pub(super) fn keyword(self, word: &str) -> bool {
        let contains = |list: &[&str]| list.binary_search(&word).is_ok();
        match self {
            Self::Rust => contains(RUST),
            Self::Python => contains(PYTHON),
            Self::JavaScript => contains(JAVASCRIPT),
            Self::TypeScript => contains(JAVASCRIPT) || contains(TYPESCRIPT_ONLY),
            Self::C => contains(C),
            Self::Cpp => contains(C) || contains(CPP_ONLY),
            _ => false,
        }
    }

    pub(super) fn primitive(self, word: &str) -> bool {
        match self {
            Self::Rust => matches!(
                word,
                "str"
                    | "char"
                    | "bool"
                    | "f32"
                    | "f64"
                    | "isize"
                    | "usize"
                    | "i8"
                    | "i16"
                    | "i32"
                    | "i64"
                    | "i128"
                    | "u8"
                    | "u16"
                    | "u32"
                    | "u64"
                    | "u128"
            ),
            Self::Python => matches!(
                word,
                "str" | "int" | "float" | "bool" | "tuple" | "dict" | "list" | "set" | "bytes"
            ),
            Self::TypeScript => matches!(
                word,
                "number" | "boolean" | "string" | "any" | "never" | "unknown" | "object" | "bigint"
            ),
            Self::C | Self::Cpp => matches!(
                word,
                "char"
                    | "int"
                    | "short"
                    | "long"
                    | "float"
                    | "double"
                    | "bool"
                    | "signed"
                    | "unsigned"
                    | "void"
                    | "size_t"
            ),
            _ => false,
        }
    }
}

// Sorted for binary search on each identifier.
const RUST: &[&str] = &[
    "Self", "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
    "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
    "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait", "true", "type",
    "union", "unsafe", "use", "where", "while", "yield",
];
const PYTHON: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "case", "class", "continue", "def", "del",
    "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is",
    "lambda", "match", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with",
    "yield",
];
const TYPESCRIPT_ONLY: &[&str] = &[
    "abstract",
    "as",
    "declare",
    "enum",
    "implements",
    "interface",
    "keyof",
    "namespace",
    "private",
    "protected",
    "public",
    "readonly",
    "satisfies",
    "type",
];
const JAVASCRIPT: &[&str] = &[
    "async",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "export",
    "extends",
    "finally",
    "for",
    "from",
    "function",
    "if",
    "import",
    "in",
    "instanceof",
    "let",
    "new",
    "of",
    "return",
    "static",
    "super",
    "switch",
    "this",
    "throw",
    "try",
    "typeof",
    "var",
    "void",
    "while",
    "with",
    "yield",
];
const CPP_ONLY: &[&str] = &[
    "catch",
    "class",
    "concept",
    "constexpr",
    "delete",
    "explicit",
    "friend",
    "namespace",
    "new",
    "noexcept",
    "operator",
    "override",
    "private",
    "protected",
    "public",
    "template",
    "this",
    "throw",
    "try",
    "typename",
    "using",
    "virtual",
];
const C: &[&str] = &[
    "auto", "break", "case", "const", "continue", "default", "do", "else", "enum", "extern", "for",
    "goto", "if", "inline", "register", "restrict", "return", "sizeof", "static", "struct",
    "switch", "typedef", "union", "volatile", "while",
];

#[cfg(test)]
#[test]
fn keyword_tables_are_strictly_sorted() {
    for list in [RUST, PYTHON, TYPESCRIPT_ONLY, JAVASCRIPT, CPP_ONLY, C] {
        assert!(list.windows(2).all(|pair| pair[0] < pair[1]));
    }
}
