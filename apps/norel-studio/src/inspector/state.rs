//! Inspector state container, deferred JSON/Rust code export cache, and `#RRGGBB` seed parser.

use gpui_kit::SharedString;
use norel_design::{DesignConfig, NorelScope, PlatformCapabilities, RgbaColor, SeedColor};

/// Active code export format inside the collapsible Inspector drawer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeExportTab {
    Json,
    RustSnippet,
}

/// Right-hand collapsible Inspector state matching `slice1-contracts.md` §3.2.
#[derive(Debug, Clone)]
pub struct InspectorState {
    pub open: bool,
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

    /// Refreshes derived Inspector strings after `config` mutations.
    ///
    /// Export serialization (`JSON` / `Rust`) is deferred while the export drawer is closed so
    /// window resize frames and closed-drawer edits pay zero `serde_json` cost.
    pub fn refresh_derived_cache(&mut self) {
        self.cached_seed_label = format_seed_label(self.config.seed);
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
                .unwrap_or_else(|err| format!("// JSON serialization error: {err}")),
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
    let bare = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if bare.len() != 6 {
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
        let mut state = InspectorState::new(
            true,
            DesignConfig::for_preset(PresetId::Tonal),
            PlatformCapabilities::default(),
        );
        assert!(!state.show_export_drawer);
        assert!(!state.export_drawer_ever_opened);
        assert!(state.cached_export_text.is_empty());
        assert!(state.cached_seed_label.contains("Indigo"));

        state.config.seed = SeedColor::Sage;
        state.refresh_derived_cache();
        assert!(state.cached_export_text.is_empty());
        assert!(state.cached_seed_label.contains("Sage"));

        state.toggle_export_drawer();
        assert!(state.show_export_drawer);
        assert!(state.export_drawer_ever_opened);
        assert!(state.cached_export_text.contains("\"preset\": \"tonal\""));
        assert!(state.cached_export_text.contains("\"seed\": \"sage\""));

        state.set_export_tab(CodeExportTab::RustSnippet);
        assert!(state.cached_export_text.contains("DesignConfig"));

        state.config.preset = PresetId::Atmosphere;
        state.refresh_derived_cache();
        assert!(state.cached_export_text.contains("Atmosphere"));

        state.config = DesignConfig::tactile();
        state.refresh_derived_cache();
        assert!(state.cached_seed_label.contains("Signal"));
        assert!(state.cached_export_text.contains("Tactile"));

        state.set_export_tab(CodeExportTab::Json);
        state.config = DesignConfig::swiss();
        state.refresh_derived_cache();
        assert!(state.cached_export_text.contains("\"preset\": \"swiss\""));
    }

    #[test]
    fn custom_seed_hex_parser_accepts_rrggbb_and_rejects_malformed() {
        assert_eq!(
            parse_custom_seed_hex("#1E88E5"),
            Ok(RgbaColor::from_hex(0x1E_88_E5))
        );
        assert_eq!(
            parse_custom_seed_hex("  0d9488 "),
            Ok(RgbaColor::from_hex(0x0D_94_88))
        );
        assert!(parse_custom_seed_hex("").is_err());
        assert!(parse_custom_seed_hex("#123").is_err());
        assert!(parse_custom_seed_hex("#12345G").is_err());
        assert!(parse_custom_seed_hex("#1E88E5FF").is_err());
    }
}
