//! Runtime mutation, history, validation, async save, and widget sync methods for [`FormState`].

use std::future::Future;
use std::time::Duration;

use gpui_kit::{App, Context, SharedString, Window};

use crate::business::draft::{DraftSaveBlocked, SaveOutcome, SaveTicket};

use super::bindings::SyncMode;
use super::model::{AsyncValidateOutcome, AsyncValidateTicket};
use super::state::{FormEvent, FormState};

impl<T: Clone + PartialEq + 'static> FormState<T> {
    /// Removes a dynamically registered field binding and releases its subscription/async task.
    pub fn unbind_field(&mut self, field: &str, cx: &mut Context<Self>) -> bool {
        let removed = self.bindings.remove(field).is_some();
        let _ = self.async_tasks.remove(field);
        self.core.cancel_async_validation(field);
        if removed {
            cx.notify();
        }
        removed
    }

    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.core.is_disabled() != disabled {
            self.core.set_disabled(disabled);
            cx.notify();
        }
    }

    pub fn set_field_disabled(
        &mut self,
        field: impl Into<SharedString>,
        disabled: bool,
        cx: &mut Context<Self>,
    ) {
        self.core.set_field_disabled(field, disabled);
        cx.notify();
    }

    /// Shows or hides a conditional/dynamic field. Hidden fields do not block submit and cancel
    /// any pending async validation task on that field.
    pub fn set_field_visible(
        &mut self,
        field: impl Into<SharedString>,
        visible: bool,
        cx: &mut Context<Self>,
    ) {
        let key = field.into();
        let was = self.core.is_field_visible(key.as_ref());
        self.core.set_field_visible(key.clone(), visible);
        if !visible {
            let _ = self.async_tasks.remove(key.as_ref());
        }
        if was != visible {
            cx.notify();
        }
    }

    pub fn mark_touched(&mut self, field: impl Into<SharedString>, cx: &mut Context<Self>) {
        let key = field.into();
        self.core.mark_touched(key.clone());
        cx.emit(FormEvent::Blurred { field: key });
        cx.notify();
    }

    /// Mutates a single field (used by stateless controls or custom widgets), cancels stale async
    /// validation on that field, syncs any bound widget if needed, emits [`FormEvent::Changed`].
    pub fn edit_field(
        &mut self,
        field: impl Into<SharedString>,
        mutate: impl FnOnce(&mut T),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = field.into();
        let _ = self.async_tasks.remove(key.as_ref());
        if !self.core.edit_field(key.clone(), mutate) {
            return false;
        }
        self.sync_single_binding(key.as_ref(), SyncMode::PreserveEditing, window, cx);
        cx.emit(FormEvent::Changed { field: Some(key) });
        cx.notify();
        true
    }

    /// Programmatically mutates the draft and synchronizes changed bound controls while preserving
    /// cursor, selection, and active IME composition on unchanged/composing fields.
    pub fn edit(
        &mut self,
        mutate: impl FnOnce(&mut T),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.core.edit(mutate) {
            return false;
        }
        self.async_tasks.clear();
        self.sync_all_bindings(SyncMode::PreserveEditing, window, cx);
        cx.emit(FormEvent::Changed { field: None });
        cx.notify();
        true
    }

    pub fn undo(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.core.is_saving() || !self.core.undo() {
            return false;
        }
        self.async_tasks.clear();
        self.sync_all_bindings(SyncMode::PreserveEditing, window, cx);
        cx.emit(FormEvent::Changed { field: None });
        cx.notify();
        true
    }

    pub fn redo(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.core.is_saving() || !self.core.redo() {
            return false;
        }
        self.async_tasks.clear();
        self.sync_all_bindings(SyncMode::PreserveEditing, window, cx);
        cx.emit(FormEvent::Changed { field: None });
        cx.notify();
        true
    }

    pub fn revert(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.core.is_saving() || !self.core.revert() {
            return false;
        }
        self.async_tasks.clear();
        self.sync_all_bindings(SyncMode::ResetRecord, window, cx);
        cx.emit(FormEvent::Changed { field: None });
        cx.notify();
        true
    }

    /// Loads a new record cleanly, cancelling in-flight async validations and syncing all bound
    /// widgets without triggering recursive change events.
    pub fn reset_to(&mut self, next: T, window: &mut Window, cx: &mut Context<Self>) {
        self.async_tasks.clear();
        self.core.reset_to(next);
        self.sync_all_bindings(SyncMode::ResetRecord, window, cx);
        cx.emit(FormEvent::Reset);
        cx.notify();
    }

    pub fn update_saved_baseline(&mut self, next_saved: T, cx: &mut Context<Self>) -> bool {
        let changed = self.core.update_saved_baseline(next_saved);
        if changed {
            cx.notify();
        }
        changed
    }

    /// Runs `f` directly against the underlying [`super::FormCore<T>`] and automatically
    /// synchronizes bound widgets whenever the draft revision changed.
    ///
    /// Used by [`crate::business::RecordCoordinator`] and custom state machines so there is
    /// strictly one [`crate::business::DraftController<T>`] with zero manual `sync_inputs` calls.
    pub fn with_core_sync<R>(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut super::FormCore<T>) -> R,
    ) -> R {
        let prev_rev = self.core.revision();
        let out = f(&mut self.core);
        if self.core.revision() != prev_rev {
            self.async_tasks.clear();
            let mode = if !self.core.is_dirty() && !self.core.can_undo() {
                SyncMode::ResetRecord
            } else {
                SyncMode::PreserveEditing
            };
            self.sync_all_bindings(mode, window, cx);
            if mode == SyncMode::ResetRecord {
                cx.emit(FormEvent::Reset);
            } else {
                cx.emit(FormEvent::Changed { field: None });
            }
        }
        cx.notify();
        out
    }

    pub fn validate_now(&mut self, cx: &mut Context<Self>) -> bool {
        self.core.mark_all_touched();
        let valid = self.core.validate_now();
        cx.emit(FormEvent::ValidationUpdated);
        cx.notify();
        valid
    }

    pub fn begin_save(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Result<(SaveTicket, T), DraftSaveBlocked> {
        let res = self.core.begin_save();
        cx.notify();
        res
    }

    pub fn complete_save(
        &mut self,
        ticket: SaveTicket,
        result: Result<(), String>,
        cx: &mut Context<Self>,
    ) -> SaveOutcome {
        let outcome = self.core.complete_save(ticket, result);
        if !matches!(outcome, SaveOutcome::IgnoredStale) {
            cx.emit(FormEvent::SaveCompleted);
            cx.notify();
        }
        outcome
    }

    /// Runs a debounced, latest-wins async validation check for `field` using the host's future.
    ///
    /// `check` is invoked **after** `debounce` elapses and only if the ticket is still current
    /// (preventing wasted async work during rapid keystrokes).
    pub fn validate_field_async<F, Fut>(
        &mut self,
        field: impl Into<SharedString>,
        debounce: Duration,
        window: &mut Window,
        cx: &mut Context<Self>,
        check: F,
    ) -> AsyncValidateTicket
    where
        F: FnOnce(&T) -> Fut + 'static,
        Fut: Future<Output = Result<(), String>> + 'static,
    {
        let key = field.into();
        let ticket = self.core.begin_async_validation(key.clone());
        let done_ticket = ticket.clone();
        let task = cx.spawn_in(window, async move |this, cx| {
            if !debounce.is_zero() {
                cx.background_executor().timer(debounce).await;
            }
            let future = this
                .read_with(cx, |form, _| {
                    form.core
                        .is_async_ticket_current(&done_ticket)
                        .then(|| check(form.core.draft()))
                })
                .ok()
                .flatten();
            let Some(future) = future else {
                return;
            };
            let result = future.await;
            let _ = this.update(cx, |form, cx| {
                let outcome = form.core.complete_async_validation(&done_ticket, result);
                if outcome == AsyncValidateOutcome::Applied {
                    let _ = form.async_tasks.remove(done_ticket.field());
                    cx.emit(FormEvent::ValidationUpdated);
                    cx.notify();
                }
            });
        });
        self.async_tasks.insert(key, task);
        cx.notify();
        ticket
    }

    pub fn complete_async_validation(
        &mut self,
        ticket: &AsyncValidateTicket,
        result: Result<(), String>,
        cx: &mut Context<Self>,
    ) -> AsyncValidateOutcome {
        let outcome = self.core.complete_async_validation(ticket, result);
        if outcome == AsyncValidateOutcome::Applied {
            let _ = self.async_tasks.remove(ticket.field());
            cx.emit(FormEvent::ValidationUpdated);
            cx.notify();
        }
        outcome
    }

    pub(super) fn handle_widget_blur(&mut self, key: &SharedString, cx: &mut Context<Self>) {
        if self.syncing {
            return;
        }
        self.core.mark_touched(key.clone());
        cx.emit(FormEvent::Blurred { field: key.clone() });
        cx.notify();
    }

    pub(super) fn handle_widget_enter(&mut self, key: &SharedString, cx: &mut Context<Self>) {
        if self.syncing {
            return;
        }
        cx.emit(FormEvent::SubmitRequested { field: key.clone() });
    }

    pub(super) fn handle_widget_edit(
        &mut self,
        key: &SharedString,
        mutate: impl FnOnce(&mut T),
        cx: &mut Context<Self>,
    ) {
        if self.syncing {
            return;
        }
        let _ = self.async_tasks.remove(key.as_ref());
        if self.core.edit_field(key.clone(), mutate) {
            cx.emit(FormEvent::Changed {
                field: Some(key.clone()),
            });
            cx.notify();
        }
    }

    pub(super) fn handle_widget_parse_error(
        &mut self,
        key: &SharedString,
        error: String,
        cx: &mut Context<Self>,
    ) {
        if self.syncing {
            return;
        }
        let _ = self.async_tasks.remove(key.as_ref());
        if self.core.set_parse_error(key.as_ref(), Some(error)) {
            cx.emit(FormEvent::Changed {
                field: Some(key.clone()),
            });
            cx.notify();
        }
    }

    fn sync_single_binding(
        &mut self,
        field: &str,
        mode: SyncMode,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(entry) = self.bindings.get(field) else {
            return;
        };
        let has_parse_error = self.core.parse_errors.contains(field);
        self.syncing = true;
        entry
            .binding
            .sync(self.core.draft(), mode, has_parse_error, window, cx);
        self.syncing = false;
    }

    fn sync_all_bindings(&mut self, mode: SyncMode, window: &mut Window, cx: &mut App) {
        self.syncing = true;
        let model = self.core.draft();
        for (key, entry) in &self.bindings {
            let has_parse_error = self.core.parse_errors.contains(key.as_ref());
            entry.binding.sync(model, mode, has_parse_error, window, cx);
        }
        self.syncing = false;
    }
}
