//! Complete 8-dimension [`DesignPreset`] definitions (`Precision`, `Tonal`, `Paper`,
//! `Atmosphere`, `Tactile`, `Swiss`, `Terminal`, and `Ceramic`), curated [`SeedColor`] palettes,
//! and [`DesignConfig`].

mod atmosphere;
pub mod builder;
mod ceramic;
mod config;
pub mod contrast;
mod paper;
mod precision;
mod seed;
mod swiss;
mod tactile;
mod terminal;
mod tonal;

use serde::{Deserialize, Serialize};

pub use builder::DesignPresetBuilder;
pub use config::DesignConfig;
pub use contrast::{ContrastIssue, ContrastReport};
pub use seed::SeedColor;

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
    /// Monospace command studio with phosphor-tinted slate, 0-2px chamfers, and reverse-video index nav.
    Terminal,
    /// Warm matte stoneware islands, sculpted soft shadows with glaze highlight, and 16px pebble radii.
    Ceramic,
}

impl PresetId {
    /// All built-in presets in display order.
    pub const ALL: [Self; 8] = [
        Self::Precision,
        Self::Tonal,
        Self::Paper,
        Self::Atmosphere,
        Self::Tactile,
        Self::Swiss,
        Self::Terminal,
        Self::Ceramic,
    ];

    /// Cycles `Precision -> Tonal -> Paper -> Atmosphere -> Tactile -> Swiss -> Terminal -> Ceramic -> Precision`.
    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::Precision => Self::Tonal,
            Self::Tonal => Self::Paper,
            Self::Paper => Self::Atmosphere,
            Self::Atmosphere => Self::Tactile,
            Self::Tactile => Self::Swiss,
            Self::Swiss => Self::Terminal,
            Self::Terminal => Self::Ceramic,
            Self::Ceramic => Self::Precision,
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
            Self::Terminal => "Terminal",
            Self::Ceramic => "Ceramic",
        }
    }

    /// Canonical lowercase machine slug matching serde serialization.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Precision => "precision",
            Self::Tonal => "tonal",
            Self::Paper => "paper",
            Self::Atmosphere => "atmosphere",
            Self::Tactile => "tactile",
            Self::Swiss => "swiss",
            Self::Terminal => "terminal",
            Self::Ceramic => "ceramic",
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
            Self::Terminal => {
                "Monospace command studio, phosphor-tinted slate, 0-2px chamfers, reverse-video index nav, instant crisp feedback"
            }
            Self::Ceramic => {
                "Warm matte stoneware islands, sculpted soft shadows with glaze highlight, 16px pebble radii, pressed-glaze keys"
            }
        }
    }

    /// Default density for this preset when [`DesignConfig::density`] is `None`.
    #[must_use]
    pub const fn default_density(self) -> Density {
        match self {
            Self::Precision | Self::Terminal => Density::Compact,
            Self::Tonal | Self::Atmosphere | Self::Tactile | Self::Swiss => Density::Standard,
            Self::Paper | Self::Ceramic => Density::Comfortable,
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
            Self::Terminal => SeedColor::Phosphor,
            Self::Ceramic => SeedColor::Celadon,
        }
    }

    /// Default appearance mode (`Paper | Tactile | Swiss | Ceramic => Light`, others `=> Dark`).
    #[must_use]
    pub const fn default_mode(self) -> ThemeMode {
        match self {
            Self::Paper | Self::Tactile | Self::Swiss | Self::Ceramic => ThemeMode::Light,
            Self::Precision | Self::Tonal | Self::Atmosphere | Self::Terminal => ThemeMode::Dark,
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
            Self::Precision
            | Self::Tonal
            | Self::Paper
            | Self::Tactile
            | Self::Swiss
            | Self::Terminal
            | Self::Ceramic => BackdropCapability::Opaque,
        }
    }

    /// Parses any built-in preset slug case-insensitively.
    #[must_use]
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "precision" => Some(Self::Precision),
            "tonal" => Some(Self::Tonal),
            "paper" => Some(Self::Paper),
            "atmosphere" => Some(Self::Atmosphere),
            "tactile" => Some(Self::Tactile),
            "swiss" => Some(Self::Swiss),
            "terminal" => Some(Self::Terminal),
            "ceramic" => Some(Self::Ceramic),
            _ => None,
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
            PresetId::Terminal => terminal::resolve_terminal(config, caps),
            PresetId::Ceramic => ceramic::resolve_ceramic(config, caps),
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

    /// Convenience constructor for the `Terminal` preset in `mode`.
    #[must_use]
    pub fn terminal(mode: ThemeMode) -> Self {
        let mut config = DesignConfig::terminal();
        config.mode = mode;
        Self::resolve_current(config)
    }

    /// Convenience constructor for the `Ceramic` preset in `mode`.
    #[must_use]
    pub fn ceramic(mode: ThemeMode) -> Self {
        let mut config = DesignConfig::ceramic();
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

    /// Lowercase machine slug (`custom_slug` if present, otherwise `self.id.slug()`).
    #[must_use]
    pub fn slug(&self) -> String {
        self.custom_slug
            .clone()
            .unwrap_or_else(|| self.id.slug().to_owned())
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
mod tests_slice4;
#[cfg(test)]
mod tests_wcag;
