//! Slice 3 Live Custom Theme Mixer and Nested `NorelScope` action handlers for [`StudioShell`].

use gpui_kit::{Context, Window};
use norel_design::ToastLevel;
use norel_ui::{NorelRoot, apply_design_preset};

use super::StudioShell;
use crate::pages::DemoAction;

impl StudioShell {
    /// Handles all 10 Slice 3 `Styles & Materials` mixer and nested-scope [`DemoAction`] variants.
    pub(super) fn handle_slice3_demo_action(
        &mut self,
        action: DemoAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            DemoAction::SetMixerBasePreset(id) => self.demo.mixer.base_preset = id,
            DemoAction::SetMixerCardStyle(style) => self.demo.mixer.card_style = style,
            DemoAction::SetMixerButtonStyle(style) => self.demo.mixer.button_style = style,
            DemoAction::SetMixerSignature(sig) => self.demo.mixer.interaction_signature = sig,
            DemoAction::ToggleMixerSerif(enabled) => self.demo.mixer.serif_headings = enabled,
            DemoAction::SetMixerMode(mode) => self.demo.mixer.mode = mode,
            DemoAction::ApplyCustomMixerTheme => {
                self.apply_custom_mixer_theme(window, cx);
                return;
            }
            DemoAction::ResetCustomMixerTheme => {
                self.reset_custom_mixer_theme(window, cx);
                return;
            }
            DemoAction::ToggleNestedTactileSwitch(checked) => {
                self.demo.mixer.nested_tactile_switch = checked;
            }
            DemoAction::ToggleNestedPaperSwitch(checked) => {
                self.demo.mixer.nested_paper_switch = checked;
            }
            _ => return,
        }
        cx.notify();
    }

    fn apply_custom_mixer_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prev_reduce = self.inspector.config.reduce_motion;
        let mut custom = self.demo.mixer.build_preset(self.inspector.capabilities);
        custom.config.reduce_motion = prev_reduce;

        let name = custom.display_name().to_owned();
        let summary = format!(
            "{} · {} ({})",
            custom.style.card_style.label(),
            custom.style.button_style.label(),
            custom.style.mode.label()
        );

        self.inspector.config = custom.config.clone();
        self.inspector.custom_seed_error = None;
        self.inspector.refresh_derived_cache();
        self.sync_custom_seed_input_from_config(window, cx);
        self.demo.mixer.active_custom_applied = true;

        apply_design_preset(custom, Some(window), cx);
        NorelRoot::push_toast(
            ToastLevel::Success,
            "Custom Theme Applied",
            format!("{name} active: {summary}."),
            window,
            cx,
        );
        cx.notify();
    }

    fn reset_custom_mixer_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.demo.mixer.active_custom_applied = false;
        self.apply_config(window, cx);
        NorelRoot::push_toast(
            ToastLevel::Info,
            "Built-in Preset Restored",
            format!(
                "Re-applied {} ({}).",
                self.inspector.config.preset.label(),
                self.inspector.config.mode.label()
            ),
            window,
            cx,
        );
    }
}
