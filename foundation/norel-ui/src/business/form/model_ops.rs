//! Mutation, validation, async validation, history, and save operations for [`FormCore`].

use gpui_kit::SharedString;

use crate::business::draft::{DraftSaveBlocked, SaveOutcome, SaveTicket};
use crate::business::validation::FieldErrors;

use super::model::{AsyncValidateOutcome, AsyncValidateTicket, FormCore, ValidationMode};

impl<T: Clone + PartialEq> FormCore<T> {
    /// Shows or hides a conditional/dynamic field. Hidden fields do not block validation or submit
    /// and cancel any in-flight async validation for that field.
    pub fn set_field_visible(&mut self, field: impl Into<SharedString>, visible: bool) {
        let key = field.into();
        let meta = self.field_meta_mut(key.clone());
        if meta.visible == visible {
            return;
        }
        meta.visible = visible;
        if !visible {
            meta.validating = false;
            let _ = self.active_async.remove(key.as_ref());
            let _ = self.parse_errors.remove(key.as_ref());
            let _ = self.async_errors.remove(key.as_ref());
        }
    }

    /// Marks `field` as touched (for example on blur) and re-runs sync validation when configured.
    pub fn mark_touched(&mut self, field: impl Into<SharedString>) {
        let key = field.into();
        self.field_meta_mut(key).touched = true;
        if matches!(
            self.validation_mode,
            ValidationMode::OnBlur | ValidationMode::OnBlurThenChange | ValidationMode::OnChange
        ) {
            let _ = self.validate_sync_only();
        }
    }

    /// Marks every registered field as touched and marks the form submitted.
    pub fn mark_all_touched(&mut self) {
        self.submitted = true;
        for meta in self.fields.values_mut() {
            meta.touched = true;
        }
    }

    /// Sets or clears a raw input parse error (e.g. partial/invalid numeric input) without
    /// discarding the last valid domain value.
    pub fn set_parse_error(&mut self, field: &str, error: Option<String>) -> bool {
        match error {
            Some(message) => {
                let changed = self.parse_errors.get(field) != Some(message.as_str());
                self.parse_errors.insert(field, message);
                self.dirty_fields
                    .insert(SharedString::from(field.to_owned()));
                changed
            }
            None => self.parse_errors.remove(field),
        }
    }

    /// Mutates the draft for `field`, clears stale parse/async errors on that field, updates
    /// dirty metadata, and triggers sync validation according to [`ValidationMode`].
    pub fn edit_field(
        &mut self,
        field: impl Into<SharedString>,
        mutate: impl FnOnce(&mut T),
    ) -> bool {
        let key = field.into();
        let cleared_parse = self.parse_errors.remove(key.as_ref());
        let cleared_async = self.async_errors.remove(key.as_ref());
        let had_async = self.active_async.remove(key.as_ref()).is_some();
        if had_async && let Some(meta) = self.fields.get_mut(key.as_ref()) {
            meta.validating = false;
        }
        let changed = self.draft.edit(mutate);
        if changed {
            if self.draft.is_dirty() {
                self.dirty_fields.insert(key.clone());
            } else {
                self.dirty_fields.clear();
            }
        }
        if (changed || cleared_parse || cleared_async)
            && self.should_validate_on_change(key.as_ref())
        {
            let _ = self.validate_sync_only();
        }
        changed || cleared_parse || cleared_async
    }

    /// Mutates the draft programmatically across one or more fields and re-validates when active.
    pub fn edit(&mut self, mutate: impl FnOnce(&mut T)) -> bool {
        let changed = self.draft.edit(mutate);
        if changed {
            self.cancel_all_async_validations();
            self.async_errors.clear();
            if !self.draft.is_dirty() {
                self.dirty_fields.clear();
            }
            if !matches!(self.validation_mode, ValidationMode::OnSubmit) || self.submitted {
                let _ = self.validate_sync_only();
            }
        }
        changed
    }

    /// Runs the configured synchronous validator now (filtering hidden fields) and returns `true`
    /// when no visible sync, parse, or async errors exist.
    pub fn validate_now(&mut self) -> bool {
        let _ = self.validate_sync_only();
        self.is_valid()
    }

    /// Returns `true` when no visible sync, parse, or async errors exist.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.effective_errors().is_valid()
    }

    /// Returns all active errors across visible fields (parse > sync > async precedence).
    #[must_use]
    pub fn effective_errors(&self) -> FieldErrors {
        let mut merged = FieldErrors::new();
        for (field, msg) in self.parse_errors.iter() {
            if self.is_field_visible(field) {
                merged.insert(field, msg);
            }
        }
        for (field, msg) in self.draft.errors().iter() {
            if self.is_field_visible(field) && !merged.contains(field) {
                merged.insert(field, msg);
            }
        }
        for (field, msg) in self.async_errors.iter() {
            if self.is_field_visible(field) && !merged.contains(field) {
                merged.insert(field, msg);
            }
        }
        merged
    }

    /// Returns the raw error for `field` if visible (ignoring touched/mode gating).
    #[must_use]
    pub fn field_error(&self, field: &str) -> Option<&str> {
        if !self.is_field_visible(field) {
            return None;
        }
        self.parse_errors
            .get(field)
            .or_else(|| self.draft.field_error(field))
            .or_else(|| self.async_errors.get(field))
    }

    /// Returns the error that should currently be displayed inline for `field`, honoring
    /// [`ValidationMode`], `touched`, `submitted`, and field visibility.
    #[must_use]
    pub fn visible_field_error(&self, field: &str) -> Option<&str> {
        if !self.is_field_visible(field) {
            return None;
        }
        let err = self.field_error(field)?;
        let show = match self.validation_mode {
            ValidationMode::OnChange => true,
            ValidationMode::OnBlur | ValidationMode::OnBlurThenChange => {
                self.submitted
                    || self.is_touched(field)
                    || self.parse_errors.contains(field)
                    || self.async_errors.contains(field)
            }
            ValidationMode::OnSubmit => self.submitted,
        };
        show.then_some(err)
    }

    /// Returns all currently visible errors honoring [`ValidationMode`], `touched`, `submitted`,
    /// and field visibility.
    #[must_use]
    pub fn visible_errors(&self) -> FieldErrors {
        let mut out = FieldErrors::new();
        for (field, msg) in self.effective_errors().iter() {
            if self.visible_field_error(field).is_some() {
                out.insert(field, msg);
            }
        }
        out
    }

    /// Returns `true` if `ticket` is still the active in-flight async validation for its field.
    #[must_use]
    pub fn is_async_ticket_current(&self, ticket: &AsyncValidateTicket) -> bool {
        self.active_async.get(ticket.field.as_ref()) == Some(ticket)
            && ticket.revision == self.draft.revision()
            && self.is_field_visible(ticket.field.as_ref())
    }

    /// Starts an async validation run for `field`, superseding any earlier run on the same field.
    pub fn begin_async_validation(
        &mut self,
        field: impl Into<SharedString>,
    ) -> AsyncValidateTicket {
        let key = field.into();
        let ticket = AsyncValidateTicket {
            field: key.clone(),
            token: self.next_async_token,
            revision: self.draft.revision(),
        };
        self.next_async_token = self.next_async_token.saturating_add(1);
        self.field_meta_mut(key.clone()).validating = true;
        self.active_async.insert(key, ticket.clone());
        ticket
    }

    /// Applies an async validation completion if `ticket` is still active and current.
    pub fn complete_async_validation(
        &mut self,
        ticket: &AsyncValidateTicket,
        result: Result<(), String>,
    ) -> AsyncValidateOutcome {
        let is_current = self
            .active_async
            .get(ticket.field.as_ref())
            .is_some_and(|active| active == ticket)
            && self.draft.revision() == ticket.revision
            && self.is_field_visible(ticket.field.as_ref());
        if !is_current {
            return AsyncValidateOutcome::IgnoredStale;
        }
        let _ = self.active_async.remove(ticket.field.as_ref());
        if let Some(meta) = self.fields.get_mut(ticket.field.as_ref()) {
            meta.validating = false;
        }
        match result {
            Ok(()) => {
                let _ = self.async_errors.remove(ticket.field.as_ref());
            }
            Err(msg) => self.async_errors.insert(ticket.field.as_ref(), msg),
        }
        AsyncValidateOutcome::Applied
    }

    pub fn cancel_async_validation(&mut self, field: &str) {
        let _ = self.active_async.remove(field);
        if let Some(meta) = self.fields.get_mut(field) {
            meta.validating = false;
        }
    }

    pub fn cancel_all_async_validations(&mut self) {
        self.active_async.clear();
        for meta in self.fields.values_mut() {
            meta.validating = false;
        }
    }

    pub fn undo(&mut self) -> bool {
        if !self.draft.undo() {
            return false;
        }
        self.after_history_step();
        true
    }

    pub fn redo(&mut self) -> bool {
        if !self.draft.redo() {
            return false;
        }
        self.after_history_step();
        true
    }

    pub fn revert(&mut self) -> bool {
        let had_parse = !self.parse_errors.is_empty();
        let changed = self.draft.revert();
        self.parse_errors.clear();
        self.async_errors.clear();
        self.cancel_all_async_validations();
        self.dirty_fields.clear();
        self.submitted = false;
        changed || had_parse
    }

    pub fn reset_to(&mut self, next: T) {
        self.draft.reset_to(next);
        self.submitted = false;
        self.dirty_fields.clear();
        self.parse_errors.clear();
        self.async_errors.clear();
        self.cancel_all_async_validations();
        for meta in self.fields.values_mut() {
            meta.touched = false;
            meta.validating = false;
        }
    }

    pub fn update_saved_baseline(&mut self, next_saved: T) -> bool {
        let changed = self.draft.update_saved_baseline(next_saved);
        if !self.draft.is_dirty() {
            self.dirty_fields.clear();
        }
        changed
    }

    /// Validates all visible fields (sync + parse + async) and starts an async save.
    pub fn begin_save(&mut self) -> Result<(SaveTicket, T), DraftSaveBlocked> {
        self.submitted = true;
        let _ = self.validate_sync_only();
        let effective = self.effective_errors();
        if !effective.is_valid() {
            self.draft.set_errors(effective.clone());
            return Err(DraftSaveBlocked::ValidationFailed(effective));
        }
        self.draft.begin_save_with(move |_| FieldErrors::new())
    }

    /// Completes an async save started by [`Self::begin_save`].
    pub fn complete_save(&mut self, ticket: SaveTicket, result: Result<(), String>) -> SaveOutcome {
        let outcome = self.draft.complete_save(ticket, result);
        if matches!(outcome, SaveOutcome::CommittedClean) {
            self.dirty_fields.clear();
            self.submitted = false;
        }
        outcome
    }

    fn should_validate_on_change(&self, field: &str) -> bool {
        match self.validation_mode {
            ValidationMode::OnChange => true,
            ValidationMode::OnBlurThenChange => self.submitted || self.is_touched(field),
            ValidationMode::OnBlur | ValidationMode::OnSubmit => self.submitted,
        }
    }

    fn validate_sync_only(&mut self) -> bool {
        let mut errs = self
            .validator
            .as_ref()
            .map_or_else(FieldErrors::new, |v| v(self.draft.draft()));
        let hidden: Vec<String> = errs
            .iter()
            .filter(|(k, _)| !self.is_field_visible(k))
            .map(|(k, _)| k.to_owned())
            .collect();
        for key in hidden {
            let _ = errs.remove(&key);
        }
        self.draft.set_errors(errs);
        self.draft.errors().is_valid()
    }

    fn after_history_step(&mut self) {
        self.parse_errors.clear();
        self.async_errors.clear();
        self.cancel_all_async_validations();
        if !self.draft.is_dirty() {
            self.dirty_fields.clear();
        }
        if !matches!(self.validation_mode, ValidationMode::OnSubmit) || self.submitted {
            let _ = self.validate_sync_only();
        }
    }
}
