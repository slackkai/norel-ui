//! Unidirectional action handlers for [`StudioShell`] Inspector and demo pages.

use gpui_kit::component::Placement;
use gpui_kit::component::notification::{Notification, NotificationType};
use gpui_kit::{ClipboardItem, Context, Window};
use norel_design::{DesignConfig, DesignPreset, NorelScope, PresetId, SurfacePolicy};
use norel_ui::{NorelRoot, apply_design_preset};

use super::StudioShell;
use crate::cli::{PatternsPage, StudioPage};
use crate::inspector::InspectorAction;
use crate::overlays::{open_studio_dialog, open_studio_sheet};
use crate::pages::DemoAction;

impl StudioShell {
    pub(super) fn apply_config(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.inspector.refresh_derived_cache();
        let preset =
            DesignPreset::resolve(self.inspector.config.clone(), self.inspector.capabilities);
        apply_design_preset(preset, Some(window), cx);
        cx.notify();
    }

    pub(super) fn set_preset(
        &mut self,
        preset_id: PresetId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.inspector.config.preset == preset_id {
            return;
        }
        let prev_mode = self.inspector.config.mode;
        let prev_reduce = self.inspector.config.reduce_motion;
        let mut next = DesignConfig::for_preset(preset_id);
        next.mode = prev_mode;
        next.reduce_motion = prev_reduce;
        self.inspector.config = next;
        self.apply_config(window, cx);
    }

    pub(super) fn handle_inspector_action(
        &mut self,
        action: InspectorAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            InspectorAction::SetPreset(id) => self.set_preset(id, window, cx),
            InspectorAction::SetSeed(seed) => {
                self.inspector.config.seed = seed;
                self.apply_config(window, cx);
            }
            InspectorAction::SetMode(mode) => {
                self.inspector.config.mode = mode;
                self.apply_config(window, cx);
            }
            InspectorAction::SetDensity(density) => {
                self.inspector.config.density = Some(density);
                self.apply_config(window, cx);
            }
            InspectorAction::SetReduceMotion(mode) => {
                self.inspector.config.reduce_motion = mode;
                self.apply_config(window, cx);
            }
            InspectorAction::ToggleExportDrawer => {
                self.inspector.toggle_export_drawer();
                cx.notify();
            }
            InspectorAction::SetExportTab(tab) => {
                self.inspector.set_export_tab(tab);
                cx.notify();
            }
            InspectorAction::CopyExport => {
                let text = self.inspector.active_export_text();
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                NorelRoot::push_notification(
                    Notification::success("Copied configuration to clipboard.")
                        .title("Export Copied"),
                    window,
                    cx,
                );
            }
            InspectorAction::ResetDefaults => {
                self.inspector.config.reset_to_preset_defaults();
                self.apply_config(window, cx);
                NorelRoot::push_notification(
                    Notification::info("Restored preset default tokens.").title("Inspector Reset"),
                    window,
                    cx,
                );
            }
            InspectorAction::ClosePanel => {
                self.inspector.open = false;
                cx.notify();
            }
        }
    }

    pub(super) fn handle_demo_action(
        &mut self,
        action: DemoAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            DemoAction::ToggleSpringImpulse
            | DemoAction::RipplePresetClicked
            | DemoAction::RippleOverrideClicked
            | DemoAction::RippleAsymmetricClicked
            | DemoAction::SetNorelSwitchDefault(_)
            | DemoAction::SetNorelSwitchOverride(_)
            | DemoAction::ToggleExpandLab
            | DemoAction::SetMotionTab(_)
            | DemoAction::SetReduceMotionMode(_) => {
                self.handle_motion_demo_action(action, window, cx);
            }
            DemoAction::ControlTriggered(msg) => {
                self.demo.last_control_event = msg;
                cx.notify();
            }
            DemoAction::SetSwitchPrimary(v) => {
                self.demo.switch_primary = v;
                self.demo.last_control_event = format!("Switch changed: live sync = {v}").into();
                cx.notify();
            }
            DemoAction::SetSwitchNotifications(v) => {
                self.demo.switch_notifications = v;
                self.demo.last_control_event =
                    format!("Switch changed: notifications = {v}").into();
                cx.notify();
            }
            DemoAction::SetControlsNorelSwitch(v) => {
                self.demo.controls_norel_switch = v;
                self.demo.last_control_event =
                    format!("NorelSwitch toggled: elastic/precision = {v}").into();
                cx.notify();
            }
            DemoAction::ControlsFeedbackClicked => {
                self.demo.controls_feedback_clicks =
                    self.demo.controls_feedback_clicks.saturating_add(1);
                self.demo.last_control_event = format!(
                    "NorelFeedbackLayer clicked (#{})",
                    self.demo.controls_feedback_clicks
                )
                .into();
                cx.notify();
            }
            DemoAction::SetCheckboxStrict(v) => {
                self.demo.checkbox_strict = v;
                cx.notify();
            }
            DemoAction::SetCheckboxTelemetry(v) => {
                self.demo.checkbox_telemetry = v;
                cx.notify();
            }
            DemoAction::CycleCheckboxMixed => {
                self.demo.checkbox_mixed = !self.demo.checkbox_mixed;
                cx.notify();
            }
            DemoAction::SetTabSegmented(idx) => {
                self.demo.tab_segmented = idx;
                cx.notify();
            }
            DemoAction::SetTabPill(idx) => {
                self.demo.tab_pill = idx;
                cx.notify();
            }
            DemoAction::SetTabUnderline(idx) => {
                self.demo.tab_underline = idx;
                cx.notify();
            }
            DemoAction::CycleLocalScopePreview => self.cycle_local_scope_preview(cx),
            DemoAction::OpenStudioDialog => self.trigger_dialog(window, cx),
            DemoAction::OpenStudioSheet(place) => self.trigger_sheet(place, window, cx),
            DemoAction::PushNotification(kind) => self.push_demo_notification(kind, window, cx),
        }
    }

    fn handle_motion_demo_action(
        &mut self,
        action: DemoAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            DemoAction::ToggleSpringImpulse => {
                self.demo.spring_impulse = !self.demo.spring_impulse;
                cx.notify();
            }
            DemoAction::RipplePresetClicked => {
                self.demo.ripple_preset_clicks = self.demo.ripple_preset_clicks.saturating_add(1);
                cx.notify();
            }
            DemoAction::RippleOverrideClicked => {
                self.demo.ripple_override_clicks =
                    self.demo.ripple_override_clicks.saturating_add(1);
                cx.notify();
            }
            DemoAction::RippleAsymmetricClicked => {
                self.demo.ripple_asymmetric_clicks =
                    self.demo.ripple_asymmetric_clicks.saturating_add(1);
                cx.notify();
            }
            DemoAction::SetNorelSwitchDefault(v) => {
                self.demo.norel_switch_default = v;
                cx.notify();
            }
            DemoAction::SetNorelSwitchOverride(v) => {
                self.demo.norel_switch_override = v;
                cx.notify();
            }
            DemoAction::ToggleExpandLab => {
                self.demo.expand_lab_open = !self.demo.expand_lab_open;
                cx.notify();
            }
            DemoAction::SetMotionTab(idx) => {
                self.demo.motion_tab = idx;
                cx.notify();
            }
            DemoAction::SetReduceMotionMode(mode) => {
                self.inspector.config.reduce_motion = mode;
                self.apply_config(window, cx);
            }
            _ => {}
        }
    }

    fn cycle_local_scope_preview(&mut self, cx: &mut Context<Self>) {
        self.inspector.local_scope_preview = match self.inspector.local_scope_preview.surface_policy
        {
            None => NorelScope::new()
                .with_surface_policy(SurfacePolicy::Hairline)
                .with_radius(4.0)
                .with_border(true),
            Some(SurfacePolicy::Hairline) => NorelScope::new()
                .with_surface_policy(SurfacePolicy::TonalElevation)
                .with_radius(20.0)
                .with_border(false),
            Some(_) => NorelScope::new(),
        };
        cx.notify();
    }

    pub(super) fn trigger_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.demo.overlay_counter += 1;
        if matches!(
            self.active_page,
            StudioPage::Patterns(PatternsPage::MiniWorkbench)
        ) {
            let wb = self.patterns.ensure_workbench(window, cx);
            wb.update(cx, |wb, cx| wb.open_action_dialog(window, cx));
        } else {
            open_studio_dialog(window, cx);
        }
        self.demo.last_overlay_status =
            format!("Opened managed Dialog (#{})", self.demo.overlay_counter).into();
        cx.notify();
    }

    pub(super) fn trigger_sheet(
        &mut self,
        placement: Placement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.demo.overlay_counter += 1;
        if matches!(
            self.active_page,
            StudioPage::Patterns(PatternsPage::MiniWorkbench)
        ) && matches!(placement, Placement::Right)
        {
            let wb = self.patterns.ensure_workbench(window, cx);
            wb.update(cx, |wb, cx| wb.open_inspector_sheet(window, cx));
        } else {
            open_studio_sheet(placement, window, cx);
        }
        self.demo.last_overlay_status = format!(
            "Opened scroll-guarded Sheet (#{})",
            self.demo.overlay_counter
        )
        .into();
        cx.notify();
    }

    fn push_demo_notification(
        &mut self,
        kind: NotificationType,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.demo.overlay_counter += 1;
        let idx = self.demo.overlay_counter;
        let (title, msg) = match kind {
            NotificationType::Info => (
                "System Info",
                format!("Telemetry snapshot #{idx} captured."),
            ),
            NotificationType::Success => (
                "Preset Applied",
                format!("Synchronized tokens across 6 channels (#{idx})."),
            ),
            NotificationType::Warning => (
                "Density Notice",
                format!("Narrow viewport detected; adaptive collapse ready (#{idx})."),
            ),
            NotificationType::Error => (
                "Simulated Error",
                format!("Example error notification rendered by NotificationList (#{idx})."),
            ),
        };
        NorelRoot::push_notification(
            Notification::new()
                .title(title)
                .message(msg)
                .with_type(kind),
            window,
            cx,
        );
        self.demo.last_overlay_status = format!("Dispatched {title} toast (#{idx})").into();
        cx.notify();
    }
}
