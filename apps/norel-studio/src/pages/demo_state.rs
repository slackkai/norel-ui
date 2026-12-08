//! Interactive demo state for Studio Foundations & Components pages.

use gpui_kit::{App, Entity, SharedString, UniformListScrollHandle, Window};
use norel_design::{InteractionSignature, NorelScope, RgbaColor, SurfacePolicy, SwitchStyle};
use norel_ui::upstream::{DiffMode, DiffState};

use super::desktop_state::create_studio_diff;
use super::{
    ControlsEntities, CustomMixerState, DateTimeColorEntities, DockEntities, ListsEntities,
    components,
};

/// Live interactive state backing the Foundations and Components Studio pages.
pub struct StudioDemoState {
    pub spring_impulse: bool,
    pub ripple_preset_clicks: usize,
    pub ripple_override_clicks: usize,
    pub ripple_asymmetric_clicks: usize,
    pub signature_lab_clicks: [usize; 6],
    pub norel_switch_default: bool,
    pub norel_switch_override: bool,
    pub switch_lab_states: [bool; 6],
    pub expand_lab_open: bool,
    pub motion_tab: usize,
    pub switch_primary: bool,
    pub switch_notifications: bool,
    pub controls_norel_switch: bool,
    pub controls_feedback_clicks: usize,
    pub checkbox_strict: bool,
    pub checkbox_telemetry: bool,
    pub checkbox_mixed: bool,
    pub controls_segment: SharedString,
    pub controls_radio: SharedString,
    pub controls_stepper_value: f64,
    pub controls_field_show_error: bool,
    pub controls: Option<ControlsEntities>,
    pub last_control_event: SharedString,
    pub tab_segmented: usize,
    pub tab_pill: usize,
    pub tab_underline: usize,
    pub nav_norel_tabs: [SharedString; 5],
    pub nav_breadcrumb_depth: usize,
    pub overlay_counter: usize,
    pub last_overlay_status: SharedString,
    pub overlays_callout_dismissed: bool,
    pub overlay_scroll: UniformListScrollHandle,
    // Components / Lists & Data Views
    pub lists: Option<ListsEntities>,
    pub lists_progress: f32,
    pub lists_progress_indeterminate: bool,
    pub lists_skeleton_animated: bool,
    pub lists_empty_demo: bool,
    pub lists_sort_column: usize,
    pub lists_sort_ascending: bool,
    pub lists_chip_selected: [bool; 4],
    pub lists_chip_tags: Vec<SharedString>,
    pub lists_selected_row: usize,
    pub lists_last_action: SharedString,
    pub lists_scroll: UniformListScrollHandle,
    // Components / Layout Primitives
    pub layout_stack_narrow: bool,
    pub layout_accordion_open: [bool; 3],
    pub layout_nested_scope_index: usize,
    pub layout_inset_scroll: UniformListScrollHandle,
    // Foundations / Styles & Materials (Slice 3 Custom Theme Mixer & Nested Scope)
    pub mixer: CustomMixerState,
    // Slice 4B Heavy Desktop Kit (fine-grained lazy init, zero startup cost)
    pub diff: Option<Entity<DiffState>>,
    pub datetime_color: Option<DateTimeColorEntities>,
    pub dock: Option<DockEntities>,
    pub lists_desktop_page: usize,
    pub lists_faq_open: [bool; 3],
    pub controls_rating: usize,
    pub dock_close_buttons: bool,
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
            signature_lab_clicks: [0; 6],
            norel_switch_default: true,
            norel_switch_override: true,
            switch_lab_states: [true; 6],
            expand_lab_open: true,
            motion_tab: 0,
            switch_primary: true,
            switch_notifications: false,
            controls_norel_switch: true,
            controls_feedback_clicks: 0,
            checkbox_strict: true,
            checkbox_telemetry: false,
            checkbox_mixed: false,
            controls_segment: "balanced".into(),
            controls_radio: "system".into(),
            controls_stepper_value: 16.0,
            controls_field_show_error: false,
            controls: None,
            last_control_event: "Ready — interact with any control above".into(),
            tab_segmented: 0,
            tab_pill: 1,
            tab_underline: 0,
            nav_norel_tabs: [
                "overview".into(),
                "design".into(),
                "all".into(),
                "code".into(),
                "essay".into(),
            ],
            nav_breadcrumb_depth: 4,
            overlay_counter: 0,
            last_overlay_status: "No overlay triggered yet".into(),
            overlays_callout_dismissed: false,
            overlay_scroll: UniformListScrollHandle::default(),
            lists: None,
            lists_progress: 68.0,
            lists_progress_indeterminate: false,
            lists_skeleton_animated: false,
            lists_empty_demo: false,
            lists_sort_column: 0,
            lists_sort_ascending: true,
            lists_chip_selected: [true, false, true, false],
            lists_chip_tags: Self::default_lists_chip_tags(),
            lists_selected_row: 0,
            lists_last_action: "Right-click any row or open Quick Actions".into(),
            lists_scroll: UniformListScrollHandle::default(),
            layout_stack_narrow: true,
            layout_accordion_open: [true, false, false],
            layout_nested_scope_index: 0,
            layout_inset_scroll: UniformListScrollHandle::default(),
            mixer: CustomMixerState::default(),
            diff: None,
            datetime_color: None,
            dock: None,
            lists_desktop_page: 3,
            lists_faq_open: [true, false, false],
            controls_rating: 4,
            dock_close_buttons: false,
        }
    }

    /// Default removable tags displayed in the `Lists & Data Views` chip showcase.
    #[must_use]
    pub fn default_lists_chip_tags() -> Vec<SharedString> {
        vec![
            "Rust".into(),
            "Zero-Unsafe".into(),
            "WCAG AAA".into(),
            "6 Presets".into(),
        ]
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

    /// Lazily initializes `Lists & Data Views` entities on first visit and returns
    /// `(entities, newly_created)`.
    pub fn ensure_lists(&mut self, window: &mut Window, cx: &mut App) -> (ListsEntities, bool) {
        if let Some(existing) = &self.lists {
            return (existing.clone(), false);
        }
        let created = ListsEntities::new(window, cx);
        self.lists = Some(created.clone());
        (created, true)
    }

    /// Lazily initializes the full-width `Split` diff viewer entity on first visit to `Lists`.
    pub fn ensure_diff(&mut self, cx: &mut App) -> (Entity<DiffState>, bool) {
        if let Some(existing) = &self.diff {
            return (existing.clone(), false);
        }
        let created = create_studio_diff(DiffMode::Split, cx);
        self.diff = Some(created.clone());
        (created, true)
    }

    /// Lazily initializes date, time, and color picker entities on first visit to `Controls`.
    pub fn ensure_datetime_color(
        &mut self,
        window: &mut Window,
        cx: &mut App,
    ) -> (DateTimeColorEntities, bool) {
        if let Some(existing) = &self.datetime_color {
            return (existing.clone(), false);
        }
        let created = DateTimeColorEntities::new(window, cx);
        self.datetime_color = Some(created.clone());
        (created, true)
    }

    /// Lazily initializes the `NorelDockSkin` workspace entities on first visit to `Layout`.
    pub fn ensure_dock(&mut self, window: &mut Window, cx: &mut App) -> (DockEntities, bool) {
        if let Some(existing) = &self.dock {
            return (existing.clone(), false);
        }
        let created = DockEntities::new(window, cx);
        self.dock = Some(created.clone());
        (created, true)
    }

    /// Maps an [`InteractionSignature`] to its stable index in `signature_lab_clicks`.
    #[must_use]
    pub const fn signature_index(signature: InteractionSignature) -> usize {
        match signature {
            InteractionSignature::MechanicalCrisp => 0,
            InteractionSignature::ElasticRipple => 1,
            InteractionSignature::InkCrossFade => 2,
            InteractionSignature::SpecularSpotlight => 3,
            InteractionSignature::PhysicalDetent => 4,
            InteractionSignature::HardOffsetPress => 5,
        }
    }

    /// Returns the recorded click count for a signature pad in the 6-Signature Interaction Lab.
    #[must_use]
    pub const fn signature_clicks(&self, signature: InteractionSignature) -> usize {
        self.signature_lab_clicks[Self::signature_index(signature)]
    }

    /// Increments the click counter for a signature pad in the 6-Signature Interaction Lab.
    pub fn record_signature_click(&mut self, signature: InteractionSignature) {
        let idx = Self::signature_index(signature);
        self.signature_lab_clicks[idx] = self.signature_lab_clicks[idx].saturating_add(1);
    }

    /// Maps a [`SwitchStyle`] to its stable index in `switch_lab_states`.
    #[must_use]
    pub const fn switch_style_index(style: SwitchStyle) -> usize {
        match style {
            SwitchStyle::MechanicalCompact => 0,
            SwitchStyle::MaterialElastic => 1,
            SwitchStyle::EditorialInk => 2,
            SwitchStyle::FrostedGlass => 3,
            SwitchStyle::HardwareRocker => 4,
            SwitchStyle::BrutalistToggle => 5,
        }
    }

    /// Returns the checked state for a switch style in the 6-Style Switch Lab.
    #[must_use]
    pub const fn switch_lab_checked(&self, style: SwitchStyle) -> bool {
        self.switch_lab_states[Self::switch_style_index(style)]
    }

    /// Updates the checked state for a switch style in the 6-Style Switch Lab.
    pub fn set_switch_lab_checked(&mut self, style: SwitchStyle, checked: bool) {
        self.switch_lab_states[Self::switch_style_index(style)] = checked;
    }

    /// Updates the active tab for one of the 5 `NorelTabs` demos (`Auto..Editorial`).
    pub fn set_nav_norel_tab(&mut self, group_index: usize, tab_id: SharedString) {
        if let Some(slot) = self.nav_norel_tabs.get_mut(group_index) {
            *slot = tab_id;
        }
    }

    /// Clamps and updates the active `NorelBreadcrumb` depth (`1..=4`).
    pub fn set_nav_breadcrumb_depth(&mut self, depth: usize) {
        self.nav_breadcrumb_depth = depth.clamp(1, 4);
    }

    /// Toggles a selectable filter chip in the `Lists & Data Views` kit showcase.
    pub fn toggle_lists_chip_selected(&mut self, index: usize) {
        if let Some(slot) = self.lists_chip_selected.get_mut(index) {
            *slot = !*slot;
        }
    }

    /// Removes a removable tag chip by label.
    pub fn remove_lists_chip_tag(&mut self, tag: &SharedString) {
        self.lists_chip_tags.retain(|item| item != tag);
    }

    /// Restores the default set of removable tag chips.
    pub fn reset_lists_chip_tags(&mut self) {
        self.lists_chip_tags = Self::default_lists_chip_tags();
    }

    /// Clamps and updates the determinate `Progress` demo value (`0.0..=100.0`).
    pub fn set_lists_progress(&mut self, value: f32) {
        self.lists_progress = value.clamp(0.0, 100.0);
    }

    /// Cycles column sorting: clicking the active column toggles ascending/descending;
    /// clicking a different column switches to it in ascending order.
    pub fn cycle_lists_sort(&mut self, column: usize) {
        let clamped = column.min(
            components::lists_data::LISTS_COLUMNS
                .len()
                .saturating_sub(1),
        );
        if self.lists_sort_column == clamped {
            self.lists_sort_ascending = !self.lists_sort_ascending;
        } else {
            self.lists_sort_column = clamped;
            self.lists_sort_ascending = true;
        }
    }

    /// Toggles an accordion section on the `Layout Primitives` page.
    pub fn toggle_layout_accordion(&mut self, index: usize) {
        if let Some(slot) = self.layout_accordion_open.get_mut(index) {
            *slot = !*slot;
        }
    }

    /// Cycles the local `NorelScope` override demonstrated in the nested surface pyramid.
    pub fn cycle_layout_nested_scope(&mut self) {
        self.layout_nested_scope_index = (self.layout_nested_scope_index + 1) % 4;
    }

    /// Resolves the active nested [`NorelScope`] preview for `Layout Primitives`.
    #[must_use]
    pub fn layout_nested_scope(&self, accent: RgbaColor) -> NorelScope {
        match self.layout_nested_scope_index % 4 {
            1 => NorelScope::new()
                .with_surface_policy(SurfacePolicy::Hairline)
                .with_radius(4.0)
                .with_border(true),
            2 => NorelScope::new()
                .with_surface_policy(SurfacePolicy::TonalElevation)
                .with_radius(18.0)
                .with_border(false),
            3 => NorelScope::new()
                .with_accent(accent)
                .with_border(true)
                .with_radius(12.0),
            _ => NorelScope::new(),
        }
    }

    /// Human-readable label for the active nested [`NorelScope`] override.
    #[must_use]
    pub const fn layout_nested_scope_label(&self) -> &'static str {
        match self.layout_nested_scope_index % 4 {
            1 => "Hairline · 4px",
            2 => "Tonal · 18px",
            3 => "Accent Rim · 12px",
            _ => "Inherited Preset",
        }
    }
}

impl Default for StudioDemoState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_signatures_six_switches_and_slice2_state_defaults_hold() {
        let mut demo = StudioDemoState::new();
        for (idx, sig) in InteractionSignature::ALL.into_iter().enumerate() {
            assert_eq!(StudioDemoState::signature_index(sig), idx);
            demo.record_signature_click(sig);
            assert_eq!(demo.signature_clicks(sig), 1);
        }
        for (idx, sw) in SwitchStyle::ALL.into_iter().enumerate() {
            assert_eq!(StudioDemoState::switch_style_index(sw), idx);
            assert!(demo.switch_lab_checked(sw));
            demo.set_switch_lab_checked(sw, false);
            assert!(!demo.switch_lab_checked(sw));
        }
        assert_eq!(demo.controls_segment.as_ref(), "balanced");
        assert_eq!(demo.controls_radio.as_ref(), "system");
        assert!((demo.controls_stepper_value - 16.0).abs() < 1e-6);
        assert!(!demo.controls_field_show_error);
        assert!(!demo.lists_progress_indeterminate);
        assert!(!demo.overlays_callout_dismissed);
        assert_eq!(demo.nav_breadcrumb_depth, 4);
        demo.set_nav_breadcrumb_depth(0);
        assert_eq!(demo.nav_breadcrumb_depth, 1);
        demo.set_nav_breadcrumb_depth(9);
        assert_eq!(demo.nav_breadcrumb_depth, 4);

        demo.toggle_lists_chip_selected(1);
        assert!(demo.lists_chip_selected[1]);
        demo.remove_lists_chip_tag(&SharedString::from("Rust"));
        assert_eq!(demo.lists_chip_tags.len(), 3);
        demo.reset_lists_chip_tags();
        assert_eq!(demo.lists_chip_tags.len(), 4);
        assert!(demo.diff.is_none());
        assert!(demo.datetime_color.is_none());
        assert!(demo.dock.is_none());
        assert_eq!(demo.lists_desktop_page, 3);
        assert_eq!(demo.controls_rating, 4);
        assert!(!demo.dock_close_buttons);
    }
}
