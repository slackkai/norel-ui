//! Unidirectional action handlers for [`StudioShell`] Inspector and demo pages.

use std::time::Instant;

use gpui_kit::component::Placement;
use gpui_kit::component::notification::{Notification, NotificationType};
use gpui_kit::{ClipboardItem, Context, Window};
use norel_design::{DesignConfig, DesignPreset, NorelScope, PresetId, SeedColor, SurfacePolicy};
use norel_ui::{NorelRoot, apply_design_preset};

use super::StudioShell;
use crate::cli::{PatternsPage, StudioPage};
use crate::inspector::{InspectorAction, sync_code_contract_for_page};
use crate::overlays::{open_studio_dialog, open_studio_sheet};
use crate::pages::DemoAction;

impl StudioShell {
    pub(super) fn navigate_to_page(&mut self, page: StudioPage, cx: &mut Context<Self>) {
        if self.active_page == page {
            return;
        }
        self.active_page = page;
        self.page_transition_started = Some(Instant::now());
        sync_code_contract_for_page(&mut self.inspector.code, page.meta().slug);
        cx.notify();
    }

    pub(super) fn apply_config(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.demo.mixer.active_custom_applied = false;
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
        if self.inspector.config.preset == preset_id && !self.demo.mixer.active_custom_applied {
            return;
        }
        let prev_reduce = self.inspector.config.reduce_motion;
        let mut next = DesignConfig::for_preset(preset_id);
        next.reduce_motion = prev_reduce;
        self.inspector.config = next;
        self.inspector.custom_seed_error = None;
        self.sync_custom_seed_input_from_config(window, cx);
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
            InspectorAction::SetSeed(seed) => self.set_seed(seed, true, window, cx),
            InspectorAction::ApplyCustomSeedHex(rgb) => {
                self.set_seed(SeedColor::Custom(rgb), false, window, cx)
            }
            InspectorAction::SetMode(mode) => self.set_mode(mode, window, cx),
            InspectorAction::SetBackdrop(cap) => self.set_backdrop(cap, window, cx),
            InspectorAction::SetDensity(density) => self.set_density(density, window, cx),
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
            InspectorAction::SetRightTab(_)
            | InspectorAction::ToggleShowAllComponents
            | InspectorAction::SelectCodeComponent(_)
            | InspectorAction::SetCodeView(_)
            | InspectorAction::CopyCodeContract => {
                self.handle_code_contract_action(action, window, cx);
            }
            InspectorAction::ResetDefaults => self.reset_preset_defaults(window, cx),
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
            | DemoAction::SignaturePadClicked(_)
            | DemoAction::SetNorelSwitchDefault(_)
            | DemoAction::SetNorelSwitchOverride(_)
            | DemoAction::SetSwitchLabStyle(_, _)
            | DemoAction::ToggleExpandLab
            | DemoAction::SetMotionTab(_)
            | DemoAction::SetReduceMotionMode(_) => {
                self.handle_motion_demo_action(action, window, cx);
            }
            DemoAction::SelectPresetFromMaterials(_)
            | DemoAction::SelectBackdropFromMaterials(_)
            | DemoAction::SetListsProgress(_)
            | DemoAction::ToggleListsSkeleton(_)
            | DemoAction::ToggleListsEmptyDemo(_)
            | DemoAction::CycleListsSort(_)
            | DemoAction::ListsRowAction(_)
            | DemoAction::ToggleLayoutStackNarrow(_)
            | DemoAction::ToggleLayoutAccordion(_)
            | DemoAction::CycleLayoutNestedScope => {
                self.handle_slice1_demo_action(action, window, cx);
            }
            DemoAction::SetControlsSegment(_)
            | DemoAction::SetControlsRadio(_)
            | DemoAction::SetControlsStepper(_)
            | DemoAction::ToggleControlsFieldError(_)
            | DemoAction::SetNavNorelTab(_, _)
            | DemoAction::SetNavBreadcrumbDepth(_)
            | DemoAction::ToggleListsChipSelected(_)
            | DemoAction::RemoveListsChipTag(_)
            | DemoAction::ResetListsChipTags
            | DemoAction::ToggleListsProgressIndeterminate(_)
            | DemoAction::SelectListsDemoRow(_)
            | DemoAction::SetOverlaysCalloutDismissed(_) => {
                self.handle_slice2_demo_action(action, cx);
            }
            DemoAction::ControlTriggered(_)
            | DemoAction::SetSwitchPrimary(_)
            | DemoAction::SetSwitchNotifications(_)
            | DemoAction::SetControlsNorelSwitch(_)
            | DemoAction::ControlsFeedbackClicked
            | DemoAction::SetCheckboxStrict(_)
            | DemoAction::SetCheckboxTelemetry(_)
            | DemoAction::CycleCheckboxMixed
            | DemoAction::SetTabSegmented(_)
            | DemoAction::SetTabPill(_)
            | DemoAction::SetTabUnderline(_) => {
                self.handle_controls_demo_action(action, cx);
            }
            DemoAction::SetMixerBasePreset(_)
            | DemoAction::SetMixerCardStyle(_)
            | DemoAction::SetMixerButtonStyle(_)
            | DemoAction::SetMixerSignature(_)
            | DemoAction::ToggleMixerSerif(_)
            | DemoAction::SetMixerMode(_)
            | DemoAction::ApplyCustomMixerTheme
            | DemoAction::ResetCustomMixerTheme
            | DemoAction::ToggleNestedTactileSwitch(_)
            | DemoAction::ToggleNestedPaperSwitch(_) => {
                self.handle_slice3_demo_action(action, window, cx);
            }
            DemoAction::SetDesktopPage(_)
            | DemoAction::SetDesktopRating(_)
            | DemoAction::ToggleDockCloseButtons(_)
            | DemoAction::SetListsFaqOpen(_) => {
                self.handle_slice4b_demo_action(action, window, cx);
            }
            DemoAction::CycleLocalScopePreview => self.cycle_local_scope_preview(cx),
            DemoAction::OpenStudioDialog => self.trigger_dialog(window, cx),
            DemoAction::OpenStudioSheet(place) => self.trigger_sheet(place, window, cx),
            DemoAction::PushNotification(kind) => self.push_demo_notification(kind, window, cx),
        }
    }

    fn handle_controls_demo_action(&mut self, action: DemoAction, cx: &mut Context<Self>) {
        match action {
            DemoAction::ControlTriggered(msg) => self.demo.last_control_event = msg,
            DemoAction::SetSwitchPrimary(v) => {
                self.demo.switch_primary = v;
                self.demo.last_control_event = format!("Switch changed: live sync = {v}").into();
            }
            DemoAction::SetSwitchNotifications(v) => {
                self.demo.switch_notifications = v;
                self.demo.last_control_event =
                    format!("Switch changed: notifications = {v}").into();
            }
            DemoAction::SetControlsNorelSwitch(v) => {
                self.demo.controls_norel_switch = v;
                self.demo.last_control_event =
                    format!("NorelSwitch toggled: elastic/precision = {v}").into();
            }
            DemoAction::ControlsFeedbackClicked => {
                self.demo.controls_feedback_clicks =
                    self.demo.controls_feedback_clicks.saturating_add(1);
                self.demo.last_control_event = format!(
                    "NorelFeedbackLayer clicked (#{})",
                    self.demo.controls_feedback_clicks
                )
                .into();
            }
            DemoAction::SetCheckboxStrict(v) => self.demo.checkbox_strict = v,
            DemoAction::SetCheckboxTelemetry(v) => self.demo.checkbox_telemetry = v,
            DemoAction::CycleCheckboxMixed => self.demo.checkbox_mixed = !self.demo.checkbox_mixed,
            DemoAction::SetTabSegmented(idx) => self.demo.tab_segmented = idx,
            DemoAction::SetTabPill(idx) => self.demo.tab_pill = idx,
            DemoAction::SetTabUnderline(idx) => self.demo.tab_underline = idx,
            _ => {}
        }
        cx.notify();
    }

    fn handle_slice1_demo_action(
        &mut self,
        action: DemoAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            DemoAction::SelectPresetFromMaterials(id) => return self.set_preset(id, window, cx),
            DemoAction::SelectBackdropFromMaterials(cap) => {
                return self.set_backdrop(cap, window, cx);
            }
            DemoAction::SetListsProgress(val) => self.demo.set_lists_progress(val),
            DemoAction::ToggleListsSkeleton(animated) => {
                self.demo.lists_skeleton_animated = animated
            }
            DemoAction::ToggleListsEmptyDemo(empty) => self.demo.lists_empty_demo = empty,
            DemoAction::CycleListsSort(col) => self.demo.cycle_lists_sort(col),
            DemoAction::ListsRowAction(msg) => self.demo.lists_last_action = msg,
            DemoAction::ToggleLayoutStackNarrow(stack) => self.demo.layout_stack_narrow = stack,
            DemoAction::ToggleLayoutAccordion(idx) => self.demo.toggle_layout_accordion(idx),
            DemoAction::CycleLayoutNestedScope => self.demo.cycle_layout_nested_scope(),
            _ => return,
        }
        cx.notify();
    }

    fn handle_slice2_demo_action(&mut self, action: DemoAction, cx: &mut Context<Self>) {
        match action {
            DemoAction::SetControlsSegment(val) => {
                self.demo.last_control_event = format!("Segmented control: {val}").into();
                self.demo.controls_segment = val;
            }
            DemoAction::SetControlsRadio(val) => {
                self.demo.last_control_event = format!("Radio group selected: {val}").into();
                self.demo.controls_radio = val;
            }
            DemoAction::SetControlsStepper(val) => {
                self.demo.controls_stepper_value = val;
                self.demo.last_control_event = format!("Stepper value: {val:.1}").into();
            }
            DemoAction::ToggleControlsFieldError(show) => {
                self.demo.controls_field_show_error = show;
                self.demo.last_control_event =
                    format!("Field validation error preview: {show}").into();
            }
            DemoAction::SetNavNorelTab(idx, tab) => self.demo.set_nav_norel_tab(idx, tab),
            DemoAction::SetNavBreadcrumbDepth(depth) => self.demo.set_nav_breadcrumb_depth(depth),
            DemoAction::ToggleListsChipSelected(idx) => self.demo.toggle_lists_chip_selected(idx),
            DemoAction::RemoveListsChipTag(tag) => {
                self.demo.remove_lists_chip_tag(&tag);
                self.demo.lists_last_action = format!("Removed tag chip: {tag}").into();
            }
            DemoAction::ResetListsChipTags => {
                self.demo.reset_lists_chip_tags();
                self.demo.lists_last_action = "Restored default tag chips".into();
            }
            DemoAction::ToggleListsProgressIndeterminate(indeterminate) => {
                self.demo.lists_progress_indeterminate = indeterminate;
            }
            DemoAction::SelectListsDemoRow(idx) => {
                self.demo.lists_selected_row = idx;
                self.demo.lists_last_action = format!("Selected list row #{}", idx + 1).into();
            }
            DemoAction::SetOverlaysCalloutDismissed(dismissed) => {
                self.demo.overlays_callout_dismissed = dismissed;
                self.demo.last_overlay_status = if dismissed {
                    "Dismissed dismissible NorelCallout".into()
                } else {
                    "Restored dismissible NorelCallout".into()
                };
            }
            _ => {}
        }
        cx.notify();
    }

    fn handle_motion_demo_action(
        &mut self,
        action: DemoAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            DemoAction::ToggleSpringImpulse => self.demo.spring_impulse = !self.demo.spring_impulse,
            DemoAction::RipplePresetClicked => {
                self.demo.ripple_preset_clicks = self.demo.ripple_preset_clicks.saturating_add(1);
            }
            DemoAction::RippleOverrideClicked => {
                self.demo.ripple_override_clicks =
                    self.demo.ripple_override_clicks.saturating_add(1);
            }
            DemoAction::RippleAsymmetricClicked => {
                self.demo.ripple_asymmetric_clicks =
                    self.demo.ripple_asymmetric_clicks.saturating_add(1);
            }
            DemoAction::SignaturePadClicked(sig) => self.demo.record_signature_click(sig),
            DemoAction::SetNorelSwitchDefault(v) => self.demo.norel_switch_default = v,
            DemoAction::SetNorelSwitchOverride(v) => self.demo.norel_switch_override = v,
            DemoAction::SetSwitchLabStyle(style, checked) => {
                self.demo.set_switch_lab_checked(style, checked);
            }
            DemoAction::ToggleExpandLab => self.demo.expand_lab_open = !self.demo.expand_lab_open,
            DemoAction::SetMotionTab(idx) => self.demo.motion_tab = idx,
            DemoAction::SetReduceMotionMode(mode) => {
                self.inspector.config.reduce_motion = mode;
                self.apply_config(window, cx);
                return;
            }
            _ => return,
        }
        cx.notify();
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
