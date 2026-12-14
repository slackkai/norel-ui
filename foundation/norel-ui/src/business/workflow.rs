//! Composable, pure-Rust business record workflow coordinator ([`RecordCoordinator`]).
//!
//! Coordinates a record collection (`Vec<T>`), active [`EditorTarget<K>`], [`SelectionGuard`],
//! and async [`SaveTicket`] transitions directly against a single caller-owned [`DraftHost<T>`]
//! (implemented for both [`super::DraftController<T>`] and [`super::FormCore<T>`]) so there is
//! never a duplicate competing draft state.

use super::draft::{DraftSaveBlocked, SaveOutcome, SaveTicket};
use super::navigation_guard::{SelectionGuard, SwitchDecision};
use super::workflow_types::{
    DeleteOutcome, DraftHost, EditorTarget, NavDecision, RecordNav, RefreshOutcome,
    WorkflowSaveFinish, WorkflowSaveStart,
};

type KeyExtractFn<T, K> = Box<dyn Fn(&T) -> K>;
type BlankFactoryFn<T> = Box<dyn FnMut() -> T>;
type DuplicateFactoryFn<T> = Box<dyn FnMut(&T) -> T>;

/// Composable master-detail record workflow coordinator managing records, target identity,
/// create/duplicate/delete/refresh transitions, and guarded save-and-continue semantics.
pub struct RecordCoordinator<K, T> {
    records: Vec<T>,
    target: EditorTarget<K>,
    guard: SelectionGuard<RecordNav<K>>,
    save_nav_ticket: Option<SaveTicket>,
    external_conflict: bool,
    deleted_externally: bool,
    key_of: KeyExtractFn<T, K>,
    make_blank: BlankFactoryFn<T>,
    make_duplicate: Option<DuplicateFactoryFn<T>>,
}

impl<K, T> RecordCoordinator<K, T>
where
    K: Clone + Eq + 'static,
    T: Clone + PartialEq + 'static,
{
    /// Creates a coordinator seeded with `records`, a stable key extractor `key_of`, and a blank
    /// record factory `make_blank`. Returns `(coordinator, initial_draft_record)`.
    #[must_use]
    pub fn new(
        records: Vec<T>,
        key_of: impl Fn(&T) -> K + 'static,
        mut make_blank: impl FnMut() -> T + 'static,
    ) -> (Self, T) {
        let (target, initial) = match records.first().cloned() {
            Some(first) => (EditorTarget::Existing(key_of(&first)), first),
            None => (EditorTarget::None, make_blank()),
        };
        let coord = Self {
            records,
            target,
            guard: SelectionGuard::new(),
            save_nav_ticket: None,
            external_conflict: false,
            deleted_externally: false,
            key_of: Box::new(key_of),
            make_blank: Box::new(make_blank),
            make_duplicate: None,
        };
        (coord, initial)
    }

    /// Registers a host factory producing a fresh duplicate of an existing record.
    #[must_use]
    pub fn with_duplicate_factory(mut self, make_dup: impl FnMut(&T) -> T + 'static) -> Self {
        self.make_duplicate = Some(Box::new(make_dup));
        self
    }

    #[must_use]
    pub fn records(&self) -> &[T] {
        &self.records
    }

    #[must_use]
    pub fn record_by_key(&self, key: &K) -> Option<&T> {
        self.records.iter().find(|r| (self.key_of)(r) == *key)
    }

    #[must_use]
    pub const fn target(&self) -> &EditorTarget<K> {
        &self.target
    }

    /// Active record key for list selection highlighting (`None` while creating or unselected).
    #[must_use]
    pub fn active_list_key(&self) -> Option<K> {
        match &self.target {
            EditorTarget::Existing(k) => Some(k.clone()),
            EditorTarget::None | EditorTarget::Creating(_) => None,
        }
    }

    #[must_use]
    pub const fn has_detail(&self) -> bool {
        !matches!(self.target, EditorTarget::None)
    }

    #[must_use]
    pub const fn is_creating(&self) -> bool {
        matches!(self.target, EditorTarget::Creating(_))
    }

    #[must_use]
    pub const fn guard(&self) -> &SelectionGuard<RecordNav<K>> {
        &self.guard
    }

    #[must_use]
    pub const fn has_external_conflict(&self) -> bool {
        self.external_conflict
    }

    #[must_use]
    pub const fn is_deleted_externally(&self) -> bool {
        self.deleted_externally
    }

    /// Requests a guarded navigation transition (`Select`, `CreateNew`, `Duplicate`, `BackToList`, `Close`).
    pub fn request_nav<D: DraftHost<T>>(
        &mut self,
        nav: RecordNav<K>,
        draft: &mut D,
    ) -> NavDecision<K> {
        if draft.is_saving() {
            return NavDecision::BlockedWhileSaving;
        }
        if self.is_noop_nav(&nav, draft.is_dirty()) {
            self.guard.cancel();
            self.save_nav_ticket = None;
            return NavDecision::NoOp;
        }
        match self.guard.request_switch(nav, draft.is_dirty()) {
            SwitchDecision::Proceed(next) => {
                if matches!(next, RecordNav::Close) {
                    self.save_nav_ticket = None;
                    NavDecision::CloseApproved
                } else {
                    self.apply_nav(next, draft);
                    NavDecision::Applied
                }
            }
            SwitchDecision::ConfirmUnsaved(next) => {
                self.save_nav_ticket = None;
                NavDecision::ConfirmUnsaved(next)
            }
        }
    }

    /// Confirms discarding unsaved changes and executes the pending navigation.
    /// Returns `(applied, close_approved)`.
    pub fn confirm_discard<D: DraftHost<T>>(&mut self, draft: &mut D) -> (bool, bool) {
        if draft.is_saving() {
            return (false, false);
        }
        self.save_nav_ticket = None;
        let Some(nav) = self.guard.confirm_discard() else {
            return (false, false);
        };
        if matches!(nav, RecordNav::Close) {
            (true, true)
        } else {
            self.apply_nav(nav, draft);
            (true, false)
        }
    }

    /// Cancels any pending guarded navigation and clears linked save-and-continue tickets.
    pub fn cancel_pending_nav(&mut self) {
        self.guard.cancel();
        self.save_nav_ticket = None;
    }

    /// Validates and begins saving the active draft.
    pub fn begin_save<D: DraftHost<T>>(
        &mut self,
        continue_after_save: bool,
        draft: &mut D,
    ) -> WorkflowSaveStart<T> {
        if !self.has_detail() {
            self.cancel_pending_nav();
            return WorkflowSaveStart::Blocked(DraftSaveBlocked::Clean);
        }
        if draft.is_saving() {
            return WorkflowSaveStart::Blocked(DraftSaveBlocked::AlreadySaving);
        }
        if !continue_after_save {
            self.cancel_pending_nav();
        }
        match draft.begin_save_host() {
            Ok((ticket, snapshot)) => {
                self.save_nav_ticket =
                    (continue_after_save && self.guard.has_pending()).then_some(ticket);
                WorkflowSaveStart::Started { ticket, snapshot }
            }
            Err(DraftSaveBlocked::ValidationFailed(errs)) => {
                if continue_after_save {
                    self.cancel_pending_nav();
                }
                WorkflowSaveStart::ValidationFailed(errs)
            }
            Err(DraftSaveBlocked::Clean) => {
                if continue_after_save && let Some(nav) = self.guard.confirm_discard() {
                    if matches!(nav, RecordNav::Close) {
                        return WorkflowSaveStart::AlreadyCleanCloseApproved;
                    }
                    self.apply_nav(nav, draft);
                    return WorkflowSaveStart::AlreadyCleanNavigated;
                }
                self.save_nav_ticket = None;
                WorkflowSaveStart::Blocked(DraftSaveBlocked::Clean)
            }
            Err(other) => WorkflowSaveStart::Blocked(other),
        }
    }

    /// Completes an async save started by [`Self::begin_save`].
    pub fn complete_save<D: DraftHost<T>>(
        &mut self,
        ticket: SaveTicket,
        snapshot: T,
        result: Result<(), String>,
        draft: &mut D,
    ) -> WorkflowSaveFinish<K> {
        let outcome = draft.complete_save_host(ticket, result);
        if matches!(outcome, SaveOutcome::IgnoredStale) {
            return finish_none(outcome);
        }
        let matched_nav = self.save_nav_ticket == Some(ticket);
        if matched_nav {
            self.save_nav_ticket = None;
        }
        match &outcome {
            SaveOutcome::CommittedClean | SaveOutcome::CommittedWithPendingEdits => {
                let key = (self.key_of)(&snapshot);
                self.upsert_record(snapshot);
                self.external_conflict = false;
                self.deleted_externally = false;
                if matched_nav {
                    if let Some(nav) = self.guard.confirm_after_save(&outcome) {
                        if matches!(nav, RecordNav::Close) {
                            return WorkflowSaveFinish {
                                outcome,
                                persisted: true,
                                persisted_key: Some(key),
                                navigated: false,
                                close_approved: true,
                            };
                        }
                        self.apply_nav(nav, draft);
                        return WorkflowSaveFinish {
                            outcome,
                            persisted: true,
                            persisted_key: Some(key),
                            navigated: true,
                            close_approved: false,
                        };
                    }
                    self.guard.cancel();
                } else {
                    self.guard.cancel();
                }
                WorkflowSaveFinish {
                    outcome,
                    persisted: true,
                    persisted_key: Some(key),
                    navigated: false,
                    close_approved: false,
                }
            }
            SaveOutcome::Failed(_) => {
                if matched_nav {
                    self.guard.cancel();
                }
                finish_none(outcome)
            }
            SaveOutcome::IgnoredStale => finish_none(outcome),
        }
    }

    /// Deletes the record matching `key`, transitioning cleanly to `preferred_next` or a neighbor
    /// when deleting the active record.
    pub fn delete_record<D: DraftHost<T>>(
        &mut self,
        key: &K,
        preferred_next: Option<K>,
        draft: &mut D,
    ) -> DeleteOutcome<K> {
        if draft.is_saving() {
            return DeleteOutcome::BlockedWhileSaving;
        }
        let Some(pos) = self.records.iter().position(|r| (self.key_of)(r) == *key) else {
            return DeleteOutcome::NotFound;
        };
        let removed_key = (self.key_of)(&self.records[pos]);
        self.records.remove(pos);
        if matches!(
            self.guard.pending(),
            Some(RecordNav::Select(k) | RecordNav::Duplicate(k)) if k == &removed_key
        ) {
            self.cancel_pending_nav();
        }
        let was_active = self.target == EditorTarget::Existing(removed_key.clone());
        if !was_active {
            return DeleteOutcome::Deleted {
                removed_key,
                was_active: false,
                next_active: self.active_list_key(),
            };
        }
        self.cancel_pending_nav();
        self.external_conflict = false;
        self.deleted_externally = false;
        let next_record = preferred_next
            .and_then(|k| self.record_by_key(&k).cloned())
            .or_else(|| self.records.get(pos).cloned())
            .or_else(|| {
                pos.checked_sub(1)
                    .and_then(|i| self.records.get(i).cloned())
            });
        let next_active = self.select_or_clear(next_record, draft);
        DeleteOutcome::Deleted {
            removed_key,
            was_active: true,
            next_active,
        }
    }

    /// Reconciles an externally refreshed record list while preserving any dirty edits in progress.
    pub fn refresh_records<D: DraftHost<T>>(
        &mut self,
        next_records: Vec<T>,
        draft: &mut D,
    ) -> RefreshOutcome<K> {
        self.records = next_records;
        let EditorTarget::Existing(active_key) = self.target.clone() else {
            return RefreshOutcome::Unchanged;
        };
        let found = self.record_by_key(&active_key).cloned();
        match (found, draft.is_dirty() || draft.is_saving()) {
            (Some(updated), false) => {
                self.external_conflict = false;
                self.deleted_externally = false;
                if *draft.draft_value() == updated {
                    RefreshOutcome::Unchanged
                } else {
                    draft.reset_host(updated);
                    RefreshOutcome::UpdatedActive
                }
            }
            (Some(updated), true) => {
                let baseline_changed = draft.update_saved_baseline_host(updated);
                self.external_conflict = baseline_changed;
                self.deleted_externally = false;
                RefreshOutcome::PreservedDirtyDraft {
                    baseline_changed,
                    deleted_externally: false,
                }
            }
            (None, true) => {
                self.deleted_externally = true;
                self.external_conflict = true;
                RefreshOutcome::PreservedDirtyDraft {
                    baseline_changed: false,
                    deleted_externally: true,
                }
            }
            (None, false) => {
                self.cancel_pending_nav();
                self.external_conflict = false;
                self.deleted_externally = false;
                let first = self.records.first().cloned();
                let next_active = self.select_or_clear(first, draft);
                RefreshOutcome::ActiveRemoved { next_active }
            }
        }
    }

    fn select_or_clear<D: DraftHost<T>>(&mut self, rec: Option<T>, draft: &mut D) -> Option<K> {
        match rec {
            Some(record) => {
                let k = (self.key_of)(&record);
                self.target = EditorTarget::Existing(k.clone());
                draft.reset_host(record);
                Some(k)
            }
            None => {
                self.target = EditorTarget::None;
                let blank = (self.make_blank)();
                draft.reset_host(blank);
                None
            }
        }
    }

    fn is_noop_nav(&self, nav: &RecordNav<K>, is_dirty: bool) -> bool {
        match nav {
            RecordNav::Select(k) => {
                self.target == EditorTarget::Existing(k.clone()) || self.record_by_key(k).is_none()
            }
            RecordNav::CreateNew => self.is_creating() && !is_dirty,
            RecordNav::Duplicate(k) => {
                self.make_duplicate.is_none() || self.record_by_key(k).is_none()
            }
            RecordNav::BackToList => matches!(self.target, EditorTarget::None),
            RecordNav::Close => false,
        }
    }

    fn apply_nav<D: DraftHost<T>>(&mut self, nav: RecordNav<K>, draft: &mut D) {
        self.save_nav_ticket = None;
        self.external_conflict = false;
        self.deleted_externally = false;
        match nav {
            RecordNav::Select(k) => {
                let rec = self.record_by_key(&k).cloned();
                let _ = self.select_or_clear(rec, draft);
            }
            RecordNav::CreateNew => {
                let blank = (self.make_blank)();
                let id = (self.key_of)(&blank);
                self.target = EditorTarget::Creating(id);
                draft.reset_host(blank);
            }
            RecordNav::Duplicate(k) => {
                if let (Some(src), Some(make_dup)) = (
                    self.record_by_key(&k).cloned(),
                    self.make_duplicate.as_mut(),
                ) {
                    let dup = make_dup(&src);
                    let id = (self.key_of)(&dup);
                    self.target = EditorTarget::Creating(id);
                    draft.reset_host(dup);
                }
            }
            RecordNav::BackToList | RecordNav::Close => {
                let _ = self.select_or_clear(None, draft);
            }
        }
    }

    fn upsert_record(&mut self, snapshot: T) {
        let key = (self.key_of)(&snapshot);
        if let Some(slot) = self.records.iter_mut().find(|r| (self.key_of)(r) == key) {
            *slot = snapshot;
        } else {
            self.records.push(snapshot);
        }
        if self.target == EditorTarget::Creating(key.clone()) {
            self.target = EditorTarget::Existing(key);
        }
    }
}

const fn finish_none<K>(outcome: SaveOutcome) -> WorkflowSaveFinish<K> {
    WorkflowSaveFinish {
        outcome,
        persisted: false,
        persisted_key: None,
        navigated: false,
        close_approved: false,
    }
}

#[cfg(test)]
#[path = "workflow_tests.rs"]
mod tests;
