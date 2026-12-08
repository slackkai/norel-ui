//! Serializable [`DesignConfig`] resolved into a complete 8-dimension [`super::DesignPreset`].

use serde::{Deserialize, Serialize};

use crate::pal::BackdropCapability;
use crate::preset::{PresetId, SeedColor};
use crate::spec::{Density, ReduceMotionMode, ThemeMode};

/// Serializable user/application design configuration resolved into a [`super::DesignPreset`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesignConfig {
    /// Active design language preset (`Precision`, `Tonal`, `Paper`, `Atmosphere`, `Tactile`, `Swiss`, `Terminal`, or `Ceramic`).
    pub preset: PresetId,
    /// Appearance mode (`Light`, `Dark`, or `Oled`).
    pub mode: ThemeMode,
    /// Dynamic seed color.
    pub seed: SeedColor,
    /// Optional density override (`None` inherits the preset's natural density).
    pub density: Option<Density>,
    /// Reduced-motion preference.
    pub reduce_motion: ReduceMotionMode,
    /// Requested window backdrop (safely degraded via [`crate::pal::PlatformCapabilities`]).
    pub requested_backdrop: BackdropCapability,
}

impl DesignConfig {
    /// Default configuration for the `Precision` preset (`Dark`, `Cobalt`, `Compact`).
    #[must_use]
    pub const fn precision() -> Self {
        Self::for_preset(PresetId::Precision)
    }

    /// Default configuration for the `Tonal` preset (`Dark`, `Indigo`, `Standard`).
    #[must_use]
    pub const fn tonal() -> Self {
        Self::for_preset(PresetId::Tonal)
    }

    /// Default configuration for the `Paper` preset (`Light`, `Terracotta`, `Comfortable`).
    #[must_use]
    pub const fn paper() -> Self {
        Self::for_preset(PresetId::Paper)
    }

    /// Default configuration for the `Atmosphere` preset (`Dark`, `Sage`, `Standard`).
    #[must_use]
    pub const fn atmosphere() -> Self {
        Self::for_preset(PresetId::Atmosphere)
    }

    /// Default configuration for the `Tactile` preset (`Light`, `Signal`, `Standard`).
    #[must_use]
    pub const fn tactile() -> Self {
        Self::for_preset(PresetId::Tactile)
    }

    /// Default configuration for the `Swiss` preset (`Light`, `Rose`, `Standard`).
    #[must_use]
    pub const fn swiss() -> Self {
        Self::for_preset(PresetId::Swiss)
    }

    /// Default configuration for the `Terminal` preset (`Dark`, `Phosphor`, `Compact`).
    #[must_use]
    pub const fn terminal() -> Self {
        Self::for_preset(PresetId::Terminal)
    }

    /// Default configuration for the `Ceramic` preset (`Light`, `Celadon`, `Comfortable`).
    #[must_use]
    pub const fn ceramic() -> Self {
        Self::for_preset(PresetId::Ceramic)
    }

    /// Builds the canonical default configuration for `preset`.
    #[must_use]
    pub const fn for_preset(preset: PresetId) -> Self {
        Self {
            preset,
            mode: preset.default_mode(),
            seed: preset.default_seed(),
            density: None,
            reduce_motion: ReduceMotionMode::System,
            requested_backdrop: preset.default_backdrop(),
        }
    }

    /// Resolves the effective [`Density`] (explicit override or preset default).
    #[must_use]
    pub const fn effective_density(&self) -> Density {
        match self.density {
            Some(density) => density,
            None => self.preset.default_density(),
        }
    }

    /// Resets mode, seed, density, reduced motion, and backdrop back to `self.preset`'s defaults.
    pub fn reset_to_preset_defaults(&mut self) {
        *self = Self::for_preset(self.preset);
    }

    /// Serializes this configuration as pretty-printed JSON.
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Deserializes a [`DesignConfig`] from JSON.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// Renders a clean, compilable Rust initialization snippet for the Studio Inspector.
    #[must_use]
    pub fn to_rust_snippet(&self) -> String {
        let preset_expr = match self.preset {
            PresetId::Precision => "PresetId::Precision",
            PresetId::Tonal => "PresetId::Tonal",
            PresetId::Paper => "PresetId::Paper",
            PresetId::Atmosphere => "PresetId::Atmosphere",
            PresetId::Tactile => "PresetId::Tactile",
            PresetId::Swiss => "PresetId::Swiss",
            PresetId::Terminal => "PresetId::Terminal",
            PresetId::Ceramic => "PresetId::Ceramic",
        };
        let seed_expr = match self.seed {
            SeedColor::Indigo => "SeedColor::Indigo".to_string(),
            SeedColor::Cobalt => "SeedColor::Cobalt".to_string(),
            SeedColor::Sage => "SeedColor::Sage".to_string(),
            SeedColor::Terracotta => "SeedColor::Terracotta".to_string(),
            SeedColor::Rose => "SeedColor::Rose".to_string(),
            SeedColor::Signal => "SeedColor::Signal".to_string(),
            SeedColor::Phosphor => "SeedColor::Phosphor".to_string(),
            SeedColor::Celadon => "SeedColor::Celadon".to_string(),
            SeedColor::Custom(c) => {
                format!(
                    "SeedColor::Custom(RgbaColor::from_hex(0x{:06X}))",
                    c.to_u32_rgb()
                )
            }
        };
        let density_expr = match self.density {
            Some(d) => format!("Some(Density::{d:?})"),
            None => "None".to_string(),
        };
        format!(
            "let config = DesignConfig {{\n    \
                 preset: {preset_expr},\n    \
                 mode: ThemeMode::{:?},\n    \
                 seed: {seed_expr},\n    \
                 density: {density_expr},\n    \
                 reduce_motion: ReduceMotionMode::{:?},\n    \
                 requested_backdrop: BackdropCapability::{:?},\n\
             }};\n\
             let preset = DesignPreset::resolve_current(config);",
            self.mode, self.reduce_motion, self.requested_backdrop
        )
    }
}

impl Default for DesignConfig {
    fn default() -> Self {
        Self::precision()
    }
}
