//! Complete 8-dimension [`DesignPreset`] definitions (`Precision`, `Tonal`, `Paper`,
//! `Atmosphere`, `Tactile`, and `Swiss`), curated [`SeedColor`] palettes, and [`DesignConfig`].

mod atmosphere;
pub mod builder;
mod config;
pub mod contrast;
mod paper;
mod precision;
mod swiss;
mod tactile;
mod tonal;

use serde::{Deserialize, Serialize};

pub use builder::DesignPresetBuilder;
pub use config::DesignConfig;
pub use contrast::{ContrastIssue, ContrastReport};

use crate::color::RgbaColor;
use crate::pal::{BackdropCapability, PlatformCapabilities, PlatformKind};
use crate::spec::{Density, FeedbackSpec, InteractionPolicy, MotionSpec, StyleSpec, ThemeMode};

/// Built-in 8-dimension design language presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PresetId {
    /// Crisp hairline pro-tool language (IDE / Git / Terminal / Agent).
    #[default]
    Precision,
    /// Dynamic HCT 5-level tonal language (Material You / FlClash inspired).
    Tonal,
    /// Warm paper/ink reading-first language tailored for long-form docs, notes, and `KnowledgePattern`.
    Paper,
    /// Translucent Mica/Acrylic/Vibrancy material language with soft diffused elevation & safe Opaque fallback.
    Atmosphere,
    /// Dieter Rams / Braun / Teenage Engineering anodized hardware language.
    Tactile,
    /// International Typographic Style / Swiss Grid / bold neo-brutalist language.
    Swiss,
}

impl PresetId {
    /// All built-in presets in display order.
    pub const ALL: [Self; 6] = [
        Self::Precision,
        Self::Tonal,
        Self::Paper,
        Self::Atmosphere,
        Self::Tactile,
        Self::Swiss,
    ];

    /// Cycles `Precision -> Tonal -> Paper -> Atmosphere -> Tactile -> Swiss -> Precision`.
    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::Precision => Self::Tonal,
            Self::Tonal => Self::Paper,
            Self::Paper => Self::Atmosphere,
            Self::Atmosphere => Self::Tactile,
            Self::Tactile => Self::Swiss,
            Self::Swiss => Self::Precision,
        }
    }

    /// Short display name.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Precision => "Precision",
            Self::Tonal => "Tonal",
            Self::Paper => "Paper",
            Self::Atmosphere => "Atmosphere",
            Self::Tactile => "Tactile",
            Self::Swiss => "Swiss",
        }
    }

    /// Concise design summary for Studio UI & Inspector.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::Precision => {
                "Docked 1px hairline grid, 2-6px radii, compact density, crisp mechanical feedback"
            }
            Self::Tonal => {
                "HCT 5-level tonal blocks, 20px cards, pill controls, elastic ink ripple"
            }
            Self::Paper => {
                "Warm paper & ink, serif headings, unboxed editorial rules, calm ink cross-fade"
            }
            Self::Atmosphere => {
                "Floating Mica/Acrylic glass islands, 1px specular rim, cursor reveal spotlight"
            }
            Self::Tactile => {
                "Anodized hardware chassis, raised keycaps, recessed wells, LED rocker switches, physical detent"
            }
            Self::Swiss => {
                "0px Swiss grid, 2px solid ink rules, hard offset shadows, bold display hierarchy"
            }
        }
    }

    /// Default density for this preset when [`DesignConfig::density`] is `None`.
    #[must_use]
    pub const fn default_density(self) -> Density {
        match self {
            Self::Precision => Density::Compact,
            Self::Tonal | Self::Atmosphere | Self::Tactile | Self::Swiss => Density::Standard,
            Self::Paper => Density::Comfortable,
        }
    }

    /// Default curated seed color for this preset.
    #[must_use]
    pub const fn default_seed(self) -> SeedColor {
        match self {
            Self::Precision => SeedColor::Cobalt,
            Self::Tonal => SeedColor::Indigo,
            Self::Paper => SeedColor::Terracotta,
            Self::Atmosphere => SeedColor::Sage,
            Self::Tactile => SeedColor::Signal,
            Self::Swiss => SeedColor::Rose,
        }
    }

    /// Default appearance mode (`Paper | Tactile | Swiss => Light`, others `=> Dark`).
    #[must_use]
    pub const fn default_mode(self) -> ThemeMode {
        match self {
            Self::Paper | Self::Tactile | Self::Swiss => ThemeMode::Light,
            Self::Precision | Self::Tonal | Self::Atmosphere => ThemeMode::Dark,
        }
    }

    /// Default requested backdrop (`Atmosphere => Mica` on Windows / `Vibrancy` on macOS / `Opaque` elsewhere; others `=> Opaque`).
    #[must_use]
    pub const fn default_backdrop(self) -> BackdropCapability {
        match self {
            Self::Atmosphere => match PlatformKind::current() {
                PlatformKind::Windows => BackdropCapability::Mica,
                PlatformKind::MacOs => BackdropCapability::Vibrancy,
                PlatformKind::Linux | PlatformKind::Android => BackdropCapability::Opaque,
            },
            Self::Precision | Self::Tonal | Self::Paper | Self::Tactile | Self::Swiss => {
                BackdropCapability::Opaque
            }
        }
    }

    /// Parses `"precision"`, `"tonal"`, `"paper"`, `"atmosphere"`, `"tactile"`, or `"swiss"` case-insensitively.
    #[must_use]
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "precision" => Some(Self::Precision),
            "tonal" => Some(Self::Tonal),
            "paper" => Some(Self::Paper),
            "atmosphere" => Some(Self::Atmosphere),
            "tactile" => Some(Self::Tactile),
            "swiss" => Some(Self::Swiss),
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
    /// Industrial signal orange (`#E85D04`, Braun / Teenage Engineering accent).
    Signal,
    /// Custom user-specified seed color.
    Custom(RgbaColor),
}

impl SeedColor {
    /// The 6 curated built-in seed colors.
    pub const BUILTIN: [Self; 6] = [
        Self::Indigo,
        Self::Cobalt,
        Self::Sage,
        Self::Terracotta,
        Self::Rose,
        Self::Signal,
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
            Self::Signal => RgbaColor::from_hex(0xE8_5D_04),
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
            Self::Custom(_) => "Custom",
        }
    }

    /// CLI/config slug (`"indigo"`, `"cobalt"`, `"sage"`, `"terracotta"`, `"rose"`, `"signal"`, `"custom"`).
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Indigo => "indigo",
            Self::Cobalt => "cobalt",
            Self::Sage => "sage",
            Self::Terracotta => "terracotta",
            Self::Rose => "rose",
            Self::Signal => "signal",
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
            _ => RgbaColor::from_hex_str(raw).ok().map(Self::Custom),
        }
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
    /// Optional custom brand display name (set by [`DesignPresetBuilder`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_name: Option<String>,
    /// Optional custom brand slug (set by [`DesignPresetBuilder`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_slug: Option<String>,
}

impl DesignPreset {
    /// Resolves a full 8-dimension [`DesignPreset`] from `config` and `caps`.
    #[must_use]
    pub fn resolve(config: DesignConfig, caps: PlatformCapabilities) -> Self {
        match config.preset {
            PresetId::Precision => precision::resolve_precision(config, caps),
            PresetId::Tonal => tonal::resolve_tonal(config, caps),
            PresetId::Paper => paper::resolve_paper(config, caps),
            PresetId::Atmosphere => atmosphere::resolve_atmosphere(config, caps),
            PresetId::Tactile => tactile::resolve_tactile(config, caps),
            PresetId::Swiss => swiss::resolve_swiss(config, caps),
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

    /// Convenience constructor for the `Paper` preset in `mode`.
    #[must_use]
    pub fn paper(mode: ThemeMode) -> Self {
        let mut config = DesignConfig::paper();
        config.mode = mode;
        Self::resolve_current(config)
    }

    /// Convenience constructor for the `Atmosphere` preset in `mode` with explicit host `caps`.
    #[must_use]
    pub fn atmosphere(mode: ThemeMode, caps: PlatformCapabilities) -> Self {
        let mut config = DesignConfig::atmosphere();
        config.mode = mode;
        config.requested_backdrop = match caps.platform {
            PlatformKind::Windows => BackdropCapability::Mica,
            PlatformKind::MacOs => BackdropCapability::Vibrancy,
            PlatformKind::Linux | PlatformKind::Android => BackdropCapability::Opaque,
        };
        Self::resolve(config, caps)
    }

    /// Convenience constructor for the `Tactile` preset in `mode`.
    #[must_use]
    pub fn tactile(mode: ThemeMode) -> Self {
        let mut config = DesignConfig::tactile();
        config.mode = mode;
        Self::resolve_current(config)
    }

    /// Convenience constructor for the `Swiss` preset in `mode`.
    #[must_use]
    pub fn swiss(mode: ThemeMode) -> Self {
        let mut config = DesignConfig::swiss();
        config.mode = mode;
        Self::resolve_current(config)
    }

    /// Display name for UI chrome (`custom_name` if present, otherwise `self.id.label()`).
    #[must_use]
    pub fn display_name(&self) -> &str {
        self.custom_name
            .as_deref()
            .unwrap_or_else(|| self.id.label())
    }

    /// Lowercase machine slug (`custom_slug` if present, otherwise `self.id.label().to_ascii_lowercase()`).
    #[must_use]
    pub fn slug(&self) -> String {
        self.custom_slug
            .clone()
            .unwrap_or_else(|| self.id.label().to_ascii_lowercase())
    }

    /// Returns `true` when this preset carries a custom display name or custom slug.
    #[must_use]
    pub fn is_custom(&self) -> bool {
        self.custom_name.is_some() || self.custom_slug.is_some()
    }

    /// Starts a [`DesignPresetBuilder`] anchored on `base`'s canonical defaults.
    #[must_use]
    pub fn builder(base: PresetId) -> DesignPresetBuilder {
        DesignPresetBuilder::from_base(base)
    }

    /// Starts a named custom [`DesignPresetBuilder`] anchored on `Precision` defaults.
    #[must_use]
    pub fn custom(name: impl Into<String>) -> DesignPresetBuilder {
        DesignPresetBuilder::new(
            name,
            DesignConfig::precision(),
            PlatformCapabilities::detect_baseline(),
        )
    }

    /// Audits WCAG 2.1 text, semantic, primary, and data-palette contrast for this preset.
    #[must_use]
    pub fn validate_contrast(&self) -> ContrastReport {
        ContrastReport::evaluate(&self.style)
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_slice2;
#[cfg(test)]
mod tests_slice3;
#[cfg(test)]
mod tests_wcag;
