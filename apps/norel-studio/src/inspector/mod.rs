//! Collapsible right-hand Design System Inspector implementing `phase1-contracts.md` §4.2.

mod sections;

use std::rc::Rc;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    App, Div, FontWeight, InteractiveElement as _, ParentElement as _, Pixels, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use norel_design::{
    Density, DesignConfig, DesignPreset, NorelScope, PlatformCapabilities, PresetId,
    ReduceMotionMode, SeedColor, SurfacePolicy, ThemeMode,
};

use crate::theme_ext::{button_radius, color_with_alpha, rgba_hsla};

/// Active code export format inside the collapsible Inspector drawer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeExportTab {
    Json,
    RustSnippet,
}

/// Right-hand collapsible Inspector state matching `phase1-contracts.md` §4.2.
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

fn format_seed_label(seed: SeedColor) -> SharedString {
    format!("{} {}", seed.label(), seed.color().to_hex_rgb()).into()
}

/// Unidirectional actions emitted by Inspector controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorAction {
    SetPreset(PresetId),
    SetSeed(SeedColor),
    SetMode(ThemeMode),
    SetDensity(Density),
    SetReduceMotion(ReduceMotionMode),
    ToggleExportDrawer,
    SetExportTab(CodeExportTab),
    CopyExport,
    ResetDefaults,
    ClosePanel,
}

/// Callback type for Inspector mutations.
pub type InspectorHandler = Rc<dyn Fn(InspectorAction, &mut Window, &mut App)>;

/// Renders the right-hand collapsible Design System Inspector pane.
pub fn render_inspector(
    state: &InspectorState,
    preset: &DesignPreset,
    mono_font: &SharedString,
    width: Pixels,
    effective_reduced_motion: bool,
    on_action: InspectorHandler,
) -> Div {
    let colors = &preset.style.colors;
    let is_hairline = matches!(preset.style.surface_policy, SurfacePolicy::Hairline);
    let border_color = if is_hairline {
        rgba_hsla(colors.outline_variant)
    } else {
        color_with_alpha(colors.outline_variant, 0.35)
    };

    let body = v_flex()
        .id("studio-inspector-scroll")
        .flex_1()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .px(px(14.0))
        .py(px(14.0))
        .gap(px(16.0))
        .overflow_y_scroll()
        .child(sections::render_preset_section(
            state,
            preset,
            on_action.clone(),
        ))
        .child(sections::render_seed_section(
            state,
            preset,
            mono_font,
            on_action.clone(),
        ))
        .child(sections::render_mode_section(
            state,
            preset,
            on_action.clone(),
        ))
        .child(sections::render_density_section(
            state,
            preset,
            on_action.clone(),
        ))
        .child(sections::render_motion_section(
            state,
            preset,
            effective_reduced_motion,
            on_action.clone(),
        ))
        .child(sections::render_export_section(
            state,
            preset,
            mono_font,
            on_action.clone(),
        ));

    v_flex()
        .w(width)
        .min_w(width)
        .max_w(width)
        .h_full()
        .min_h(px(0.0))
        .bg(rgba_hsla(colors.surfaces.surface_container_low))
        .border_l_1()
        .border_color(border_color)
        .overflow_hidden()
        .child(render_inspector_header(preset, on_action.clone()))
        .child(body)
        .child(render_inspector_footer(preset, on_action))
}

fn render_inspector_header(preset: &DesignPreset, on_action: InspectorHandler) -> Div {
    let colors = &preset.style.colors;
    h_flex()
        .w_full()
        .h(px(38.0))
        .px(px(14.0))
        .justify_between()
        .items_center()
        .border_b_1()
        .border_color(color_with_alpha(colors.outline_variant, 0.6))
        .child(
            div()
                .text_size(px(preset.style.typography.body_px))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_hsla(colors.on_surface))
                .child("Inspector"),
        )
        .child(
            Button::new("inspector-close-btn")
                .ghost()
                .xsmall()
                .icon(IconName::WindowClose)
                .on_click(move |_, window, cx| on_action(InspectorAction::ClosePanel, window, cx)),
        )
}

fn render_inspector_footer(preset: &DesignPreset, on_action: InspectorHandler) -> Div {
    let colors = &preset.style.colors;
    div()
        .w_full()
        .px(px(14.0))
        .py(px(10.0))
        .border_t_1()
        .border_color(color_with_alpha(colors.outline_variant, 0.6))
        .child(
            Button::new("inspector-reset-btn")
                .w_full()
                .small()
                .outline()
                .rounded(button_radius(preset))
                .label("Reset to Preset Defaults")
                .on_click(move |_, window, cx| {
                    on_action(InspectorAction::ResetDefaults, window, cx)
                }),
        )
}

pub(super) fn render_segmented_row(
    id_prefix: &'static str,
    items: &[(&'static str, bool, InspectorAction)],
    preset: &DesignPreset,
    on_action: InspectorHandler,
) -> Div {
    let colors = &preset.style.colors;
    let outer_radius = px(preset.style.radius.md.min(12.0));
    let inner_radius = px((preset.style.radius.md - 2.0).clamp(3.0, 10.0));

    let mut row = h_flex()
        .w_full()
        .min_w(px(0.0))
        .p(px(3.0))
        .gap(px(2.0))
        .rounded(outer_radius)
        .bg(rgba_hsla(colors.surfaces.surface_container_high));

    for (idx, &(label, active, action)) in items.iter().enumerate() {
        let handler = on_action.clone();
        let (bg, fg, weight) = if active {
            if matches!(preset.id, PresetId::Tonal) {
                (
                    rgba_hsla(colors.secondary_container),
                    rgba_hsla(colors.on_secondary_container),
                    FontWeight::SEMIBOLD,
                )
            } else {
                (
                    rgba_hsla(colors.surfaces.surface),
                    rgba_hsla(colors.on_surface),
                    FontWeight::SEMIBOLD,
                )
            }
        } else {
            (
                color_with_alpha(colors.surfaces.surface_container_high, 0.0),
                rgba_hsla(colors.on_surface_muted),
                FontWeight::NORMAL,
            )
        };

        let mut btn = div()
            .id((id_prefix, idx))
            .flex_1()
            .min_w(px(0.0))
            .h(px(26.0))
            .px(px(4.0))
            .rounded(inner_radius)
            .bg(bg)
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_center()
            .on_click(move |_, window, cx| handler(action, window, cx))
            .child(
                div()
                    .min_w(px(0.0))
                    .text_size(px(11.5))
                    .font_weight(weight)
                    .text_color(fg)
                    .whitespace_nowrap()
                    .child(label),
            );

        if active && matches!(preset.id, PresetId::Precision) {
            btn = btn
                .border_1()
                .border_color(rgba_hsla(colors.outline_variant));
        }

        row = row.child(btn);
    }

    row
}

pub(super) fn section_title(text: &'static str, preset: &DesignPreset) -> Div {
    div()
        .text_size(px(preset.style.typography.caption_px))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgba_hsla(preset.style.colors.on_surface_muted))
        .child(text)
}

#[cfg(test)]
mod tests {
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

        // Mutating config while drawer is closed keeps cached_export_text empty.
        state.config.seed = SeedColor::Sage;
        state.refresh_derived_cache();
        assert!(state.cached_export_text.is_empty());
        assert!(state.cached_seed_label.contains("Sage"));

        // Opening drawer populates cached JSON; switching tab refreshes to Rust snippet.
        state.toggle_export_drawer();
        assert!(state.show_export_drawer);
        assert!(state.export_drawer_ever_opened);
        assert!(state.cached_export_text.contains("\"preset\": \"tonal\""));
        assert!(state.cached_export_text.contains("\"seed\": \"sage\""));

        state.set_export_tab(CodeExportTab::RustSnippet);
        assert!(state.cached_export_text.contains("DesignConfig"));

        // Mutating config while open updates cached_export_text immediately.
        state.config.preset = PresetId::Precision;
        state.refresh_derived_cache();
        assert!(state.cached_export_text.contains("Precision"));
    }
}
