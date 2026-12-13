//! Zero-enumeration platform font fast-paths for UI sans-serif, monospace, and editorial
//! serif heading font families.
//!
//! On Windows and macOS, [`resolve_fonts`] never calls `cx.text_system().all_font_names()`
//! synchronously during startup, avoiding costly DirectWrite / CoreText full-registry scans.

use gpui_kit::{App, SharedString};
use norel_design::pal::FontStack;
#[cfg(any(
    target_os = "windows",
    target_os = "macos",
    target_os = "android",
    test
))]
use norel_design::pal::PlatformKind;

use crate::theme_bridge::NorelDesignState;

/// Default fallback UI sans-serif font family when [`NorelDesignState`] is not yet initialized.
#[must_use]
pub(crate) const fn default_ui_fallback() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        ".AppleSystemUIFont"
    }
    #[cfg(target_os = "android")]
    {
        "Roboto"
    }
    #[cfg(not(any(target_os = "macos", target_os = "android")))]
    {
        ".SystemUIFont"
    }
}

/// Default fallback monospace font family when [`NorelDesignState`] is not yet initialized.
#[must_use]
pub(crate) const fn default_mono_fallback() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "Menlo"
    }
    #[cfg(target_os = "windows")]
    {
        "Consolas"
    }
    #[cfg(target_os = "android")]
    {
        "Roboto Mono"
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
    {
        "DejaVu Sans Mono"
    }
}

/// Default fallback editorial serif font family when [`NorelDesignState`] is not yet initialized.
#[must_use]
pub(crate) const fn default_serif_fallback() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "New York"
    }
    #[cfg(target_os = "windows")]
    {
        "Georgia"
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        "Noto Serif"
    }
}

/// Selects the effective UI font family: `mono_font` when `use_mono_ui` is enabled, otherwise
/// `sans_font`.
#[must_use]
pub(crate) fn select_ui_font(
    use_mono_ui: bool,
    sans_font: &SharedString,
    mono_font: &SharedString,
) -> SharedString {
    if use_mono_ui {
        mono_font.clone()
    } else {
        sans_font.clone()
    }
}

/// Resolves `(ui_font, mono_font, serif_font)` for `stack`, reusing cached globals when the
/// [`FontStack`] is unchanged and bypassing synchronous font enumeration on Windows and macOS.
pub(crate) fn resolve_fonts(
    stack: &FontStack,
    cx: &App,
) -> (SharedString, SharedString, SharedString) {
    if let Some(existing) = cx.try_global::<NorelDesignState>()
        && existing.preset.style.fonts == *stack
    {
        return (
            existing.ui_font.clone(),
            existing.mono_font.clone(),
            existing.serif_font.clone(),
        );
    }

    #[cfg(target_os = "windows")]
    {
        let _ = cx;
        resolve_windows_fonts(*stack)
    }

    #[cfg(target_os = "macos")]
    {
        let _ = cx;
        resolve_macos_fonts(*stack)
    }

    #[cfg(target_os = "android")]
    {
        let _ = cx;
        resolve_android_fonts(*stack)
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
    {
        let installed = cx.text_system().all_font_names();
        let pick = |candidates: &[&'static str], fallback: &'static str| -> SharedString {
            candidates
                .iter()
                .copied()
                .find(|candidate| {
                    installed
                        .iter()
                        .any(|name| name.eq_ignore_ascii_case(candidate))
                })
                .map(SharedString::from)
                .unwrap_or_else(|| SharedString::from(fallback))
        };

        (
            pick(stack.ui_sans, ".SystemUIFont"),
            pick(stack.monospace, "DejaVu Sans Mono"),
            pick(stack.heading_serif, "DejaVu Serif"),
        )
    }
}

/// Resolves Windows `(ui, mono, serif)` font families without synchronous DirectWrite enumeration.
///
/// Uses `(".SystemUIFont", "Consolas", "Georgia")` for the default Windows [`FontStack`] while
/// respecting explicit caller-provided overrides.
#[cfg(any(target_os = "windows", test))]
pub(crate) fn resolve_windows_fonts(
    stack: FontStack,
) -> (SharedString, SharedString, SharedString) {
    let default_stack = FontStack::for_platform(PlatformKind::Windows);
    let ui = if stack.ui_sans == default_stack.ui_sans || stack.ui_sans.is_empty() {
        ".SystemUIFont"
    } else {
        stack.primary_ui_font()
    };
    let mono = if stack.monospace == default_stack.monospace || stack.monospace.is_empty() {
        "Consolas"
    } else {
        stack.primary_mono_font()
    };
    let serif =
        if stack.heading_serif == default_stack.heading_serif || stack.heading_serif.is_empty() {
            "Georgia"
        } else {
            stack.primary_serif_font()
        };
    (
        SharedString::from(ui),
        SharedString::from(mono),
        SharedString::from(serif),
    )
}

/// Resolves macOS `(ui, mono, serif)` font families without synchronous CoreText enumeration.
///
/// Uses `(".AppleSystemUIFont", "Menlo", "New York")` for the default macOS [`FontStack`] while
/// respecting explicit caller-provided overrides.
#[cfg(any(target_os = "macos", test))]
pub(crate) fn resolve_macos_fonts(stack: FontStack) -> (SharedString, SharedString, SharedString) {
    let default_stack = FontStack::for_platform(PlatformKind::MacOs);
    let ui = if stack.ui_sans == default_stack.ui_sans || stack.ui_sans.is_empty() {
        ".AppleSystemUIFont"
    } else {
        stack.primary_ui_font()
    };
    let mono = if stack.monospace == default_stack.monospace || stack.monospace.is_empty() {
        "Menlo"
    } else {
        stack.primary_mono_font()
    };
    let serif =
        if stack.heading_serif == default_stack.heading_serif || stack.heading_serif.is_empty() {
            "New York"
        } else {
            stack.primary_serif_font()
        };
    (
        SharedString::from(ui),
        SharedString::from(mono),
        SharedString::from(serif),
    )
}

/// Resolves Android `(ui, mono, serif)` font families without synchronous font enumeration.
///
/// Uses `("Roboto", "Roboto Mono", "Noto Serif")` for the default Android [`FontStack`] while
/// respecting explicit caller-provided overrides.
#[cfg(any(target_os = "android", test))]
pub(crate) fn resolve_android_fonts(
    stack: FontStack,
) -> (SharedString, SharedString, SharedString) {
    let default_stack = FontStack::for_platform(PlatformKind::Android);
    let ui = if stack.ui_sans == default_stack.ui_sans || stack.ui_sans.is_empty() {
        "Roboto"
    } else {
        stack.primary_ui_font()
    };
    let mono = if stack.monospace == default_stack.monospace || stack.monospace.is_empty() {
        "Roboto Mono"
    } else {
        stack.primary_mono_font()
    };
    let serif =
        if stack.heading_serif == default_stack.heading_serif || stack.heading_serif.is_empty() {
            "Noto Serif"
        } else {
            stack.primary_serif_font()
        };
    (
        SharedString::from(ui),
        SharedString::from(mono),
        SharedString::from(serif),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_fast_path_uses_native_triplet_and_respects_overrides() {
        let default_win = FontStack::for_platform(PlatformKind::Windows);
        let (ui, mono, serif) = resolve_windows_fonts(default_win);
        assert_eq!(ui.as_ref(), ".SystemUIFont");
        assert_eq!(mono.as_ref(), "Consolas");
        assert_eq!(serif.as_ref(), "Georgia");

        let custom = FontStack {
            ui_sans: &["Inter", "sans-serif"],
            monospace: &["Cascadia Mono", "Consolas"],
            heading_serif: &["Cambria", "Georgia", "serif"],
        };
        let (c_ui, c_mono, c_serif) = resolve_windows_fonts(custom);
        assert_eq!(c_ui.as_ref(), "Inter");
        assert_eq!(c_mono.as_ref(), "Cascadia Mono");
        assert_eq!(c_serif.as_ref(), "Cambria");

        let empty = FontStack {
            ui_sans: &[],
            monospace: &[],
            heading_serif: &[],
        };
        let (e_ui, e_mono, e_serif) = resolve_windows_fonts(empty);
        assert_eq!(e_ui.as_ref(), ".SystemUIFont");
        assert_eq!(e_mono.as_ref(), "Consolas");
        assert_eq!(e_serif.as_ref(), "Georgia");
    }

    #[test]
    fn macos_fast_path_uses_native_triplet_and_respects_overrides() {
        let default_mac = FontStack::for_platform(PlatformKind::MacOs);
        let (ui, mono, serif) = resolve_macos_fonts(default_mac);
        assert_eq!(ui.as_ref(), ".AppleSystemUIFont");
        assert_eq!(mono.as_ref(), "Menlo");
        assert_eq!(serif.as_ref(), "New York");

        let custom = FontStack {
            ui_sans: &["SF Pro Display", "sans-serif"],
            monospace: &["JetBrains Mono", "Menlo"],
            heading_serif: &["Georgia", "serif"],
        };
        let (c_ui, c_mono, c_serif) = resolve_macos_fonts(custom);
        assert_eq!(c_ui.as_ref(), "SF Pro Display");
        assert_eq!(c_mono.as_ref(), "JetBrains Mono");
        assert_eq!(c_serif.as_ref(), "Georgia");

        let empty = FontStack {
            ui_sans: &[],
            monospace: &[],
            heading_serif: &[],
        };
        let (e_ui, e_mono, e_serif) = resolve_macos_fonts(empty);
        assert_eq!(e_ui.as_ref(), ".AppleSystemUIFont");
        assert_eq!(e_mono.as_ref(), "Menlo");
        assert_eq!(e_serif.as_ref(), "New York");
    }

    #[test]
    fn android_fast_path_uses_native_triplet_and_respects_overrides() {
        let default_android = FontStack::for_platform(PlatformKind::Android);
        let (ui, mono, serif) = resolve_android_fonts(default_android);
        assert_eq!(ui.as_ref(), "Roboto");
        assert_eq!(mono.as_ref(), "Roboto Mono");
        assert_eq!(serif.as_ref(), "Noto Serif");

        let custom = FontStack {
            ui_sans: &["Noto Sans SC", "sans-serif"],
            monospace: &["JetBrains Mono", "monospace"],
            heading_serif: &["Droid Serif", "serif"],
        };
        let (c_ui, c_mono, c_serif) = resolve_android_fonts(custom);
        assert_eq!(c_ui.as_ref(), "Noto Sans SC");
        assert_eq!(c_mono.as_ref(), "JetBrains Mono");
        assert_eq!(c_serif.as_ref(), "Droid Serif");
    }
}
