//! Command palette invocation, keyboard action handlers, and shared shell mutators for
//! [`super::StudioShell`].

use gpui_kit::component::notification::Notification;
use gpui_kit::{Context, Focusable as _, Window};
use norel_design::{BackdropCapability, CommandId, Density, SeedColor, ThemeMode};
use norel_ui::{NorelRoot, active_design_preset};

use super::StudioShell;
use crate::commands::{
    StudioCommandIntent, build_palette_command_registry, resolve_studio_command,
};
use crate::theme_ext::next_preset;

impl StudioShell {
    /// Opens the modal [`norel_ui::NorelCommandPalette`] populated with all Studio commands.
    pub(super) fn open_command_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let weak = cx.weak_entity();
        NorelRoot::open_command_palette(
            build_palette_command_registry(),
            "Search pages, presets, modes, backdrops, commands...",
            move |cmd_id, window, cx| {
                let id = cmd_id.clone();
                let _ = weak.update(cx, |this, cx| {
                    this.execute_studio_command(&id, window, cx);
                });
            },
            window,
            cx,
        );
    }

    pub(super) fn execute_studio_command(
        &mut self,
        id: &CommandId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(intent) = resolve_studio_command(id) else {
            return;
        };
        match intent {
            StudioCommandIntent::NavigatePage(page) => self.navigate_to_page(page, cx),
            StudioCommandIntent::SetPreset(preset) => self.set_preset(preset, window, cx),
            StudioCommandIntent::CyclePreset => self.cycle_preset(window, cx),
            StudioCommandIntent::SetMode(mode) => self.set_mode(mode, window, cx),
            StudioCommandIntent::CycleThemeMode => self.cycle_theme_mode(window, cx),
            StudioCommandIntent::SetBackdrop(cap) => self.set_backdrop(cap, window, cx),
            StudioCommandIntent::SetSeed(seed) => self.set_seed(seed, true, window, cx),
            StudioCommandIntent::SetDensity(density) => self.set_density(density, window, cx),
            StudioCommandIntent::ToggleInspector => self.toggle_inspector(cx),
            StudioCommandIntent::ToggleCodeContract => self.toggle_code_contract(cx),
            StudioCommandIntent::ShowNorelToml => self.open_norel_toml_view(cx),
            StudioCommandIntent::ToggleSidebar => self.toggle_sidebar(window, cx),
            StudioCommandIntent::FocusNavSearch => self.focus_nav_search(window, cx),
            StudioCommandIntent::CloseInspector => {
                if self.inspector.open {
                    self.inspector.open = false;
                    cx.notify();
                }
            }
            StudioCommandIntent::ResetPresetDefaults => self.reset_preset_defaults(window, cx),
            StudioCommandIntent::OpenCommandPalette => self.open_command_palette(window, cx),
        }
    }

    pub(super) fn cycle_preset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = next_preset(self.inspector.config.preset);
        self.set_preset(next, window, cx);
    }

    pub(super) fn set_mode(
        &mut self,
        mode: ThemeMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.inspector.config.mode == mode {
            return;
        }
        self.inspector.config.mode = mode;
        self.apply_config(window, cx);
    }

    pub(super) fn cycle_theme_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = self.inspector.config.mode.cycle();
        self.set_mode(next, window, cx);
    }

    pub(super) fn set_backdrop(
        &mut self,
        backdrop: BackdropCapability,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.inspector.config.requested_backdrop == backdrop {
            return;
        }
        self.inspector.config.requested_backdrop = backdrop;
        self.apply_config(window, cx);
    }

    pub(super) fn set_seed(
        &mut self,
        seed: SeedColor,
        sync_input: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.inspector.config.seed = seed;
        self.inspector.custom_seed_error = None;
        if sync_input {
            self.sync_custom_seed_input_from_config(window, cx);
        }
        self.apply_config(window, cx);
    }

    pub(super) fn set_density(
        &mut self,
        density: Density,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.inspector.config.density = Some(density);
        self.apply_config(window, cx);
    }

    pub(super) fn toggle_inspector(&mut self, cx: &mut Context<Self>) {
        self.inspector.open = !self.inspector.open;
        cx.notify();
    }

    pub(super) fn toggle_sidebar(&mut self, window: &Window, cx: &mut Context<Self>) {
        let preset = active_design_preset(cx);
        if !preset.interaction.nav_style.supports_collapse() {
            return;
        }
        let collapsed = self.effective_nav_collapsed(&preset, window);
        self.nav_collapsed_override = Some(!collapsed);
        cx.notify();
    }

    pub(super) fn focus_nav_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let preset = active_design_preset(cx);
        if preset.interaction.nav_style.supports_collapse() {
            self.nav_collapsed_override = Some(false);
            let search = self.ensure_nav_search(window, cx);
            let handle = search.read(cx).focus_handle(cx);
            handle.focus(window, cx);
            cx.notify();
        }
    }

    pub(super) fn reset_preset_defaults(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.inspector.config.reset_to_preset_defaults();
        self.inspector.custom_seed_error = None;
        self.sync_custom_seed_input_from_config(window, cx);
        self.apply_config(window, cx);
        NorelRoot::push_notification(
            Notification::info("Restored preset default tokens.").title("Inspector Reset"),
            window,
            cx,
        );
    }
}
