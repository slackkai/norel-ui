//! Project-level `norel.toml` design contract (schema v1).
//!
//! Provides a zero-dependency strict TOML subset parser, canonical formatter,
//! bidirectional [`DesignPreset`] round-trip conversion, and automated
//! 15-rule WCAG/focus-ring/component-registry validation.

mod mapping;
mod toml_parse;
mod validator;

use std::fmt;

use serde::Serialize;

use crate::pal::{BackdropCapability, PlatformCapabilities};
use crate::preset::{DesignConfig, DesignPreset, DesignPresetBuilder, PresetId, SeedColor};
use crate::spec::{
    BorderStyle, ButtonStyle, CardStyle, Density, InputStyle, InteractionSignature, NavStyle,
    ShadowElevation, ShellLayoutKind, SwitchStyle, ThemeMode,
};

pub use validator::{ContractDiagnostic, ContractValidationReport, DiagnosticSeverity};

/// Parsed and canonicalizable `norel.toml` project design contract (schema v1).
#[derive(Debug, Clone, PartialEq)]
pub struct DesignContract {
    pub project: ProjectSection,
    pub theme: ThemeSection,
    pub overrides: OverridesSection,
    pub accessibility: AccessibilitySection,
    pub components: ComponentsSection,
}

/// `[project]` identity and schema metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectSection {
    pub name: String,
    pub schema_version: u32,
}

/// `[theme]` preset, appearance mode, HCT seed, density, backdrop, and typography flags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeSection {
    pub preset: PresetId,
    pub mode: ThemeMode,
    pub seed: SeedColor,
    pub density: Option<Density>,
    pub backdrop: BackdropCapability,
    pub serif_headings: Option<bool>,
    pub mono_ui: Option<bool>,
    pub custom_name: Option<String>,
}

/// Optional `[overrides]` structural/paradigm axes overriding the base preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OverridesSection {
    pub shell_layout: Option<ShellLayoutKind>,
    pub nav_style: Option<NavStyle>,
    pub card_style: Option<CardStyle>,
    pub button_style: Option<ButtonStyle>,
    pub input_style: Option<InputStyle>,
    pub switch_style: Option<SwitchStyle>,
    pub border_style: Option<BorderStyle>,
    pub card_shadow: Option<ShadowElevation>,
    pub overlay_shadow: Option<ShadowElevation>,
    pub interaction_signature: Option<InteractionSignature>,
}

impl OverridesSection {
    /// Returns `true` when no structural or interaction axis is overridden.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.shell_layout.is_none()
            && self.nav_style.is_none()
            && self.card_style.is_none()
            && self.button_style.is_none()
            && self.input_style.is_none()
            && self.switch_style.is_none()
            && self.border_style.is_none()
            && self.card_shadow.is_none()
            && self.overlay_shadow.is_none()
            && self.interaction_signature.is_none()
    }
}

/// `[accessibility]` WCAG contrast floors and keyboard/focus-ring guarantees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AccessibilitySection {
    pub min_text_aa: f64,
    pub min_text_aaa: f64,
    pub min_data_contrast: f64,
    pub require_focus_ring: bool,
    pub require_keyboard_nav: bool,
}

impl Default for AccessibilitySection {
    fn default() -> Self {
        Self {
            min_text_aa: 4.5,
            min_text_aaa: 7.0,
            min_data_contrast: 3.0,
            require_focus_ring: true,
            require_keyboard_nav: true,
        }
    }
}

/// `[components]` registry-backed pattern preferences and component bans.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ComponentsSection {
    pub preferred_patterns: Vec<String>,
    pub disallowed_components: Vec<String>,
}

macro_rules! apply_opt {
    ($builder:ident, $( $opt:expr => $method:ident ),* $(,)?) => {
        $(if let Some(v) = $opt { $builder = $builder.$method(v); })*
    };
}

impl DesignContract {
    /// Creates a new schema v1 contract initialized with canonical defaults for `preset`.
    #[must_use]
    pub fn new(project_name: impl Into<String>, preset: PresetId) -> Self {
        Self {
            project: ProjectSection {
                name: project_name.into(),
                schema_version: 1,
            },
            theme: ThemeSection {
                preset,
                mode: preset.default_mode(),
                seed: preset.default_seed(),
                density: None,
                backdrop: preset.default_backdrop(),
                serif_headings: None,
                mono_ui: None,
                custom_name: None,
            },
            overrides: OverridesSection::default(),
            accessibility: AccessibilitySection::default(),
            components: ComponentsSection::default(),
        }
    }

    /// Parses a `norel.toml` contract using the strict zero-dependency schema v1 parser.
    pub fn from_toml(src: &str) -> Result<Self, ContractParseError> {
        let doc = toml_parse::parse_toml(src)?;
        mapping::map_doc(&doc)
    }

    /// Formats this contract into canonical `norel.toml` schema v1 text.
    #[must_use]
    pub fn to_toml(&self) -> String {
        mapping::format_toml(self)
    }

    /// Captures a resolved [`DesignPreset`] (including custom overrides) as a [`DesignContract`].
    #[must_use]
    pub fn from_preset(preset: &DesignPreset, project_name: impl Into<String>) -> Self {
        let base = DesignPreset::resolve(preset.config.clone(), preset.capabilities);
        let (s, b) = (&preset.style, &base.style);
        let card_style = (s.card_style != b.card_style).then_some(s.card_style);
        let expected_border = card_style
            .map(BorderStyle::for_card_style)
            .unwrap_or(b.border_style);
        let overrides = OverridesSection {
            shell_layout: (s.shell_layout != b.shell_layout).then_some(s.shell_layout),
            nav_style: (preset.interaction.nav_style != base.interaction.nav_style)
                .then_some(preset.interaction.nav_style),
            card_style,
            button_style: (s.button_style != b.button_style).then_some(s.button_style),
            input_style: (s.input_style != b.input_style).then_some(s.input_style),
            switch_style: (s.switch_style != b.switch_style).then_some(s.switch_style),
            border_style: (s.border_style != expected_border).then_some(s.border_style),
            card_shadow: (s.card_shadow != b.card_shadow).then_some(s.card_shadow),
            overlay_shadow: (s.overlay_shadow != b.overlay_shadow).then_some(s.overlay_shadow),
            interaction_signature: (preset.feedback.signature != base.feedback.signature)
                .then_some(preset.feedback.signature),
        };
        Self {
            project: ProjectSection {
                name: project_name.into(),
                schema_version: 1,
            },
            theme: ThemeSection {
                preset: preset.config.preset,
                mode: preset.config.mode,
                seed: preset.config.seed,
                density: preset.config.density,
                backdrop: preset.config.requested_backdrop,
                serif_headings: (s.use_serif_headings != b.use_serif_headings)
                    .then_some(s.use_serif_headings),
                mono_ui: (s.use_mono_ui != b.use_mono_ui).then_some(s.use_mono_ui),
                custom_name: preset.custom_name.clone(),
            },
            overrides,
            accessibility: AccessibilitySection::default(),
            components: ComponentsSection::default(),
        }
    }

    /// Resolves this contract into a concrete [`DesignPreset`] for host `caps`.
    #[must_use]
    pub fn to_preset(&self, caps: PlatformCapabilities) -> DesignPreset {
        let mut config = DesignConfig::for_preset(self.theme.preset);
        config.mode = self.theme.mode;
        config.seed = self.theme.seed;
        config.density = self.theme.density;
        config.requested_backdrop = self.theme.backdrop;

        let mut builder = DesignPresetBuilder::from_preset(self.theme.preset, config, caps);
        let ov = &self.overrides;
        apply_opt!(
            builder,
            self.theme.custom_name.clone() => name,
            ov.shell_layout => shell_layout,
            ov.nav_style => nav_style,
            ov.card_style => card_style,
            ov.button_style => button_style,
            ov.input_style => input_style,
            ov.switch_style => switch_style,
            ov.border_style => border_style,
            ov.card_shadow => card_shadow,
            ov.overlay_shadow => overlay_shadow,
            ov.interaction_signature => interaction_signature,
            self.theme.serif_headings => typography_serif,
            self.theme.mono_ui => mono_ui,
        );
        builder.build()
    }

    /// Audits this contract against WCAG contrast, focus-ring, backdrop, and component rules.
    #[must_use]
    pub fn validate(&self, caps: PlatformCapabilities) -> ContractValidationReport {
        validator::validate_contract(self, caps)
    }
}

/// Machine-readable classification for [`ContractParseError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ContractParseErrorKind {
    Syntax,
    UnknownSection,
    UnknownKey,
    DuplicateSection,
    DuplicateKey,
    TypeMismatch,
    InvalidValue,
    MissingRequired,
    ConflictingKeys,
    UnsupportedSchema,
}

/// Actionable parse error carrying 1-based line number (`0` for document-level missing fields).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ContractParseError {
    pub line: usize,
    pub kind: ContractParseErrorKind,
    pub message: String,
}

impl ContractParseError {
    pub(crate) fn new(line: usize, kind: ContractParseErrorKind, msg: impl Into<String>) -> Self {
        Self {
            line,
            kind,
            message: msg.into(),
        }
    }

    fn missing(msg: impl Into<String>) -> Self {
        Self::new(0, ContractParseErrorKind::MissingRequired, msg)
    }

    fn bad_val(line: usize, field: &str, reason: impl Into<String>) -> Self {
        let msg = format!("invalid `{field}`: {}", reason.into());
        Self::new(line, ContractParseErrorKind::InvalidValue, msg)
    }

    fn mismatch(e: &toml_parse::TomlEntry, exp: &str) -> Self {
        let msg = format!(
            "key `{}` expects {exp}, found {}",
            e.key,
            e.value.kind_name()
        );
        Self::new(e.line, ContractParseErrorKind::TypeMismatch, msg)
    }

    fn unknown_sec(line: usize, got: &str, legal: &str) -> Self {
        let hint = toml_parse::closest_match(got, legal.split(' '))
            .map_or_else(String::new, |s| format!("; did you mean `[{s}]`?"));
        let msg = format!("unknown section `[{got}]`{hint}");
        Self::new(line, ContractParseErrorKind::UnknownSection, msg)
    }

    fn unknown_k(e: &toml_parse::TomlEntry, sec: &str, legal: &str) -> Self {
        let hint = toml_parse::closest_match(&e.key, legal.split(' '))
            .map_or_else(String::new, |s| format!("; did you mean `{s}`?"));
        let msg = format!("unknown key `{}` in `[{sec}]`{hint}", e.key);
        Self::new(e.line, ContractParseErrorKind::UnknownKey, msg)
    }
}

impl fmt::Display for ContractParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "norel.toml:{}: {:?}: {}",
            self.line, self.kind, self.message
        )
    }
}

impl std::error::Error for ContractParseError {}

#[cfg(test)]
mod tests;
