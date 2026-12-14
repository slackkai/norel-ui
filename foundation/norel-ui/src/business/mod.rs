//! Reusable business-page state machines and 8-language layouts for CRUD & master-detail apps:
//!
//! - [`validation`]: ordered [`FieldErrors`], [`FormValidate`], and pure validation helpers.
//! - [`draft`]: generic [`DraftController<T>`] with dirty tracking, bounded undo/redo, revert,
//!   validation gating, stale-response rejection, edit-during-save conflict preservation, and
//!   failure recovery.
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
pub mod master_detail;
pub mod navigation_guard;
pub mod settings_schema;
pub mod validation;

pub use dirty_bar::NorelDirtyBar;
pub use draft::{DraftController, DraftSaveBlocked, SaveOutcome, SaveState, SaveTicket};
pub use filtered_list::{
    FilteredListDelegate, FilteredListModel, restore_filtered_list_selection,
    set_filtered_list_active, subscribe_filtered_list, sync_filtered_list,
};
pub use master_detail::NorelMasterDetail;
pub use navigation_guard::{
    SelectionGuard, SwitchDecision, UnsavedDialogOptions, open_unsaved_changes_dialog,
};
pub use settings_schema::{
    CustomSettingDescriptor, CustomSettingKind, CustomSettingsCategory, DynamicSettingsModel,
    SettingsSchema,
};
pub use validation::{
    FieldErrors, FormValidate, require_email, require_http_url, require_max_chars,
    require_min_chars, require_non_empty, require_range,
};
