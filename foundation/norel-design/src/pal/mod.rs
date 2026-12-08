//! Zero-UI Platform Abstraction Layer (PAL) primitives and platform capability
//! degradation rules for Windows, macOS, Linux, and Android.

mod backdrop;
pub mod fonts;

pub use backdrop::{BackdropCapability, BackdropFallbackReason, WINDOWS_MICA_MIN_BUILD};
pub use fonts::FontStack;
use serde::{Deserialize, Serialize};

use crate::spec::ThemeMode;

/// Target operating system family supported by the Norel design system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlatformKind {
    /// Microsoft Windows desktop.
    Windows,
    /// Apple macOS desktop.
    MacOs,
    /// Linux desktop (Wayland / X11).
    Linux,
    /// Android mobile / tablet (architectural compatibility target).
    Android,
}

impl PlatformKind {
    /// Returns the compile-time target [`PlatformKind`].
    #[must_use]
    pub const fn current() -> Self {
        #[cfg(target_os = "windows")]
        {
            Self::Windows
        }
        #[cfg(target_os = "macos")]
        {
            Self::MacOs
        }
        #[cfg(target_os = "android")]
        {
            Self::Android
        }
        #[cfg(all(
            not(target_os = "windows"),
            not(target_os = "macos"),
            not(target_os = "android")
        ))]
        {
            Self::Linux
        }
    }

    /// Returns where client-side window control buttons belong on this platform.
    #[must_use]
    pub const fn window_controls_side(self) -> WindowControlsSide {
        WindowControlsSide::for_platform(self)
    }

    /// Returns the logical primary keyboard shortcut modifier on this platform.
    #[must_use]
    pub const fn primary_modifier(self) -> PrimaryModifier {
        PrimaryModifier::for_platform(self)
    }

    /// Returns the default CJK + Latin font fallback stack for this platform.
    #[must_use]
    pub const fn font_stack(self) -> FontStack {
        FontStack::for_platform(self)
    }

    /// Returns `true` for desktop operating systems (Windows, macOS, Linux).
    #[must_use]
    pub const fn is_desktop(self) -> bool {
        !matches!(self, Self::Android)
    }

    /// Returns `true` for touch-first mobile platforms (Android).
    #[must_use]
    pub const fn is_touch_first(self) -> bool {
        matches!(self, Self::Android)
    }

    /// Human-readable platform display name.
    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Windows => "Windows",
            Self::MacOs => "macOS",
            Self::Linux => "Linux",
            Self::Android => "Android",
        }
    }
}

/// Which side of the titlebar hosts minimize/maximize/close window controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WindowControlsSide {
    /// Left side traffic-light controls (macOS).
    Left,
    /// Right side caption buttons (Windows, Linux).
    Right,
    /// No window caption buttons (Android full-screen / system bars).
    Hidden,
}

impl WindowControlsSide {
    /// Maps a [`PlatformKind`] to its conventional window controls placement.
    #[must_use]
    pub const fn for_platform(platform: PlatformKind) -> Self {
        match platform {
            PlatformKind::MacOs => Self::Left,
            PlatformKind::Windows | PlatformKind::Linux => Self::Right,
            PlatformKind::Android => Self::Hidden,
        }
    }

    /// Returns the window controls placement for the current compile-time platform.
    #[must_use]
    pub const fn current() -> Self {
        Self::for_platform(PlatformKind::current())
    }
}

/// Platform-native primary keyboard shortcut modifier (`Cmd` on macOS, `Ctrl` elsewhere).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PrimaryModifier {
    /// Command key (`⌘`) on macOS.
    Cmd,
    /// Control key (`Ctrl`) on Windows, Linux, and Android external keyboards.
    Ctrl,
}

impl PrimaryModifier {
    /// Maps a [`PlatformKind`] to its logical primary shortcut modifier.
    #[must_use]
    pub const fn for_platform(platform: PlatformKind) -> Self {
        match platform {
            PlatformKind::MacOs => Self::Cmd,
            PlatformKind::Windows | PlatformKind::Linux | PlatformKind::Android => Self::Ctrl,
        }
    }

    /// Returns the primary modifier for the current compile-time platform.
    #[must_use]
    pub const fn current() -> Self {
        Self::for_platform(PlatformKind::current())
    }

    /// Human-readable ASCII label (`"Cmd"` or `"Ctrl"`).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Cmd => "Cmd",
            Self::Ctrl => "Ctrl",
        }
    }

    /// Compact platform glyph/symbol (`"⌘"` or `"Ctrl"`).
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Cmd => "⌘",
            Self::Ctrl => "Ctrl",
        }
    }

    /// GPUI keystroke modifier prefix (`"cmd"` or `"ctrl"`).
    #[must_use]
    pub const fn gpui_key_prefix(self) -> &'static str {
        match self {
            Self::Cmd => "cmd",
            Self::Ctrl => "ctrl",
        }
    }
}

const fn default_true() -> bool {
    true
}

/// Runtime-probed or baseline platform visual/accessibility capabilities.
///
/// Any unsupported translucent backdrop or active high-contrast mode explicitly
/// degrades to [`BackdropCapability::Opaque`] so windows never render black or illegible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformCapabilities {
    /// Target platform family.
    pub platform: PlatformKind,
    /// Default backdrop to use when a preset requests translucency.
    pub preferred_backdrop: BackdropCapability,
    /// Whether Windows 11 Mica backdrop is supported.
    pub supports_mica: bool,
    /// Whether Windows 11 MicaAlt backdrop is supported.
    pub supports_mica_alt: bool,
    /// Whether Acrylic / blur backdrop is supported.
    pub supports_acrylic: bool,
    /// Whether macOS Vibrancy backdrop is supported.
    pub supports_vibrancy: bool,
    /// Whether OS high-contrast accessibility mode is active.
    pub high_contrast: bool,
    /// Whether OS reduced-motion preference is active.
    pub system_reduce_motion: bool,
    /// Whether OS compositor transparency effects are enabled (default `true` for legacy JSON).
    #[serde(default = "default_true")]
    pub transparency_enabled: bool,
    /// Optional detected Windows OS build number (e.g. `Some(26300)`), `None` on non-Windows/baseline.
    #[serde(default)]
    pub os_build_number: Option<u32>,
}

impl PlatformCapabilities {
    /// Returns a conservative, zero-FFI baseline for `platform` (safe `Opaque` fallback).
    #[must_use]
    pub const fn for_platform(platform: PlatformKind) -> Self {
        match platform {
            PlatformKind::MacOs => Self {
                platform,
                preferred_backdrop: BackdropCapability::Vibrancy,
                supports_mica: false,
                supports_mica_alt: false,
                supports_acrylic: false,
                supports_vibrancy: true,
                high_contrast: false,
                system_reduce_motion: false,
                transparency_enabled: true,
                os_build_number: None,
            },
            PlatformKind::Windows | PlatformKind::Linux | PlatformKind::Android => Self {
                platform,
                preferred_backdrop: BackdropCapability::Opaque,
                supports_mica: false,
                supports_mica_alt: false,
                supports_acrylic: false,
                supports_vibrancy: false,
                high_contrast: false,
                system_reduce_motion: false,
                transparency_enabled: true,
                os_build_number: None,
            },
        }
    }

    /// Returns a conservative zero-FFI baseline for the current compile-time platform.
    #[must_use]
    pub const fn detect_baseline() -> Self {
        Self::for_platform(PlatformKind::current())
    }

    /// Full Windows runtime constructor: Mica/MicaAlt/Acrylic require
    /// `build_number >= WINDOWS_MICA_MIN_BUILD && !high_contrast && transparency_enabled`.
    #[must_use]
    pub const fn windows_runtime(
        build_number: u32,
        high_contrast: bool,
        transparency_enabled: bool,
    ) -> Self {
        let mica_capable =
            build_number >= WINDOWS_MICA_MIN_BUILD && !high_contrast && transparency_enabled;
        Self {
            platform: PlatformKind::Windows,
            preferred_backdrop: if mica_capable {
                BackdropCapability::Mica
            } else {
                BackdropCapability::Opaque
            },
            supports_mica: mica_capable,
            supports_mica_alt: mica_capable,
            supports_acrylic: mica_capable,
            supports_vibrancy: false,
            high_contrast,
            system_reduce_motion: false,
            transparency_enabled,
            os_build_number: Some(build_number),
        }
    }

    /// Constructs Windows capabilities from an explicit OS build number.
    ///
    /// Delegates to [`Self::windows_runtime`] with `transparency_enabled = true`.
    #[must_use]
    pub const fn windows_build(build_number: u32, high_contrast: bool) -> Self {
        Self::windows_runtime(build_number, high_contrast, true)
    }

    /// Resolves a requested [`BackdropCapability`] against host capabilities,
    /// explicitly degrading to [`BackdropCapability::Opaque`] when unsupported.
    #[must_use]
    pub const fn resolve_backdrop(self, requested: BackdropCapability) -> BackdropCapability {
        if self.high_contrast || !self.transparency_enabled {
            return BackdropCapability::Opaque;
        }
        let supported = match requested {
            BackdropCapability::Opaque => true,
            BackdropCapability::Mica => self.supports_mica,
            BackdropCapability::MicaAlt => self.supports_mica_alt,
            BackdropCapability::Acrylic => self.supports_acrylic,
            BackdropCapability::Vibrancy => self.supports_vibrancy,
        };
        if supported {
            requested
        } else {
            BackdropCapability::Opaque
        }
    }

    /// Resolves `requested` against host capabilities AND `mode` (OLED always forces `Opaque`),
    /// returning `(resolved_backdrop, diagnostic_reason)`.
    #[must_use]
    pub const fn explain_backdrop(
        self,
        requested: BackdropCapability,
        mode: ThemeMode,
    ) -> (BackdropCapability, BackdropFallbackReason) {
        if matches!(requested, BackdropCapability::Opaque) {
            return (
                BackdropCapability::Opaque,
                BackdropFallbackReason::ExplicitOpaque,
            );
        }
        if mode.is_oled() {
            return (
                BackdropCapability::Opaque,
                BackdropFallbackReason::OledRequiresOpaque,
            );
        }
        if self.high_contrast {
            return (
                BackdropCapability::Opaque,
                BackdropFallbackReason::HighContrastActive,
            );
        }
        if !self.transparency_enabled {
            return (
                BackdropCapability::Opaque,
                BackdropFallbackReason::TransparencyDisabledByOs,
            );
        }
        let supported = match requested {
            BackdropCapability::Opaque => true,
            BackdropCapability::Mica => self.supports_mica,
            BackdropCapability::MicaAlt => self.supports_mica_alt,
            BackdropCapability::Acrylic => self.supports_acrylic,
            BackdropCapability::Vibrancy => self.supports_vibrancy,
        };
        if supported {
            return (requested, BackdropFallbackReason::None);
        }
        if matches!(self.platform, PlatformKind::Windows)
            && matches!(
                requested,
                BackdropCapability::Mica
                    | BackdropCapability::MicaAlt
                    | BackdropCapability::Acrylic
            )
            && matches!(self.os_build_number, Some(build) if build < WINDOWS_MICA_MIN_BUILD)
        {
            return (
                BackdropCapability::Opaque,
                BackdropFallbackReason::UnsupportedOsVersion,
            );
        }
        (
            BackdropCapability::Opaque,
            BackdropFallbackReason::UnsupportedPlatformMaterial,
        )
    }
}

impl Default for PlatformCapabilities {
    fn default() -> Self {
        Self::detect_baseline()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_controls_and_primary_modifier_match_os_conventions() {
        assert_eq!(
            PlatformKind::MacOs.window_controls_side(),
            WindowControlsSide::Left
        );
        assert_eq!(
            PlatformKind::Windows.window_controls_side(),
            WindowControlsSide::Right
        );
        assert_eq!(
            PlatformKind::Linux.window_controls_side(),
            WindowControlsSide::Right
        );
        assert_eq!(
            PlatformKind::Android.window_controls_side(),
            WindowControlsSide::Hidden
        );

        assert_eq!(PlatformKind::MacOs.primary_modifier(), PrimaryModifier::Cmd);
        assert_eq!(
            PlatformKind::Windows.primary_modifier(),
            PrimaryModifier::Ctrl
        );
        assert_eq!(PrimaryModifier::Cmd.symbol(), "⌘");
        assert_eq!(PrimaryModifier::Ctrl.gpui_key_prefix(), "ctrl");
    }
}
