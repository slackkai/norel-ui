//! Complete 8-dimension [`DesignPreset`] definitions (`Precision` and `Tonal`),
//! curated [`SeedColor`] palettes, and serializable [`DesignConfig`].

mod precision;
mod tonal;

use serde::{Deserialize, Serialize};

use crate::color::RgbaColor;
use crate::pal::{BackdropCapability, PlatformCapabilities};
use crate::spec::{
    Density, FeedbackSpec, InteractionPolicy, MotionSpec, ReduceMotionMode, StyleSpec, ThemeMode,
};

/// Built-in Phase 1 design language presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PresetId {
    /// Crisp hairline pro-tool language (IDE / Git / Terminal / Agent).
    #[default]
    Precision,
    /// Dynamic HCT 5-level tonal language (Material You / FlClash inspired).
    Tonal,
}

impl PresetId {
    /// All built-in Phase 1 presets in display order.
    pub const ALL: [Self; 2] = [Self::Precision, Self::Tonal];

    /// Short display name.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Precision => "Precision",
            Self::Tonal => "Tonal",
        }
    }

    /// Concise design summary for Studio UI & Inspector.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::Precision => {
                "1px hairlines, compact density, 4-8px radii, critically-damped motion"
            }
            Self::Tonal => "HCT 5-level tonal elevation, 20px cards, pill controls, light spring",
        }
    }

    /// Default density for this preset when [`DesignConfig::density`] is `None`.
    #[must_use]
    pub const fn default_density(self) -> Density {
        match self {
            Self::Precision => Density::Compact,
            Self::Tonal => Density::Standard,
        }
    }

    /// Default curated seed color for this preset.
    #[must_use]
    pub const fn default_seed(self) -> SeedColor {
        match self {
            Self::Precision => SeedColor::Cobalt,
            Self::Tonal => SeedColor::Indigo,
        }
    }

    /// Parses `"precision"` or `"tonal"` case-insensitively.
    #[must_use]
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "precision" => Some(Self::Precision),
            "tonal" => Some(Self::Tonal),
            _ => None,
        }
    }
}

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
    /// Custom user-specified seed color.
    Custom(RgbaColor),
}

impl SeedColor {
    /// The 5 curated built-in seed colors.
    pub const BUILTIN: [Self; 5] = [
        Self::Indigo,
        Self::Cobalt,
        Self::Sage,
        Self::Terracotta,
        Self::Rose,
    ];

    /// Underlying sRGBA seed color.
    #[must_use]
    pub const fn color(self) -> RgbaColor {
        match self {
            Self::Indigo => RgbaColor::from_hex(0x67_50_A4),
            Self::Cobalt => RgbaColor::from_hex(0x38_6A_E0),
            Self::Sage => RgbaColor::from_hex(0x38_6A_50),
            Self::Terracotta => RgbaColor::from_hex(0x9C_45_27),
            Self::Rose => RgbaColor::from_hex(0x98_40_61),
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
            Self::Custom(_) => "Custom",
        }
    }

    /// CLI/config slug (`"indigo"`, `"cobalt"`, `"sage"`, `"terracotta"`, `"rose"`, `"custom"`).
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Indigo => "indigo",
            Self::Cobalt => "cobalt",
            Self::Sage => "sage",
            Self::Terracotta => "terracotta",
            Self::Rose => "rose",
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
            _ => RgbaColor::from_hex_str(raw).ok().map(Self::Custom),
        }
    }
}

/// Serializable user/application design configuration resolved into a [`DesignPreset`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesignConfig {
    /// Active design language preset (`Precision` or `Tonal`).
    pub preset: PresetId,
    /// Appearance mode (`Light`, `Dark`, or `Oled`).
    pub mode: ThemeMode,
    /// Dynamic seed color.
    pub seed: SeedColor,
    /// Optional density override (`None` inherits the preset's natural density).
    pub density: Option<Density>,
    /// Reduced-motion preference.
    pub reduce_motion: ReduceMotionMode,
    /// Requested window backdrop (safely degraded via [`PlatformCapabilities`]).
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

    /// Builds the canonical default configuration for `preset`.
    #[must_use]
    pub const fn for_preset(preset: PresetId) -> Self {
        Self {
            preset,
            mode: ThemeMode::Dark,
            seed: preset.default_seed(),
            density: None,
            reduce_motion: ReduceMotionMode::System,
            requested_backdrop: BackdropCapability::Opaque,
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
        let seed_expr = match self.seed {
            SeedColor::Indigo => "SeedColor::Indigo".to_string(),
            SeedColor::Cobalt => "SeedColor::Cobalt".to_string(),
            SeedColor::Sage => "SeedColor::Sage".to_string(),
            SeedColor::Terracotta => "SeedColor::Terracotta".to_string(),
            SeedColor::Rose => "SeedColor::Rose".to_string(),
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
                 preset: PresetId::{:?},\n    \
                 mode: ThemeMode::{:?},\n    \
                 seed: {seed_expr},\n    \
                 density: {density_expr},\n    \
                 reduce_motion: ReduceMotionMode::{:?},\n    \
                 requested_backdrop: BackdropCapability::{:?},\n\
             }};\n\
             let preset = DesignPreset::resolve_current(config);",
            self.preset, self.mode, self.reduce_motion, self.requested_backdrop
        )
    }
}

impl Default for DesignConfig {
    fn default() -> Self {
        Self::precision()
    }
}

/// Complete, internally consistent 8-dimension design system preset resolved from
/// [`DesignConfig`] and [`PlatformCapabilities`].
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DesignPreset {
    /// Active preset identifier.
    pub id: PresetId,
    /// Source configuration snapshot.
    pub config: DesignConfig,
    /// Host capabilities used during resolution.
    pub capabilities: PlatformCapabilities,
    /// Resolved visual style specification (colors, 5-level surfaces, radii, spacing, typography).
    pub style: StyleSpec,
    /// Resolved motion & spring specification (projected into `gpui_component::Theme::motion`).
    pub motion: MotionSpec,
    /// Resolved hover/press/selection/focus micro-feedback specification.
    pub feedback: FeedbackSpec,
    /// Resolved platform interaction & navigation policy.
    pub interaction: InteractionPolicy,
}

impl DesignPreset {
    /// Resolves a full 8-dimension [`DesignPreset`] from `config` and `caps`.
    #[must_use]
    pub fn resolve(config: DesignConfig, caps: PlatformCapabilities) -> Self {
        match config.preset {
            PresetId::Precision => precision::resolve_precision(config, caps),
            PresetId::Tonal => tonal::resolve_tonal(config, caps),
        }
    }

    /// Resolves `config` against [`PlatformCapabilities::detect_baseline()`].
    #[must_use]
    pub fn resolve_current(config: DesignConfig) -> Self {
        Self::resolve(config, PlatformCapabilities::detect_baseline())
    }

    /// Convenience constructor for the `Precision` preset in `mode`.
    #[must_use]
    pub fn precision(mode: ThemeMode) -> Self {
        let mut config = DesignConfig::precision();
        config.mode = mode;
        Self::resolve_current(config)
    }

    /// Convenience constructor for the `Tonal` preset in `mode` with `seed`.
    #[must_use]
    pub fn tonal(mode: ThemeMode, seed: SeedColor) -> Self {
        let mut config = DesignConfig::tonal();
        config.mode = mode;
        config.seed = seed;
        Self::resolve_current(config)
    }
}

#[cfg(test)]
mod tests;
