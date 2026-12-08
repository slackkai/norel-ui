//! System window backdrop material capabilities and deterministic fallback diagnostics.

use serde::{Deserialize, Serialize};

/// Minimum Windows 11 build number supporting `DWMWA_SYSTEMBACKDROP_TYPE` Mica/MicaAlt.
pub const WINDOWS_MICA_MIN_BUILD: u32 = 22_621;

/// System window backdrop material capability with explicit opaque fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum BackdropCapability {
    /// Solid opaque surface (always safe on every OS and high-contrast mode).
    #[default]
    Opaque,
    /// Windows 11 Build >= 22621 Mica backdrop (`DWMWA_SYSTEMBACKDROP_TYPE`).
    Mica,
    /// Windows 11 Build >= 22621 MicaAlt / Tabbed backdrop.
    MicaAlt,
    /// Desktop translucent blur / Acrylic material.
    Acrylic,
    /// macOS `NSVisualEffectView` Vibrancy material.
    Vibrancy,
}

impl BackdropCapability {
    /// All 5 backdrop capabilities in display order.
    pub const ALL: [Self; 5] = [
        Self::Opaque,
        Self::Mica,
        Self::MicaAlt,
        Self::Acrylic,
        Self::Vibrancy,
    ];

    /// Returns `true` for any translucent / compositor-driven backdrop material.
    #[must_use]
    pub const fn is_translucent(self) -> bool {
        !matches!(self, Self::Opaque)
    }

    /// Short human-readable label for inspector/debug displays.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Opaque => "Opaque",
            Self::Mica => "Mica",
            Self::MicaAlt => "MicaAlt",
            Self::Acrylic => "Acrylic",
            Self::Vibrancy => "Vibrancy",
        }
    }

    /// Canonical CLI/config slug (`"opaque"`, `"mica"`, `"mica-alt"`, `"acrylic"`, `"vibrancy"`).
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Opaque => "opaque",
            Self::Mica => "mica",
            Self::MicaAlt => "mica-alt",
            Self::Acrylic => "acrylic",
            Self::Vibrancy => "vibrancy",
        }
    }

    /// Parses `"opaque"`, `"mica"`, `"mica-alt"`/`"micaalt"`/`"mica_alt"`,
    /// `"acrylic"`/`"blur"`/`"blurred"`, or `"vibrancy"` case-insensitively.
    #[must_use]
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "opaque" => Some(Self::Opaque),
            "mica" => Some(Self::Mica),
            "mica-alt" | "micaalt" | "mica_alt" => Some(Self::MicaAlt),
            "acrylic" | "blur" | "blurred" => Some(Self::Acrylic),
            "vibrancy" => Some(Self::Vibrancy),
            _ => None,
        }
    }
}

/// Deterministic diagnostic reason explaining why a translucent backdrop degraded to `Opaque`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackdropFallbackReason {
    /// Requested translucent material is active without degradation.
    #[default]
    None,
    /// Caller explicitly requested `BackdropCapability::Opaque`.
    ExplicitOpaque,
    /// `ThemeMode::Oled` mandates pure `#000000` opaque canvas.
    OledRequiresOpaque,
    /// OS High Contrast accessibility mode is enabled.
    HighContrastActive,
    /// OS transparency effects are disabled (or `GPUI_DISABLE_DIRECT_COMPOSITION` is set).
    TransparencyDisabledByOs,
    /// Windows build is below `WINDOWS_MICA_MIN_BUILD` (22621).
    UnsupportedOsVersion,
    /// Requested material is unsupported on this OS family (e.g. Mica on Linux/macOS, Vibrancy on Windows).
    UnsupportedPlatformMaterial,
    /// In-app Light/Dark polarity conflicts with OS DWM polarity (`DWMWA_USE_IMMERSIVE_DARK_MODE`).
    AppearancePolarityMismatch,
}

impl BackdropFallbackReason {
    /// Human-readable status sentence for Studio Inspector and `Styles & Materials`.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::None => "Translucent backdrop active without degradation.",
            Self::ExplicitOpaque => "Opaque backdrop explicitly requested.",
            Self::OledRequiresOpaque => "OLED mode requires a pure #000000 opaque canvas.",
            Self::HighContrastActive => {
                "Degraded to opaque because OS High Contrast accessibility mode is active."
            }
            Self::TransparencyDisabledByOs => {
                "Degraded to opaque because OS transparency effects are disabled."
            }
            Self::UnsupportedOsVersion => {
                "Degraded to opaque because Windows build is below 22621 (Win11 22H2)."
            }
            Self::UnsupportedPlatformMaterial => {
                "Degraded to opaque because the requested material is unsupported on this OS."
            }
            Self::AppearancePolarityMismatch => {
                "Degraded to opaque because app Light/Dark polarity conflicts with OS DWM."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pal::{PlatformCapabilities, PlatformKind};
    use crate::spec::ThemeMode;

    #[test]
    fn platform_capabilities_degrade_safely_to_opaque() {
        let win10 = PlatformCapabilities::windows_build(19_045, false);
        assert_eq!(
            win10.resolve_backdrop(BackdropCapability::Mica),
            BackdropCapability::Opaque
        );
        assert!(!win10.supports_mica);

        let win11 = PlatformCapabilities::windows_build(22_621, false);
        assert_eq!(
            win11.resolve_backdrop(BackdropCapability::Mica),
            BackdropCapability::Mica
        );
        assert_eq!(
            win11.resolve_backdrop(BackdropCapability::Vibrancy),
            BackdropCapability::Opaque
        );

        let win11_hc = PlatformCapabilities::windows_build(26_100, true);
        assert_eq!(
            win11_hc.resolve_backdrop(BackdropCapability::Mica),
            BackdropCapability::Opaque
        );

        let linux = PlatformCapabilities::for_platform(PlatformKind::Linux);
        assert_eq!(
            linux.resolve_backdrop(BackdropCapability::Acrylic),
            BackdropCapability::Opaque
        );

        let win11_no_trans = PlatformCapabilities::windows_runtime(26_100, false, false);
        assert_eq!(
            win11_no_trans.resolve_backdrop(BackdropCapability::Mica),
            BackdropCapability::Opaque
        );
        assert_eq!(
            win11_no_trans.explain_backdrop(BackdropCapability::Mica, ThemeMode::Dark),
            (
                BackdropCapability::Opaque,
                BackdropFallbackReason::TransparencyDisabledByOs
            )
        );
    }

    #[test]
    fn backdrop_slug_parse_and_legacy_caps_serde_work() {
        for cap in BackdropCapability::ALL {
            assert_eq!(BackdropCapability::parse_str(cap.slug()), Some(cap));
        }
        assert_eq!(
            BackdropCapability::parse_str("MICA_ALT"),
            Some(BackdropCapability::MicaAlt)
        );
        assert_eq!(
            BackdropCapability::parse_str("blurred"),
            Some(BackdropCapability::Acrylic)
        );
        assert!(BackdropCapability::parse_str("glass").is_none());

        let legacy_json = r#"{
            "platform": "Windows",
            "preferred_backdrop": "Opaque",
            "supports_mica": false,
            "supports_mica_alt": false,
            "supports_acrylic": false,
            "supports_vibrancy": false,
            "high_contrast": false,
            "system_reduce_motion": false
        }"#;
        let decoded: Result<PlatformCapabilities, _> = serde_json::from_str(legacy_json);
        assert!(decoded.is_ok());
        if let Ok(caps) = decoded {
            assert!(caps.transparency_enabled);
            assert_eq!(caps.os_build_number, None);
        }
    }
}
