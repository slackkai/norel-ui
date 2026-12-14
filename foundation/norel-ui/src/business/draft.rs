//! Generic form draft controller ([`DraftController`]) with dirty tracking, bounded undo/redo,
//! validation gating, conflict-safe async saves, stale-response rejection, and failure recovery.

use std::collections::VecDeque;

use super::validation::{FieldErrors, FormValidate};

const DEFAULT_MAX_HISTORY: usize = 64;

/// Monotonic token returned by [`DraftController::begin_save`] to match async save completions
/// and reject stale or out-of-order responses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SaveTicket {
    save_id: u64,
    revision: u64,
}

impl SaveTicket {
    /// Monotonic identifier of this save attempt.
    #[must_use]
    pub const fn save_id(self) -> u64 {
        self.save_id
    }

    /// Draft revision snapshotted when this save began.
    #[must_use]
    pub const fn revision(self) -> u64 {
        self.revision
    }
}

/// Current persistence lifecycle state of a [`DraftController`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum SaveState {
    #[default]
    Idle,
    Saving(SaveTicket),
    Saved {
        revision: u64,
    },
    Failed {
        ticket: SaveTicket,
        message: String,
    },
}

impl SaveState {
    /// Returns `true` while a save request is currently in flight.
    #[must_use]
    pub const fn is_saving(&self) -> bool {
        matches!(self, Self::Saving(_))
    }

    /// Returns the active failure message, if the most recent save failed.
    #[must_use]
    pub fn error_message(&self) -> Option<&str> {
        match self {
            Self::Failed { message, .. } => Some(message.as_str()),
            _ => None,
        }
    }
}

/// Reason [`DraftController::begin_save`] refused to start a new save request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DraftSaveBlocked {
    /// Draft matches the committed baseline (`!is_dirty()`).
    Clean,
    /// Draft failed validation (`errors` are also stored on the controller).
    ValidationFailed(FieldErrors),
    /// An identical draft revision is already saving in flight.
    AlreadySaving,
}

/// Outcome returned by [`DraftController::complete_save`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveOutcome {
    /// Save succeeded and no newer edits occurred while saving (`is_dirty() == false`).
    CommittedClean,
    /// Save succeeded and updated the committed baseline, while newer edits typed during the
    /// save remain preserved in `draft` (`is_dirty() == true`).
    CommittedWithPendingEdits,
    /// Completion belonged to a superseded save or a previously loaded record and was ignored.
    IgnoredStale,
    /// Save failed; `draft` and `saved` were left intact so the user can retry or revert.
    Failed(String),
}

/// Pure-Rust business form controller managing committed baseline, mutable draft, undo/redo,
/// validation errors, and race-safe async save state for any `T: Clone + PartialEq`.
#[derive(Clone, Debug)]
pub struct DraftController<T> {
    saved: T,
    draft: T,
    dirty: bool,
    revision: u64,
    undo_stack: VecDeque<T>,
    redo_stack: Vec<T>,
    max_history: usize,
    errors: FieldErrors,
    next_save_id: u64,
    active_save: Option<(SaveTicket, T)>,
    save_state: SaveState,
}

impl<T: Clone + PartialEq> DraftController<T> {
    /// Creates a clean controller anchored on `initial` (`is_dirty() == false`).
    #[must_use]
    pub fn new(initial: T) -> Self {
        Self {
            saved: initial.clone(),
            draft: initial,
            dirty: false,
            revision: 0,
            undo_stack: VecDeque::new(),
            redo_stack: Vec::new(),
            max_history: DEFAULT_MAX_HISTORY,
            errors: FieldErrors::new(),
            next_save_id: 1,
            active_save: None,
            save_state: SaveState::Idle,
        }
    }

    /// Configures maximum undo history depth (clamped to `>= 1`).
    #[must_use]
    pub fn with_max_history(mut self, max_history: usize) -> Self {
        self.max_history = max_history.max(1);
        self
    }

    /// Current editable draft value.
    #[must_use]
    pub const fn draft(&self) -> &T {
        &self.draft
    }

    /// Last committed baseline value.
    #[must_use]
    pub const fn saved(&self) -> &T {
        &self.saved
    }

    /// Monotonic edit revision counter.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    /// Returns `true` when `draft != saved` (cached in O(1)).
    #[must_use]
    pub const fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Returns `true` when at least one undo step is available.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Returns `true` when at least one redo step is available.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Current field validation errors.
    #[must_use]
    pub const fn errors(&self) -> &FieldErrors {
        &self.errors
    }

    /// Convenience lookup for a single field error message.
    #[must_use]
    pub fn field_error(&self, field: &str) -> Option<&str> {
        self.errors.get(field)
    }

    /// Current async save lifecycle state.
    #[must_use]
    pub const fn save_state(&self) -> &SaveState {
        &self.save_state
    }

    /// Returns `true` while a save request is currently in flight.
    #[must_use]
    pub const fn is_saving(&self) -> bool {
        self.save_state.is_saving()
    }

    /// Returns `true` when the user edited the draft again after an in-flight save began.
    #[must_use]
    pub fn has_edits_beyond_inflight(&self) -> bool {
        self.active_save
            .as_ref()
            .is_some_and(|(ticket, _)| ticket.revision != self.revision)
    }

    /// Mutates a working copy of `draft`; pushes an undo snapshot and increments `revision`
    /// only when the value actually changed (single-clone move into undo history).
    pub fn edit(&mut self, mutate: impl FnOnce(&mut T)) -> bool {
        let mut next = self.draft.clone();
        mutate(&mut next);
        if next == self.draft {
            return false;
        }
        let previous = std::mem::replace(&mut self.draft, next);
        self.push_undo(previous);
        self.redo_stack.clear();
        self.dirty = self.draft != self.saved;
        self.revision = self.revision.saturating_add(1);
        if !self.save_state.is_saving() {
            self.save_state = SaveState::Idle;
        }
        true
    }

    /// Mutates `draft` and immediately re-validates with `validate` if a change occurred.
    pub fn edit_and_validate(
        &mut self,
        mutate: impl FnOnce(&mut T),
        validate: impl FnOnce(&T) -> FieldErrors,
    ) -> bool {
        if self.edit(mutate) {
            self.errors = validate(&self.draft);
            true
        } else {
            false
        }
    }

    /// Replaces the current validation errors explicitly.
    pub fn set_errors(&mut self, errors: FieldErrors) {
        self.errors = errors;
    }

    /// Clears all recorded validation errors.
    pub fn clear_errors(&mut self) {
        self.errors.clear();
    }

    /// Validates the current draft using a custom validator and returns `true` when valid.
    pub fn validate_with(&mut self, validate: impl FnOnce(&T) -> FieldErrors) -> bool {
        self.errors = validate(&self.draft);
        self.errors.is_valid()
    }

    /// Steps backward one edit in undo history.
    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo_stack.pop_back() else {
            return false;
        };
        let current = std::mem::replace(&mut self.draft, previous);
        self.redo_stack.push(current);
        self.dirty = self.draft != self.saved;
        self.revision = self.revision.saturating_add(1);
        if !self.save_state.is_saving() {
            self.save_state = SaveState::Idle;
        }
        true
    }

    /// Steps forward one edit in redo history.
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        let current = std::mem::replace(&mut self.draft, next);
        self.push_undo(current);
        self.dirty = self.draft != self.saved;
        self.revision = self.revision.saturating_add(1);
        if !self.save_state.is_saving() {
            self.save_state = SaveState::Idle;
        }
        true
    }

    /// Reverts `draft` back to the last committed `saved` baseline (undoable) and clears errors.
    pub fn revert(&mut self) -> bool {
        let changed = self.dirty;
        if changed {
            let current = std::mem::replace(&mut self.draft, self.saved.clone());
            self.push_undo(current);
            self.redo_stack.clear();
            self.dirty = false;
            self.revision = self.revision.saturating_add(1);
        }
        self.errors.clear();
        if !self.save_state.is_saving() {
            self.save_state = SaveState::Idle;
        }
        changed
    }

    /// Validates `draft` with `validate` and snapshots an async save attempt.
    ///
    /// If the user edits the draft again while an earlier save is still running, calling
    /// `begin_save_with` starts a superseding save ticket so the older completion is ignored.
    pub fn begin_save_with(
        &mut self,
        validate: impl FnOnce(&T) -> FieldErrors,
    ) -> Result<(SaveTicket, T), DraftSaveBlocked> {
        if !self.is_dirty() {
            return Err(DraftSaveBlocked::Clean);
        }
        let errors = validate(&self.draft);
        self.errors = errors.clone();
        if !errors.is_valid() {
            return Err(DraftSaveBlocked::ValidationFailed(errors));
        }
        if self
            .active_save
            .as_ref()
            .is_some_and(|(ticket, _)| ticket.revision == self.revision)
        {
            return Err(DraftSaveBlocked::AlreadySaving);
        }

        let ticket = SaveTicket {
            save_id: self.next_save_id,
            revision: self.revision,
        };
        self.next_save_id = self.next_save_id.saturating_add(1);
        let snapshot = self.draft.clone();
        self.active_save = Some((ticket, snapshot.clone()));
        self.save_state = SaveState::Saving(ticket);
        Ok((ticket, snapshot))
    }

    /// Completes an async save started by [`Self::begin_save_with`] or [`Self::begin_save`].
    ///
    /// Stale or superseded tickets return [`SaveOutcome::IgnoredStale`] without mutating state.
    /// Successful saves advance `saved` to the committed snapshot while preserving any newer
    /// edits made while the request was in flight.
    pub fn complete_save(&mut self, ticket: SaveTicket, result: Result<(), String>) -> SaveOutcome {
        let matches_active = self
            .active_save
            .as_ref()
            .is_some_and(|(active, _)| *active == ticket);
        if !matches_active {
            return SaveOutcome::IgnoredStale;
        }
        let Some((_, committed_snapshot)) = self.active_save.take() else {
            return SaveOutcome::IgnoredStale;
        };

        match result {
            Ok(()) => {
                self.saved = committed_snapshot;
                self.dirty = self.draft != self.saved;
                if !self.dirty {
                    self.save_state = SaveState::Saved {
                        revision: ticket.revision,
                    };
                    SaveOutcome::CommittedClean
                } else {
                    self.save_state = SaveState::Idle;
                    SaveOutcome::CommittedWithPendingEdits
                }
            }
            Err(message) => {
                self.save_state = SaveState::Failed {
                    ticket,
                    message: message.clone(),
                };
                SaveOutcome::Failed(message)
            }
        }
    }

    /// Updates the committed `saved` baseline from an external refresh WITHOUT overwriting the
    /// user's in-progress `draft`. Returns `true` when the baseline actually changed.
    pub fn update_saved_baseline(&mut self, next_saved: T) -> bool {
        if self.saved == next_saved {
            return false;
        }
        self.saved = next_saved;
        self.dirty = self.draft != self.saved;
        true
    }

    /// Loads a new record cleanly, resetting draft, history, validation errors, and invalidating
    /// any in-flight save belonging to the previous record.
    pub fn reset_to(&mut self, next: T) {
        self.saved = next.clone();
        self.draft = next;
        self.dirty = false;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.errors.clear();
        self.active_save = None;
        self.save_state = SaveState::Idle;
        self.revision = self.revision.saturating_add(1);
        self.next_save_id = self.next_save_id.saturating_add(1);
    }

    fn push_undo(&mut self, snapshot: T) {
        if self.undo_stack.len() >= self.max_history {
            let _ = self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(snapshot);
    }
}

impl<T: Clone + PartialEq + FormValidate> DraftController<T> {
    /// Validates the current draft using [`FormValidate::validate`].
    pub fn validate(&mut self) -> bool {
        self.validate_with(FormValidate::validate)
    }

    /// Validates via [`FormValidate::validate`] and starts an async save attempt.
    pub fn begin_save(&mut self) -> Result<(SaveTicket, T), DraftSaveBlocked> {
        self.begin_save_with(FormValidate::validate)
    }
}

#[cfg(test)]
#[path = "draft_tests.rs"]
mod tests;
