//! Ordered CJK + Latin font fallback stacks per operating system family.

use crate::pal::PlatformKind;

/// Ordered CJK + Latin font fallback families for UI prose and monospace code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontStack {
    /// Ordered sans-serif UI font families (Latin + CJK fallback).
    pub ui_sans: &'static [&'static str],
    /// Ordered monospace font families (code/terminal + CJK fallback).
    pub monospace: &'static [&'static str],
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

const MACOS_UI_SANS: &[&str] = &[
    ".AppleSystemUIFont",
    "SF Pro Text",
    "PingFang SC",
    "Hiragino Sans GB",
    "Helvetica Neue",
    "sans-serif",
];
const MACOS_MONO: &[&str] = &["SF Mono", "Menlo", "PingFang SC", "Monaco", "monospace"];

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

const ANDROID_UI_SANS: &[&str] = &["Roboto", "Noto Sans CJK SC", "Noto Sans SC", "sans-serif"];
const ANDROID_MONO: &[&str] = &[
    "Roboto Mono",
    "Noto Sans Mono CJK SC",
    "Droid Sans Mono",
    "monospace",
];

impl FontStack {
    /// Returns the default CJK + Latin [`FontStack`] for `platform`.
    #[must_use]
    pub const fn for_platform(platform: PlatformKind) -> Self {
        match platform {
            PlatformKind::Windows => Self {
                ui_sans: WINDOWS_UI_SANS,
                monospace: WINDOWS_MONO,
            },
            PlatformKind::MacOs => Self {
                ui_sans: MACOS_UI_SANS,
                monospace: MACOS_MONO,
            },
            PlatformKind::Linux => Self {
                ui_sans: LINUX_UI_SANS,
                monospace: LINUX_MONO,
            },
            PlatformKind::Android => Self {
                ui_sans: ANDROID_UI_SANS,
                monospace: ANDROID_MONO,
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_stacks_cover_cjk_and_latin_on_all_four_platforms() {
        for platform in [
            PlatformKind::Windows,
            PlatformKind::MacOs,
            PlatformKind::Linux,
            PlatformKind::Android,
        ] {
            let stack = platform.font_stack();
            assert!(stack.ui_sans.len() >= 3);
            assert!(stack.monospace.len() >= 3);
            assert!(stack.ui_sans.iter().any(|font| {
                font.contains("YaHei")
                    || font.contains("PingFang")
                    || font.contains("CJK")
                    || font.contains("Noto Sans SC")
            }));
        }
    }
}
