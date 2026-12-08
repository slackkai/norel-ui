//! Curated HCT [`SeedColor`] palettes plus custom brand seed escape hatch.

use serde::{Deserialize, Serialize};

use crate::color::RgbaColor;

/// Curated HCT seed colors plus an escape hatch for custom brand colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SeedColor {
    /// Material You Indigo (`#6750A4`).
    Indigo,
    /// Crisp Cobalt (`#386AE0`).
    #[default]
    Cobalt,
    /// Natural Sage (`#386A50`).
    Sage,
    /// Warm Terracotta (`#9C4527`).
    Terracotta,
    /// Muted Rose (`#984061`).
    Rose,
    /// Industrial signal orange (`#E85D04`, Braun / Teenage Engineering accent).
    Signal,
    /// Emerald phosphor (`#16A34A`, `Terminal` default).
    Phosphor,
    /// Celadon glaze (`#2E8B7A`, `Ceramic` default).
    Celadon,
    /// Custom user-specified seed color.
    Custom(RgbaColor),
}

impl SeedColor {
    /// The 8 curated built-in seed colors.
    pub const BUILTIN: [Self; 8] = [
        Self::Indigo,
        Self::Cobalt,
        Self::Sage,
        Self::Terracotta,
        Self::Rose,
        Self::Signal,
        Self::Phosphor,
        Self::Celadon,
    ];

    /// Alias of [`Self::BUILTIN`] (8 curated seeds).
    pub const ALL: [Self; 8] = Self::BUILTIN;

    /// Underlying sRGBA seed color.
    #[must_use]
    pub const fn color(self) -> RgbaColor {
        match self {
            Self::Indigo => RgbaColor::from_hex(0x67_50_A4),
            Self::Cobalt => RgbaColor::from_hex(0x38_6A_E0),
            Self::Sage => RgbaColor::from_hex(0x38_6A_50),
            Self::Terracotta => RgbaColor::from_hex(0x9C_45_27),
            Self::Rose => RgbaColor::from_hex(0x98_40_61),
            Self::Signal => RgbaColor::from_hex(0xE8_5D_04),
            Self::Phosphor => RgbaColor::from_hex(0x16_A3_4A),
            Self::Celadon => RgbaColor::from_hex(0x2E_8B_7A),
            Self::Custom(c) => c,
        }
    }

    /// Human-readable display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Indigo => "Indigo",
            Self::Cobalt => "Cobalt",
            Self::Sage => "Sage",
            Self::Terracotta => "Terracotta",
            Self::Rose => "Rose",
            Self::Signal => "Signal",
            Self::Phosphor => "Phosphor",
            Self::Celadon => "Celadon",
            Self::Custom(_) => "Custom",
        }
    }

    /// CLI/config slug (`"indigo"`, `"cobalt"`, `"sage"`, `"terracotta"`, `"rose"`, `"signal"`, `"phosphor"`, `"celadon"`, `"custom"`).
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Indigo => "indigo",
            Self::Cobalt => "cobalt",
            Self::Sage => "sage",
            Self::Terracotta => "terracotta",
            Self::Rose => "rose",
            Self::Signal => "signal",
            Self::Phosphor => "phosphor",
            Self::Celadon => "celadon",
            Self::Custom(_) => "custom",
        }
    }

    /// Parses a built-in slug or `#RRGGBB` hex string (for CLI `--seed`).
    #[must_use]
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "indigo" => Some(Self::Indigo),
            "cobalt" => Some(Self::Cobalt),
            "sage" => Some(Self::Sage),
            "terracotta" => Some(Self::Terracotta),
            "rose" => Some(Self::Rose),
            "signal" => Some(Self::Signal),
            "phosphor" => Some(Self::Phosphor),
            "celadon" => Some(Self::Celadon),
            _ => RgbaColor::from_hex_str(raw).ok().map(Self::Custom),
        }
    }
}
