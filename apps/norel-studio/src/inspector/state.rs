//! Inspector state container, Code & Contract lazy cache, deferred JSON/Rust code export cache,
//! and `#RRGGBB` seed parser.

use gpui_kit::SharedString;
use norel_design::{
    ContractValidationReport, DesignConfig, NorelScope, PlatformCapabilities, RgbaColor, SeedColor,
};

/// Active tab inside the unified right-hand Studio Inspector drawer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RightDrawerTab {
    #[default]
    Customize,
    CodeAndContract,
}

/// Active view inside the `Code & Contract` Inspector drawer tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CodeView {
    #[default]
    Rust,
    PropsA11y,
    Toml,
    Json,
}

impl CodeView {
    /// All four Code & Contract views in canonical display order.
    pub const ALL: [Self; 4] = [Self::Rust, Self::PropsA11y, Self::Toml, Self::Json];

    /// Human-readable tab label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::PropsA11y => "Props & A11y",
            Self::Toml => "norel.toml",
            Self::Json => "JSON",
        }
    }

    /// Stable lowercase slug for tab keying and CLI flags.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::PropsA11y => "props",
            Self::Toml => "toml",
            Self::Json => "json",
        }
    }

    /// Parses a CLI `--export-view` or tab slug case-insensitively.
    #[must_use]
    pub fn parse_slug(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "rust" | "rs" => Some(Self::Rust),
            "props" | "props-a11y" | "a11y" => Some(Self::PropsA11y),
            "toml" | "norel.toml" | "contract" => Some(Self::Toml),
            "json" => Some(Self::Json),
            _ => None,
        }
    }
}

/// Lazy dirty-flagged cache for the `Code & Contract` right drawer tab.
#[derive(Debug, Clone)]
pub struct CodeContractState {
    pub show_all: bool,
    pub selected_id: Option<&'static str>,
    pub view: CodeView,
    pub cached_text: SharedString,
    pub cached_report: Option<ContractValidationReport>,
    pub dirty: bool,
}

impl Default for CodeContractState {
    fn default() -> Self {
        Self {
            show_all: false,
            selected_id: None,
            view: CodeView::Rust,
            cached_text: SharedString::default(),
            cached_report: None,
            dirty: true,
        }
    }
}

/// Active code export format inside the collapsible Customize export section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeExportTab {
    Json,
    RustSnippet,
}

/// Right-hand collapsible Inspector state matching `slice1-contracts.md` §3.2 and Slice 4 §4.2.
#[derive(Debug, Clone)]
pub struct InspectorState {
    pub open: bool,
    pub right_tab: RightDrawerTab,
    pub code: CodeContractState,
    pub config: DesignConfig,
    pub capabilities: PlatformCapabilities,
    pub show_export_drawer: bool,
    pub export_drawer_ever_opened: bool,
    pub export_tab: CodeExportTab,
    pub cached_export_text: SharedString,
    pub cached_seed_label: SharedString,
    pub custom_seed_error: Option<SharedString>,
    pub local_scope_preview: NorelScope,
}

impl InspectorState {
    /// Creates an Inspector initialized from startup CLI arguments.
    #[must_use]
    pub fn new(open: bool, config: DesignConfig, capabilities: PlatformCapabilities) -> Self {
        let cached_seed_label = format_seed_label(config.seed);
        Self {
            open,
            right_tab: RightDrawerTab::Customize,
            code: CodeContractState::default(),
            config,
            capabilities,
            show_export_drawer: false,
            export_drawer_ever_opened: false,
            export_tab: CodeExportTab::Json,
            cached_export_text: SharedString::default(),
            cached_seed_label,
            custom_seed_error: None,
            local_scope_preview: NorelScope::new(),
        }
    }

    /// Refreshes derived Inspector strings and marks `Code & Contract` cache dirty after edits.
    pub fn refresh_derived_cache(&mut self) {
        self.cached_seed_label = format_seed_label(self.config.seed);
        self.code.dirty = true;
        if self.show_export_drawer {
            self.cached_export_text = self.format_export_text().into();
        }
    }

    /// Toggles the collapsible export drawer and populates `cached_export_text` on open.
    pub fn toggle_export_drawer(&mut self) {
        self.show_export_drawer = !self.show_export_drawer;
        if self.show_export_drawer {
            self.export_drawer_ever_opened = true;
            self.cached_export_text = self.format_export_text().into();
        }
    }

    /// Switches the active export format tab and refreshes the cache while open.
    pub fn set_export_tab(&mut self, tab: CodeExportTab) {
        self.export_tab = tab;
        if self.show_export_drawer {
            self.cached_export_text = self.format_export_text().into();
        }
    }

    /// Returns the currently selected export text (`JSON` or compilable `Rust` snippet).
    #[must_use]
    pub fn active_export_text(&self) -> String {
        if self.show_export_drawer && !self.cached_export_text.is_empty() {
            return self.cached_export_text.to_string();
        }
        self.format_export_text()
    }

    fn format_export_text(&self) -> String {
        match self.export_tab {
            CodeExportTab::Json => self
                .config
                .to_json_pretty()
                .unwrap_or_else(|e| format!("// JSON serialization error: {e}")),
            CodeExportTab::RustSnippet => self.config.to_rust_snippet(),
        }
    }
}

/// Validates a live `#RRGGBB` (or `RRGGBB`) custom seed hex string via [`RgbaColor::from_hex_str`].
pub fn parse_custom_seed_hex(raw: &str) -> Result<RgbaColor, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Enter #RRGGBB (e.g. #1E88E5)");
    }
    if trimmed.strip_prefix('#').unwrap_or(trimmed).len() != 6 {
        return Err("Expected 6-digit hex (#RRGGBB)");
    }
    RgbaColor::from_hex_str(trimmed)
        .map(|rgb| RgbaColor::rgb(rgb.r, rgb.g, rgb.b))
        .map_err(|_| "Invalid hex digits (expected #RRGGBB)")
}

fn format_seed_label(seed: SeedColor) -> SharedString {
    format!("{} {}", seed.label(), seed.color().to_hex_rgb()).into()
}

#[cfg(test)]
mod tests {
    use norel_design::PresetId;

    use super::*;

    #[test]
    fn export_cache_defers_serialization_while_closed_and_refreshes_on_open() {
        let caps = PlatformCapabilities::default();
        let mut s = InspectorState::new(true, DesignConfig::for_preset(PresetId::Tonal), caps);
        assert!(!s.show_export_drawer && s.cached_export_text.is_empty());
        assert!(s.cached_seed_label.contains("Indigo") && s.code.dirty);

        s.config.seed = SeedColor::Sage;
        s.refresh_derived_cache();
        assert!(s.cached_export_text.is_empty() && s.cached_seed_label.contains("Sage"));

        s.toggle_export_drawer();
        assert!(s.export_drawer_ever_opened && s.cached_export_text.contains("\"seed\": \"sage\""));

        s.set_export_tab(CodeExportTab::RustSnippet);
        s.config = DesignConfig::tactile();
        s.refresh_derived_cache();
        assert!(s.cached_seed_label.contains("Signal") && s.cached_export_text.contains("Tactile"));

        s.set_export_tab(CodeExportTab::Json);
        s.config = DesignConfig::swiss();
        s.refresh_derived_cache();
        assert!(s.cached_export_text.contains("\"preset\": \"swiss\""));
    }

    #[test]
    fn code_view_slugs_and_custom_seed_hex_parser_work() {
        for view in CodeView::ALL {
            assert_eq!(CodeView::parse_slug(view.slug()), Some(view));
        }
        assert_eq!(CodeView::parse_slug("TOML"), Some(CodeView::Toml));
        assert_eq!(CodeView::parse_slug("unknown"), None);
        assert_eq!(
            parse_custom_seed_hex("#1E88E5"),
            Ok(RgbaColor::from_hex(0x1E_88_E5))
        );
        assert_eq!(
            parse_custom_seed_hex("  0d9488 "),
            Ok(RgbaColor::from_hex(0x0D_94_88))
        );
        for bad in ["", "#123", "#12345G", "#1E88E5FF"] {
            assert!(parse_custom_seed_hex(bad).is_err());
        }
    }
}
