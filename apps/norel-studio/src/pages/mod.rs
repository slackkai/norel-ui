//! Modular 3-tier Studio pages (`Foundations`, `Components`, `Patterns`) and shared demo state.

pub mod components;
pub mod foundations;
pub mod patterns;

use std::rc::Rc;

use gpui_kit::component::Placement;
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::notification::NotificationType;
use gpui_kit::component::slider::SliderState;
use gpui_kit::{App, AppContext as _, Entity, SharedString, UniformListScrollHandle, Window};
use norel_design::ReduceMotionMode;

/// Lazily initialized GPUI entities used only on the `Components / Controls & Inputs` page.
#[derive(Clone)]
pub struct ControlsEntities {
    pub slider_state: Entity<SliderState>,
    pub text_input: Entity<InputState>,
    pub notes_textarea: Entity<TextareaState>,
}

impl ControlsEntities {
    fn new(window: &mut Window, cx: &mut App) -> Self {
        let slider_state = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .default_value(64.0)
        });
        let text_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Type English or 中文 IME text...")
                .default_value("Norel Studio · 原生组件输入验证")
        });
        let notes_textarea = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Multi-line notes with native selection and undo...")
                .rows(3)
                .default_value(
                    "Design tokens synchronize colors, radii, typography, and analytic springs.\n支持多行中英文混排、选区与快捷键编辑。",
                )
        });

        Self {
            slider_state,
            text_input,
            notes_textarea,
        }
    }
}

/// Live interactive state backing the Foundations and Components Studio pages.
pub struct StudioDemoState {
    pub spring_impulse: bool,
    pub ripple_preset_clicks: usize,
    pub ripple_override_clicks: usize,
    pub ripple_asymmetric_clicks: usize,
    pub norel_switch_default: bool,
    pub norel_switch_override: bool,
    pub expand_lab_open: bool,
    pub motion_tab: usize,
    pub switch_primary: bool,
    pub switch_notifications: bool,
    pub controls_norel_switch: bool,
    pub controls_feedback_clicks: usize,
    pub checkbox_strict: bool,
    pub checkbox_telemetry: bool,
    pub checkbox_mixed: bool,
    pub controls: Option<ControlsEntities>,
    pub last_control_event: SharedString,
    pub tab_segmented: usize,
    pub tab_pill: usize,
    pub tab_underline: usize,
    pub overlay_counter: usize,
    pub last_overlay_status: SharedString,
    pub overlay_scroll: UniformListScrollHandle,
}

impl StudioDemoState {
    /// Creates lightweight state with zero eager GPUI entity allocations.
    #[must_use]
    pub fn new() -> Self {
        Self {
            spring_impulse: false,
            ripple_preset_clicks: 0,
            ripple_override_clicks: 0,
            ripple_asymmetric_clicks: 0,
            norel_switch_default: true,
            norel_switch_override: true,
            expand_lab_open: true,
            motion_tab: 0,
            switch_primary: true,
            switch_notifications: false,
            controls_norel_switch: true,
            controls_feedback_clicks: 0,
            checkbox_strict: true,
            checkbox_telemetry: false,
            checkbox_mixed: false,
            controls: None,
            last_control_event: "Ready — interact with any control above".into(),
            tab_segmented: 0,
            tab_pill: 1,
            tab_underline: 0,
            overlay_counter: 0,
            last_overlay_status: "No overlay triggered yet".into(),
            overlay_scroll: UniformListScrollHandle::default(),
        }
    }

    /// Lazily initializes `Controls & Inputs` entities on first visit and returns
    /// `(entities, newly_created)`.
    pub fn ensure_controls(
        &mut self,
        window: &mut Window,
        cx: &mut App,
    ) -> (ControlsEntities, bool) {
        if let Some(existing) = &self.controls {
            return (existing.clone(), false);
        }
        let created = ControlsEntities::new(window, cx);
        self.controls = Some(created.clone());
        (created, true)
    }
}

/// Unidirectional UI actions emitted by Studio pages.
#[derive(Debug, Clone)]
pub enum DemoAction {
    ToggleSpringImpulse,
    RipplePresetClicked,
    RippleOverrideClicked,
    RippleAsymmetricClicked,
    SetNorelSwitchDefault(bool),
    SetNorelSwitchOverride(bool),
    ToggleExpandLab,
    SetMotionTab(usize),
    SetReduceMotionMode(ReduceMotionMode),
    ControlTriggered(SharedString),
    SetSwitchPrimary(bool),
    SetSwitchNotifications(bool),
    SetControlsNorelSwitch(bool),
    ControlsFeedbackClicked,
    SetCheckboxStrict(bool),
    SetCheckboxTelemetry(bool),
    CycleCheckboxMixed,
    SetTabSegmented(usize),
    SetTabPill(usize),
    SetTabUnderline(usize),
    CycleLocalScopePreview,
    OpenStudioDialog,
    OpenStudioSheet(Placement),
    PushNotification(NotificationType),
}

/// Shared callback signature for Studio page actions.
pub type DemoActionHandler = Rc<dyn Fn(DemoAction, &mut Window, &mut App)>;
