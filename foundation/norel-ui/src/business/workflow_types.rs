//! Pure-Rust workflow types and [`DraftHost`] trait shared by [`super::RecordCoordinator`].

use super::draft::{DraftController, DraftSaveBlocked, SaveOutcome, SaveTicket};
use super::form::FormCore;
use super::validation::{FieldErrors, FormValidate};

/// Trait unifying [`DraftController<T>`] and [`FormCore<T>`] so [`super::RecordCoordinator`]
/// coordinates navigation, saves, deletion, and refreshes without duplicating draft state.
pub trait DraftHost<T> {
    fn is_dirty(&self) -> bool;
    fn is_saving(&self) -> bool;
    fn draft_value(&self) -> &T;
    fn begin_save_host(&mut self) -> Result<(SaveTicket, T), DraftSaveBlocked>;
    fn complete_save_host(&mut self, ticket: SaveTicket, result: Result<(), String>)
    -> SaveOutcome;
    fn reset_host(&mut self, next: T);
    fn update_saved_baseline_host(&mut self, next_saved: T) -> bool;
}

impl<T: Clone + PartialEq + FormValidate> DraftHost<T> for DraftController<T> {
    fn is_dirty(&self) -> bool {
        Self::is_dirty(self)
    }

    fn is_saving(&self) -> bool {
        Self::is_saving(self)
    }

    fn draft_value(&self) -> &T {
        Self::draft(self)
    }

    fn begin_save_host(&mut self) -> Result<(SaveTicket, T), DraftSaveBlocked> {
        Self::begin_save(self)
    }

    fn complete_save_host(
        &mut self,
        ticket: SaveTicket,
        result: Result<(), String>,
    ) -> SaveOutcome {
        Self::complete_save(self, ticket, result)
    }

    fn reset_host(&mut self, next: T) {
        Self::reset_to(self, next);
    }

    fn update_saved_baseline_host(&mut self, next_saved: T) -> bool {
        Self::update_saved_baseline(self, next_saved)
    }
}

impl<T: Clone + PartialEq> DraftHost<T> for FormCore<T> {
    fn is_dirty(&self) -> bool {
        Self::is_dirty(self)
    }

    fn is_saving(&self) -> bool {
        Self::is_saving(self)
    }

    fn draft_value(&self) -> &T {
        Self::draft(self)
    }

    fn begin_save_host(&mut self) -> Result<(SaveTicket, T), DraftSaveBlocked> {
        Self::begin_save(self)
    }

    fn complete_save_host(
        &mut self,
        ticket: SaveTicket,
        result: Result<(), String>,
    ) -> SaveOutcome {
        Self::complete_save(self, ticket, result)
    }

    fn reset_host(&mut self, next: T) {
        Self::reset_to(self, next);
    }

    fn update_saved_baseline_host(&mut self, next_saved: T) -> bool {
        Self::update_saved_baseline(self, next_saved)
    }
}

/// Guarded navigation intent in a master-detail or record-editing workflow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordNav<K> {
    /// Open an existing record by stable key.
    Select(K),
    /// Start drafting a brand-new record (inserted into collection only after save succeeds).
    CreateNew,
    /// Duplicate an existing record into a fresh unsaved `Creating` draft.
    Duplicate(K),
    /// Return to the list view (used by narrow single-pane master-detail).
    BackToList,
    /// Request closing the host page or window (guarded when unsaved edits exist).
    Close,
}

/// Active editor target tracked by [`super::RecordCoordinator`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorTarget<K> {
    None,
    Existing(K),
    Creating(K),
}

/// Immediate outcome of [`super::RecordCoordinator::request_nav`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NavDecision<K> {
    /// Requested target is already active or no longer exists.
    NoOp,
    /// Blocked because an async save is currently in flight.
    BlockedWhileSaving,
    /// Navigation applied immediately and the draft host was reset to the new target.
    Applied,
    /// Clean window/page close approved immediately.
    CloseApproved,
    /// Current draft has unsaved changes; prompt user to Save & Continue, Discard, or Cancel.
    ConfirmUnsaved(RecordNav<K>),
}

/// Outcome of [`super::RecordCoordinator::begin_save`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkflowSaveStart<T> {
    Started { ticket: SaveTicket, snapshot: T },
    AlreadyCleanNavigated,
    AlreadyCleanCloseApproved,
    ValidationFailed(FieldErrors),
    Blocked(DraftSaveBlocked),
}

/// Outcome of [`super::RecordCoordinator::complete_save`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkflowSaveFinish<K> {
    pub outcome: SaveOutcome,
    pub persisted: bool,
    pub persisted_key: Option<K>,
    pub navigated: bool,
    pub close_approved: bool,
}

impl<K> WorkflowSaveFinish<K> {
    pub(crate) const fn persisted(
        outcome: SaveOutcome,
        key: K,
        navigated: bool,
        close_approved: bool,
    ) -> Self {
        Self {
            outcome,
            persisted: true,
            persisted_key: Some(key),
            navigated,
            close_approved,
        }
    }

    pub(crate) const fn none(outcome: SaveOutcome) -> Self {
        Self {
            outcome,
            persisted: false,
            persisted_key: None,
            navigated: false,
            close_approved: false,
        }
    }
}

/// Outcome of [`super::RecordCoordinator::delete_record`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeleteOutcome<K> {
    Deleted {
        removed_key: K,
        was_active: bool,
        next_active: Option<K>,
    },
    BlockedWhileSaving,
    NotFound,
}

/// Outcome of [`super::RecordCoordinator::refresh_records`] while a record may be actively edited.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefreshOutcome<K> {
    /// Clean active record was updated in place from refreshed data.
    UpdatedActive,
    /// User has unsaved edits; draft was preserved intact (baseline updated if still present).
    PreservedDirtyDraft {
        baseline_changed: bool,
        deleted_externally: bool,
    },
    /// Clean active record disappeared in the refreshed dataset; switched to `next_active`.
    ActiveRemoved { next_active: Option<K> },
    /// Refreshed dataset had no impact on the active editor draft.
    Unchanged,
}
