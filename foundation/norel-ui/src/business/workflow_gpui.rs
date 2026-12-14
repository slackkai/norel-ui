//! Optional GPUI bridge methods connecting [`RecordCoordinator<K, T>`] with [`FormState<T>`]
//! and [`ListState<FilteredListDelegate<K, T, I>>`].

use gpui_kit::component::Selectable;
use gpui_kit::{App, Entity, IntoElement, Window};

use crate::upstream::ListState;

use super::draft::SaveTicket;
use super::filtered_list::{
    FilteredListDelegate, remove_filtered_list_key, restore_filtered_list_selection,
    set_filtered_list_active, sync_filtered_list, upsert_filtered_list_item,
};
use super::form::FormState;
use super::workflow::RecordCoordinator;
use super::workflow_types::{
    DeleteOutcome, NavDecision, RecordNav, RefreshOutcome, WorkflowSaveFinish, WorkflowSaveStart,
};

impl<K, T> RecordCoordinator<K, T>
where
    K: Clone + Eq + 'static,
    T: Clone + PartialEq + 'static,
{
    /// Requests a guarded navigation against `form` and synchronizes `list` active/cursor state.
    pub fn request_nav_with_form<I>(
        &mut self,
        nav: RecordNav<K>,
        form: &Entity<FormState<T>>,
        list: &Entity<ListState<FilteredListDelegate<K, T, I>>>,
        window: &mut Window,
        cx: &mut App,
    ) -> NavDecision<K>
    where
        I: Selectable + IntoElement + 'static,
    {
        let decision = form.update(cx, |f, cx| {
            f.with_core_sync(window, cx, |core| self.request_nav(nav, core))
        });
        match &decision {
            NavDecision::Applied => {
                set_filtered_list_active(list, self.active_list_key(), window, cx);
            }
            NavDecision::NoOp | NavDecision::BlockedWhileSaving => {
                restore_filtered_list_selection(list, window, cx);
            }
            NavDecision::ConfirmUnsaved(_) | NavDecision::CloseApproved => {}
        }
        decision
    }

    /// Confirms discarding unsaved changes, syncing `form` widgets and `list` active selection.
    /// Returns `(applied, close_approved)`.
    pub fn confirm_discard_with_form<I>(
        &mut self,
        form: &Entity<FormState<T>>,
        list: &Entity<ListState<FilteredListDelegate<K, T, I>>>,
        window: &mut Window,
        cx: &mut App,
    ) -> (bool, bool)
    where
        I: Selectable + IntoElement + 'static,
    {
        let (applied, close_approved) = form.update(cx, |f, cx| {
            f.with_core_sync(window, cx, |core| self.confirm_discard(core))
        });
        if applied && !close_approved {
            set_filtered_list_active(list, self.active_list_key(), window, cx);
        } else if !applied {
            restore_filtered_list_selection(list, window, cx);
        }
        (applied, close_approved)
    }

    /// Cancels any pending guarded navigation and restores `list`'s cursor to the active record.
    pub fn cancel_nav_with_list<I>(
        &mut self,
        list: &Entity<ListState<FilteredListDelegate<K, T, I>>>,
        window: &mut Window,
        cx: &mut App,
    ) where
        I: Selectable + IntoElement + 'static,
    {
        self.cancel_pending_nav();
        restore_filtered_list_selection(list, window, cx);
    }

    /// Validates and begins saving `form`, syncing `list` on immediate clean navigation or failure.
    pub fn begin_save_with_form<I>(
        &mut self,
        continue_after_save: bool,
        form: &Entity<FormState<T>>,
        list: &Entity<ListState<FilteredListDelegate<K, T, I>>>,
        window: &mut Window,
        cx: &mut App,
    ) -> WorkflowSaveStart<T>
    where
        I: Selectable + IntoElement + 'static,
    {
        let start = form.update(cx, |f, cx| {
            f.with_core_sync(window, cx, |core| {
                self.begin_save(continue_after_save, core)
            })
        });
        match &start {
            WorkflowSaveStart::AlreadyCleanNavigated => {
                set_filtered_list_active(list, self.active_list_key(), window, cx);
            }
            WorkflowSaveStart::Started { .. }
            | WorkflowSaveStart::ValidationFailed(_)
            | WorkflowSaveStart::Blocked(_) => {
                restore_filtered_list_selection(list, window, cx);
            }
            WorkflowSaveStart::AlreadyCleanCloseApproved => {}
        }
        start
    }

    /// Completes an async save, upserting only the saved record into `list` in place (avoiding
    /// full-list cloning) and synchronizing `form` + `list` selection automatically.
    pub fn complete_save_with_form<I>(
        &mut self,
        (ticket, snapshot): (SaveTicket, T),
        result: Result<(), String>,
        form: &Entity<FormState<T>>,
        list: &Entity<ListState<FilteredListDelegate<K, T, I>>>,
        window: &mut Window,
        cx: &mut App,
    ) -> WorkflowSaveFinish<K>
    where
        I: Selectable + IntoElement + 'static,
    {
        let saved_for_list = snapshot.clone();
        let finish = form.update(cx, |f, cx| {
            f.with_core_sync(window, cx, |core| {
                self.complete_save(ticket, snapshot, result, core)
            })
        });
        if finish.persisted {
            upsert_filtered_list_item(list, saved_for_list, self.active_list_key(), window, cx);
        } else if finish.navigated {
            set_filtered_list_active(list, self.active_list_key(), window, cx);
        } else {
            restore_filtered_list_selection(list, window, cx);
        }
        finish
    }

    /// Deletes `key`, picking the nearest visible neighbor from `list` when deleting the active
    /// record, removing `key` in place from `list`, and resetting `form` cleanly.
    pub fn delete_with_form<I>(
        &mut self,
        key: &K,
        form: &Entity<FormState<T>>,
        list: &Entity<ListState<FilteredListDelegate<K, T, I>>>,
        window: &mut Window,
        cx: &mut App,
    ) -> DeleteOutcome<K>
    where
        I: Selectable + IntoElement + 'static,
    {
        let preferred_next = list
            .read(cx)
            .delegate()
            .model()
            .visible_neighbor_after_delete(key);
        let outcome = form.update(cx, |f, cx| {
            f.with_core_sync(window, cx, |core| {
                self.delete_record(key, preferred_next, core)
            })
        });
        if let DeleteOutcome::Deleted {
            ref removed_key, ..
        } = outcome
        {
            remove_filtered_list_key(list, removed_key, self.active_list_key(), window, cx);
        }
        outcome
    }

    /// Reconciles an externally refreshed record list against both `form` and `list`, preserving
    /// any active query, dirty user draft, and active-key alignment.
    pub fn refresh_with_form<I>(
        &mut self,
        next_records: Vec<T>,
        form: &Entity<FormState<T>>,
        list: &Entity<ListState<FilteredListDelegate<K, T, I>>>,
        window: &mut Window,
        cx: &mut App,
    ) -> RefreshOutcome<K>
    where
        I: Selectable + IntoElement + 'static,
    {
        let outcome = form.update(cx, |f, cx| {
            f.with_core_sync(window, cx, |core| {
                self.refresh_records(next_records.clone(), core)
            })
        });
        sync_filtered_list(list, next_records, self.active_list_key(), window, cx);
        outcome
    }
}
