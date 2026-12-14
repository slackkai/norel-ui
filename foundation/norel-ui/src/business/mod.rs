//! Reusable business-page state machines and 8-language layouts for CRUD & master-detail apps:
//!
//! - [`validation`]: ordered [`FieldErrors`], [`FormValidate`], and pure validation helpers.
//! - [`draft`]: generic [`DraftController<T>`] with dirty tracking, bounded undo/redo, revert,
//!   validation gating, stale-response rejection, edit-during-save conflict preservation, and
//!   failure recovery.
//! - [`form`]: composable, type-safe [`FormState<T>`] / [`FormCore<T>`] binding controls directly
//!   to [`DraftController<T>`] with cursor/selection/IME preservation and sync + async validation.
//! - [`workflow`]: composable [`RecordCoordinator<K, T>`] unifying search/sort lists, stable-ID
//!   selection, create/duplicate/delete/refresh-while-editing, and guarded navigation.
//! - [`navigation_guard`]: [`SelectionGuard<K>`] and [`open_unsaved_changes_dialog`] for safe
//!   record switching when unsaved edits exist.
//! - [`filtered_list`]: reusable stable-key [`FilteredListModel`] and [`FilteredListDelegate`]
//!   adapter over upstream `ListState`.
//! - [`master_detail`]: responsive 8-language [`NorelMasterDetail`] layout and [`NorelDirtyBar`].
//! - [`settings_schema`]: arbitrary host-defined [`SettingsSchema`] and [`DynamicSettingsModel`]
//!   with conflict-safe async commits (removing the 12-item built-in catalog limit).

pub mod dirty_bar;
pub mod draft;
pub mod filtered_list;
pub mod form;
pub mod master_detail;
pub mod navigation_guard;
pub mod paged_resource;
pub mod resource;
pub mod resource_gpui;
pub mod settings_schema;
pub mod validation;
pub mod workflow;
mod workflow_gpui;
pub mod workflow_types;

pub use dirty_bar::NorelDirtyBar;
pub use draft::{DraftController, DraftSaveBlocked, SaveOutcome, SaveState, SaveTicket};
pub use filtered_list::{
    FilteredListDelegate, FilteredListModel, clear_filtered_list_sort, remove_filtered_list_key,
    restore_filtered_list_selection, set_filtered_list_active, set_filtered_list_sort,
    subscribe_filtered_list, sync_filtered_list, upsert_filtered_list_item,
};
pub use form::{
    AsyncValidateOutcome, AsyncValidateTicket, FieldMeta, FormControl, FormCore, FormEvent,
    FormSelectOption, FormState, NumberFieldOpts, TextFieldOpts, ValidationMode,
};
pub use master_detail::NorelMasterDetail;
pub use navigation_guard::{
    SelectionGuard, SwitchDecision, UnsavedDialogOptions, open_unsaved_changes_dialog,
};
pub use paged_resource::{PageSlice, PagedResource};
pub use resource::{AsyncResource, RequestToken, ResourceOutcome, ResourceStatus};
pub use resource_gpui::{PagedResourceState, ResourceEvent, ResourceState};
pub use settings_schema::{
    CustomSettingDescriptor, CustomSettingKind, CustomSettingsCategory, DynamicSettingsModel,
    SettingsSchema,
};
pub use validation::{
    FieldErrors, FormValidate, require_email, require_http_url, require_max_chars,
    require_min_chars, require_non_empty, require_range,
};
pub use workflow::RecordCoordinator;
pub use workflow_types::{
    DeleteOutcome, DraftHost, EditorTarget, NavDecision, RecordNav, RefreshOutcome,
    WorkflowSaveFinish, WorkflowSaveStart,
};
