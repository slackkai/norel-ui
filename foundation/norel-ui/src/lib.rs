//! GPUI adaptation layer for the Norel Design System.
//!
//! Responsibilities:
//! - Dual-backend selection isolated behind the internal [`backend`] capability seam
//!   (`backend-gpui-fast` default vs `backend-gpui-pre`, strictly mutually exclusive and free of
//!   `syntect`);
//! - [`NorelRoot`] mounting real upstream `gpui-base::Root` + `Dialog` / `Sheet` (with scroll-bleed
//!   guard) / `NotificationList`;
//! - [`init_norel_ui`] and [`apply_design_preset`] projecting all 6 channels (Global state,
//!   `reduce_motion`, `ThemeColor`, Geometry, CJK+Latin+Serif Typography, and `Theme::motion`)
//!   into upstream `gpui-component::Theme`;
//! - Complete 8-language Norel UI component library (`NorelSurface`, `NorelButton`,
//!   `NorelInputFrame`, `NorelSwitch`, `NorelFeedbackLayer`, `NorelNavRail`, `NorelTitlebar`,
//!   `NorelSegmentedControl`, `NorelTabs`, `NorelBadge`, `NorelChip`, `NorelProgress`,
//!   `NorelDivider`, `NorelCallout`, `NorelField`, `NorelCheckbox`, `NorelRadioGroup`,
//!   `NorelTextareaFrame`, `NorelStepper`, `NorelAvatar`, `NorelBreadcrumb`, `NorelListRow`,
//!   `NorelToolbar`, `NorelStatusBar`, `NorelDockSkin`, `NorelDockFrame`, `NorelDiffFrame`) and
//!   caller-driven application patterns.

#![forbid(unsafe_code)]

extern crate gpui_kit as gpui;

#[cfg(all(feature = "backend-gpui-fast", feature = "backend-gpui-pre"))]
compile_error!(
    "Features `backend-gpui-fast` and `backend-gpui-pre` are mutually exclusive; enable only one."
);

#[cfg(not(any(feature = "backend-gpui-fast", feature = "backend-gpui-pre")))]
compile_error!("Enable either `backend-gpui-fast` (default) or `backend-gpui-pre`.");

pub mod a11y_focus;
pub mod app;
pub mod backdrop;
mod backend;
pub mod badge;
mod badge_style;
pub mod bars;
mod bars_style;
pub mod business;
pub mod button;
mod button_style;
pub mod callout;
pub mod graph;
pub use graph::{
    GraphDocument, GraphEdit, GraphError, GraphEvent, GraphLink, GraphNode, GraphSelection,
    NorelNodeEditor,
};
pub mod canvas;
pub mod chart_card;
pub mod color_picker;
pub mod command_hub;
pub mod command_palette;
pub mod data_primitives;
mod data_primitives_rows;
mod data_primitives_style;
pub mod data_views;
pub mod datetime;
mod datetime_style;
pub mod desktop;
pub mod diff_view;
pub mod divider;
pub mod dock_skin;
mod dock_skin_style;
mod dock_tabs;
pub mod drawer_reveal;
pub mod editor;
pub use editor::{CodeEditorEvent, CodeLanguage, CodeSnapshot, LineCommand, NorelCodeEditor};
pub mod empty_state;
pub mod expand;
pub mod extras;
pub mod extras_hover;
mod extras_style;
pub mod feedback;
mod feedback_effects;
mod feedback_geom;
mod feedback_layers;
mod feedback_ripple_paint;
pub mod form_controls;
mod form_controls_radio;
mod form_controls_style;
pub mod form_inputs;
mod form_inputs_style;
mod indicator_glide;
pub mod input_frame;
mod input_frame_style;
pub mod kbd;
pub mod keymap_bridge;
pub mod layout;
pub use canvas::{CanvasInput, CanvasPoint, CanvasViewport, NorelCanvas};
pub mod markdown;
pub mod menu;
pub mod nav_rail;
mod nav_rail_hardware_swiss;
mod nav_rail_items;
mod nav_rail_motion;
mod nav_rail_styles;
pub mod overlays;
mod overlays_style;
pub mod patterns;
pub mod picker;
mod picker_style;
pub mod progress;
mod progress_render;
pub mod root;
pub mod scope;
pub mod segmented;
mod segmented_style;
pub mod skeleton;
pub mod smooth_scroll;
pub mod stable_slot;
pub mod surface;
mod surface_style;
pub mod switch;
mod switch_physics;
mod switch_visuals;
pub mod tabs;
mod tabs_style;
pub mod theme_bridge;
mod theme_colors;
mod theme_fonts;
pub mod titlebar;
mod titlebar_style;
pub mod upstream;
pub mod windows_manifest;
pub use markdown::{MarkdownState, NorelMarkdown, TaskToggleEvent, update_markdown_task};
pub mod workspace;
pub use workspace::{NorelPanel, NorelWorkspace, WorkspaceError, WorkspaceSnapshot};

pub use gpui_kit;
pub use norel_design;

pub use a11y_focus::{
    A11yProps, FocusRingExt, FocusRingPlacement, RovingAxis, RovingMove, SuppressMouseFocusExt,
    focus_ring_box_shadows, is_keyboard_focused, roving_move_for_key, roving_step_index,
    roving_tab_stop_index, use_keyed_focus_handle,
};
pub use app::NorelApp;
pub use backdrop::{
    apply_window_backdrop, detect_host_capabilities, detect_runtime_capabilities,
    map_window_background, resolve_window_backdrop,
};
pub use badge::{NorelBadge, NorelBadgeSize, NorelBadgeVariant, NorelChip};
pub use bars::{NorelStatusBar, NorelToolbar};
pub use business::{
    AsyncResource, AsyncValidateOutcome, AsyncValidateTicket, CustomSettingDescriptor,
    CustomSettingKind, CustomSettingsCategory, DeleteOutcome, DraftController, DraftHost,
    DraftSaveBlocked, DynamicSettingsModel, EditorTarget, FieldErrors, FieldMeta,
    FilteredListDelegate, FilteredListModel, FormControl, FormCore, FormEvent, FormSelectOption,
    FormState, FormValidate, NavDecision, NorelDirtyBar, NorelMasterDetail, NumberFieldOpts,
    PageSlice, PagedResource, PagedResourceState, RecordCoordinator, RecordNav, RefreshOutcome,
    RequestToken, ResourceEvent, ResourceOutcome, ResourceState, ResourceStatus, SaveOutcome,
    SaveState, SaveTicket, SelectionGuard, SettingsSchema, SwitchDecision, TextFieldOpts,
    UnsavedDialogOptions, ValidationMode, WorkflowSaveFinish, WorkflowSaveStart,
    clear_filtered_list_sort, open_unsaved_changes_dialog, remove_filtered_list_key, require_email,
    require_http_url, require_max_chars, require_min_chars, require_non_empty, require_range,
    restore_filtered_list_selection, set_filtered_list_active, set_filtered_list_sort,
    subscribe_filtered_list, sync_filtered_list, upsert_filtered_list_item,
};
pub use button::{NorelButton, NorelButtonSize, NorelButtonVariant};
pub use callout::{NorelCallout, NorelCalloutTone};
pub use chart_card::{NorelChartCard, NorelChartLegendItem};
pub use color_picker::NorelColorPicker;
pub use command_hub::CommandHub;
pub use command_palette::{CommandExecuteHandler, NorelCommandPalette};
pub use data_primitives::{
    AvatarSize, AvatarStatus, NorelAvatar, NorelBreadcrumb, NorelBreadcrumbItem, NorelListRow,
    avatar_initials,
};
pub use data_views::{NorelTableFrame, NorelTreeFrame};
pub use datetime::{NorelCalendarFrame, NorelDatePicker, NorelTimeField};
pub use desktop::{
    FileDialogError, NorelFileDialog, NorelFileDropZone, NorelLocaleStrings, NorelWindowRegistry,
    NorelWindowSpec, SystemThemePolicy, WINDOW_STATE_SCHEMA_VERSION, WindowPlacement,
    WindowStateError, WindowStateSnapshot, WindowStateStore, apply_system_appearance,
    clear_window_close_guard, collect_display_bounds, confirm_window_close_if_dirty,
    filter_dropped_paths, force_close_window, install_window_close_guard, open_norel_window,
    request_window_close, resolve_mode_for_appearance, resolve_preset_for_appearance,
    set_ui_locale, track_window_state, ui_locale, watch_system_theme, watch_system_theme_with,
};
pub use diff_view::{DEFAULT_DIFF_BODY_HEIGHT_PX, NorelDiffFrame};
pub use divider::{DividerOrientation, DividerStyle, NorelDivider};
pub use dock_skin::{NorelDockFrame, NorelDockHandle, NorelDockSettings, NorelDockSkin};
pub use drawer_reveal::NorelDrawerReveal;
pub use empty_state::NorelEmptyState;
pub use expand::NorelExpand;
pub use extras::{NorelAccordion, NorelAccordionItem, NorelPagination, NorelRating};
pub use extras_hover::NorelHoverCard;
pub use feedback::{NorelFeedbackLayer, resolve_interaction_signature};
pub use form_controls::{
    NorelCheckbox, NorelField, NorelRadioGroup, NorelRadioOption, RadioLayout,
};
pub use form_inputs::{NorelStepper, NorelTextareaFrame, clamp_step_value};
pub use input_frame::NorelInputFrame;
pub use kbd::NorelKbd;
pub use keymap_bridge::{
    CloseActivePane, CyclePreset, CycleThemeMode, FocusSearch, OpenCommandPalette,
    ResetPresetDefaults, ToggleInspector, ToggleSidebar, bind_registry_actions,
    bind_registry_actions_checked, bind_standard_norel_keys, build_key_binding, chord_to_gpui_spec,
};
pub use layout::{NorelInsetFrame, NorelSplitLayout};
pub use menu::{NorelDropdownMenu, NorelMenuItem};
pub use nav_rail::{NorelNavItem, NorelNavRail};
pub use overlays::{
    NorelDialog, NorelPopover, NorelSheet, NorelTooltip, apply_norel_dialog_chrome,
    apply_norel_sheet_chrome, apply_norel_toast_chrome, norel_dialog_footer, norel_dialog_title,
    norel_sheet_leading_edge,
};
pub use patterns::{
    AgentMode, CalloutTone, ChatAgentModel, ChatAgentPattern, ChatMessage, ChatStream,
    ChatSubmission, ChatThread, ChecklistItem, CodeSnippet, DiagnosticEntry, DiagnosticLabels,
    EventSeverity, FileBrowserModel, FileBrowserPattern, FileKind, FileNode, FileSortKey,
    FilterTab, KnowledgeDoc, KnowledgeMode, KnowledgeModel, KnowledgePattern, MarkdownBlock,
    MessageRole, MiniWorkbench, NARROW_PATTERN_BREAKPOINT_PX, SettingDescriptor, SettingId,
    SettingKind, SettingValue, SettingsCategory, SettingsModel, SettingsPattern, SortDirection,
    TocHeading, ToolStepStatus, ToolTraceStep, WIDE_AUX_BREAKPOINT_PX, WorkbenchChannel,
    is_narrow_stage, is_wide_aux_stage,
};
pub use patterns::{
    PatternChromeMetrics, PatternCorners, PatternEdge, PatternInset, PatternSurface,
    apply_chrome_divider, apply_corner_radii, pattern_chrome_bg, pattern_root_style,
    resolve_pattern_chrome, wrap_content_fade,
};
pub use picker::{NorelCombobox, NorelSelect};
pub use progress::{NorelProgress, NorelProgressKind, NorelProgressTone};
pub use root::NorelRoot;
pub use scope::{
    NorelScopeBox, resolve_scoped_preset, scoped_heading_font, scoped_surface_bg, scoped_ui_font,
};
pub use segmented::{NorelSegmentItem, NorelSegmentSize, NorelSegmentedControl};
pub use skeleton::NorelSkeleton;
pub use smooth_scroll::{
    NorelSmoothScroll, ScrollbarVisibility, SlimScrollbarMetrics, norel_slim_scrollbar,
    slim_scrollbar_metrics,
};
pub use stable_slot::{NorelStableSlot, StableAlign};
pub use surface::NorelSurface;
pub use switch::{
    NorelSwitch, SwitchGeometry, compute_thumb_metrics_for_style, resolve_switch_style,
    switch_geometry,
};
pub use tabs::{NorelTabItem, NorelTabs, TabStyle};
pub use theme_bridge::{
    NorelChartPalette, NorelDataPalette, NorelDesignState, active_backdrop_status,
    active_chart_palette, active_data_palette, active_data_palette_for_scope, active_design_preset,
    active_heading_font, active_island_bg, active_surface_bg, apply_design_preset,
    build_motion_tokens, color_with_alpha, density_control_size, hard_offset_box_shadow,
    init_norel_ui, island_box_shadows, map_reduce_motion, norel_mono_font, norel_sans_font,
    norel_serif_font, norel_ui_font, rgba_to_hsla, shadow_box_shadows,
    soft_sculpted_overlay_shadows, switch_design_preset, sync_all_windows_backdrop,
};
pub use titlebar::{NorelTitlebar, frameless_window_options};
pub use windows_manifest::{WINDOWS_MANIFEST_XML, windows_manifest_xml};

/// Returns `true` when compiled against the default `gpui-fast` backend.
#[must_use]
pub const fn is_gpui_fast() -> bool {
    backend::caps().shader_rounded_clip
}

/// Canonical backend identifier string (`"gpui-fast"` or `"gpui-pre"`).
#[must_use]
pub const fn active_backend_name() -> &'static str {
    backend::caps().name
}

/// Compact UI badge string describing the compiled GPUI backend and version.
#[must_use]
pub const fn active_backend_badge() -> &'static str {
    backend::caps().badge
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_flags_match_active_feature() {
        #[cfg(feature = "backend-gpui-fast")]
        {
            assert!(is_gpui_fast());
            assert_eq!(active_backend_name(), "gpui-fast");
            assert_eq!(active_backend_badge(), "gpui-fast 0.1");
        }
        #[cfg(feature = "backend-gpui-pre")]
        {
            assert!(!is_gpui_fast());
            assert_eq!(active_backend_name(), "gpui-pre");
            assert_eq!(active_backend_badge(), "gpui-pre 0.3");
        }
    }
}
