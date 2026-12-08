//! Ordered CJK + Latin font fallback stacks per operating system family.

use crate::pal::PlatformKind;

/// Ordered CJK + Latin font fallback families for UI prose, monospace code, and editorial serif headings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontStack {
    /// Ordered sans-serif UI font families (Latin + CJK fallback).
    pub ui_sans: &'static [&'static str],
    /// Ordered monospace font families (code/terminal + CJK fallback).
    pub monospace: &'static [&'static str],
    /// Ordered editorial serif heading font families (used when `StyleSpec::use_serif_headings == true`).
    pub heading_serif: &'static [&'static str],
}

const WINDOWS_UI_SANS: &[&str] = &[
    "Segoe UI Variable",
    "Segoe UI",
    "Microsoft YaHei UI",
    "Microsoft YaHei",
    "Noto Sans CJK SC",
    "sans-serif",
];
const WINDOWS_MONO: &[&str] = &[
    "Cascadia Mono",
    "Cascadia Code",
    "Consolas",
    "Microsoft YaHei UI",
    "Sarasa Mono SC",
    "monospace",
];
const WINDOWS_HEADING_SERIF: &[&str] = &["Georgia", "Cambria", "Times New Roman", "serif"];

const MACOS_UI_SANS: &[&str] = &[
    ".AppleSystemUIFont",
    "SF Pro Text",
    "PingFang SC",
    "Hiragino Sans GB",
    "Helvetica Neue",
    "sans-serif",
];
const MACOS_MONO: &[&str] = &["SF Mono", "Menlo", "PingFang SC", "Monaco", "monospace"];
const MACOS_HEADING_SERIF: &[&str] = &["New York", "Georgia", "Times New Roman", "serif"];

const LINUX_UI_SANS: &[&str] = &[
    "Inter",
    "Cantarell",
    "Ubuntu",
    "Noto Sans CJK SC",
    "WenQuanYi Micro Hei",
    "DejaVu Sans",
    "sans-serif",
];
const LINUX_MONO: &[&str] = &[
    "JetBrains Mono",
    "DejaVu Sans Mono",
    "Noto Sans Mono CJK SC",
    "Liberation Mono",
    "monospace",
];
const LINUX_HEADING_SERIF: &[&str] = &["Noto Serif", "Liberation Serif", "DejaVu Serif", "serif"];

const ANDROID_UI_SANS: &[&str] = &["Roboto", "Noto Sans CJK SC", "Noto Sans SC", "sans-serif"];
const ANDROID_MONO: &[&str] = &[
    "Roboto Mono",
    "Noto Sans Mono CJK SC",
    "Droid Sans Mono",
    "monospace",
];
const ANDROID_HEADING_SERIF: &[&str] = &["Noto Serif", "Droid Serif", "serif"];

impl FontStack {
    /// Returns the default CJK + Latin [`FontStack`] for `platform`.
    #[must_use]
    pub const fn for_platform(platform: PlatformKind) -> Self {
        match platform {
            PlatformKind::Windows => Self {
                ui_sans: WINDOWS_UI_SANS,
                monospace: WINDOWS_MONO,
                heading_serif: WINDOWS_HEADING_SERIF,
            },
            PlatformKind::MacOs => Self {
                ui_sans: MACOS_UI_SANS,
                monospace: MACOS_MONO,
                heading_serif: MACOS_HEADING_SERIF,
            },
            PlatformKind::Linux => Self {
                ui_sans: LINUX_UI_SANS,
                monospace: LINUX_MONO,
                heading_serif: LINUX_HEADING_SERIF,
            },
            PlatformKind::Android => Self {
                ui_sans: ANDROID_UI_SANS,
                monospace: ANDROID_MONO,
                heading_serif: ANDROID_HEADING_SERIF,
            },
        }
    }

    /// Returns the default [`FontStack`] for the current compile-time platform.
    #[must_use]
    pub const fn current() -> Self {
        Self::for_platform(PlatformKind::current())
    }

    /// Primary sans-serif UI font family name.
    #[must_use]
    pub const fn primary_ui_font(self) -> &'static str {
        if self.ui_sans.is_empty() {
            "sans-serif"
        } else {
            self.ui_sans[0]
        }
    }

    /// Primary monospace font family name.
    #[must_use]
    pub const fn primary_mono_font(self) -> &'static str {
        if self.monospace.is_empty() {
            "monospace"
        } else {
            self.monospace[0]
        }
    }

    /// Primary editorial serif heading font family name (falls back to `"serif"`).
    #[must_use]
    pub const fn primary_serif_font(self) -> &'static str {
        if self.heading_serif.is_empty() {
            "serif"
        } else {
            self.heading_serif[0]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_stacks_cover_cjk_latin_and_serif_on_all_four_platforms() {
        for (platform, expected_serif) in [
            (PlatformKind::Windows, "Georgia"),
            (PlatformKind::MacOs, "New York"),
            (PlatformKind::Linux, "Noto Serif"),
            (PlatformKind::Android, "Noto Serif"),
        ] {
            let stack = platform.font_stack();
            assert!(stack.ui_sans.len() >= 3);
            assert!(stack.monospace.len() >= 3);
            assert!(stack.heading_serif.len() >= 3);
            assert_eq!(stack.primary_serif_font(), expected_serif);
            assert_eq!(stack.heading_serif.last(), Some(&"serif"));
            assert!(stack.ui_sans.iter().any(|font| {
                font.contains("YaHei")
                    || font.contains("PingFang")
                    || font.contains("CJK")
                    || font.contains("Noto Sans SC")
            }));
        }

        let empty = FontStack {
            ui_sans: &[],
            monospace: &[],
            heading_serif: &[],
        };
        assert_eq!(empty.primary_ui_font(), "sans-serif");
        assert_eq!(empty.primary_mono_font(), "monospace");
        assert_eq!(empty.primary_serif_font(), "serif");
    }
}
