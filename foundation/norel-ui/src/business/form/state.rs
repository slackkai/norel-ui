//! GPUI [`FormState`] entity owning [`FormCore`], typed widget bindings, automatic subscriptions,
//! and debounced/stale-safe async validation tasks.

use std::collections::HashMap;

use gpui_kit::{Entity, EventEmitter, SharedString, Subscription, Task};

use crate::business::draft::{DraftController, SaveState};
use crate::business::validation::{FieldErrors, FormValidate};
use crate::upstream::{
    DatePickerState, InputState, SearchableVec, SelectState, SliderState, TextareaState,
};

use super::bindings::{FieldBinding, FormSelectOption};
use super::model::{FormCore, ValidationMode};

/// Events emitted by [`FormState`] so host views or coordinators can react without wiring
/// per-control subscriptions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormEvent {
    /// Draft value, parse error, or field state changed.
    Changed { field: Option<SharedString> },
    /// A bound input lost focus and was marked touched.
    Blurred { field: SharedString },
    /// User pressed Enter inside a single-line input (convenient for form submit).
    SubmitRequested { field: SharedString },
    /// Form was reset to a new record via [`FormState::reset_to`].
    Reset,
    /// Synchronous or asynchronous validation results changed.
    ValidationUpdated,
    /// Async save completed with a non-stale outcome.
    SaveCompleted,
}

pub(super) struct BoundEntry<T> {
    pub(super) binding: FieldBinding<T>,
    pub(super) _sub: Subscription,
}

/// Composable GPUI form state entity binding input widgets directly to a domain model `T`
/// backed by a single [`DraftController<T>`].
///
/// Dropping `Entity<FormState<T>>` automatically releases all widget subscriptions and cancels
/// any in-flight async validation tasks.
pub struct FormState<T> {
    pub(super) core: FormCore<T>,
    pub(super) bindings: HashMap<SharedString, BoundEntry<T>>,
    pub(super) syncing: bool,
    pub(super) async_tasks: HashMap<SharedString, Task<()>>,
}

impl<T: 'static> EventEmitter<FormEvent> for FormState<T> {}

impl<T: Clone + PartialEq + 'static> FormState<T> {
    /// Creates a new [`FormState`] anchored on `initial`.
    #[must_use]
    pub fn new(initial: T) -> Self {
        Self {
            core: FormCore::new(initial),
            bindings: HashMap::new(),
            syncing: false,
            async_tasks: HashMap::new(),
        }
    }

    #[must_use]
    pub fn with_max_history(mut self, max_history: usize) -> Self {
        self.core = self.core.with_max_history(max_history);
        self
    }

    #[must_use]
    pub fn with_validator(mut self, validator: impl Fn(&T) -> FieldErrors + 'static) -> Self {
        self.core = self.core.with_validator(validator);
        self
    }

    #[must_use]
    pub fn with_validation_mode(mut self, mode: ValidationMode) -> Self {
        self.core = self.core.with_validation_mode(mode);
        self
    }

    #[must_use]
    pub fn with_disable_while_saving(mut self, disable: bool) -> Self {
        self.core = self.core.with_disable_while_saving(disable);
        self
    }

    #[must_use]
    pub const fn core(&self) -> &FormCore<T> {
        &self.core
    }

    #[must_use]
    pub const fn draft(&self) -> &T {
        self.core.draft()
    }

    #[must_use]
    pub const fn saved(&self) -> &T {
        self.core.saved()
    }

    #[must_use]
    pub const fn draft_controller(&self) -> &DraftController<T> {
        self.core.draft_controller()
    }

    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.core.is_dirty()
    }

    #[must_use]
    pub fn is_field_dirty(&self, field: &str) -> bool {
        self.core.is_field_dirty(field)
    }

    #[must_use]
    pub fn is_touched(&self, field: &str) -> bool {
        self.core.is_touched(field)
    }

    #[must_use]
    pub fn any_touched(&self) -> bool {
        self.core.any_touched()
    }

    #[must_use]
    pub const fn is_submitted(&self) -> bool {
        self.core.is_submitted()
    }

    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.core.is_disabled()
    }

    #[must_use]
    pub fn is_field_disabled(&self, field: &str) -> bool {
        self.core.is_field_disabled(field)
    }

    #[must_use]
    pub fn is_field_visible(&self, field: &str) -> bool {
        self.core.is_field_visible(field)
    }

    #[must_use]
    pub const fn is_saving(&self) -> bool {
        self.core.is_saving()
    }

    #[must_use]
    pub fn is_validating(&self) -> bool {
        self.core.is_validating()
    }

    #[must_use]
    pub fn is_field_validating(&self, field: &str) -> bool {
        self.core.is_field_validating(field)
    }

    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.core.is_valid()
    }

    #[must_use]
    pub fn can_undo(&self) -> bool {
        self.core.can_undo()
    }

    #[must_use]
    pub fn can_redo(&self) -> bool {
        self.core.can_redo()
    }

    #[must_use]
    pub const fn save_state(&self) -> &SaveState {
        self.core.save_state()
    }

    #[must_use]
    pub fn effective_errors(&self) -> FieldErrors {
        self.core.effective_errors()
    }

    #[must_use]
    pub fn visible_errors(&self) -> FieldErrors {
        self.core.visible_errors()
    }

    #[must_use]
    pub fn field_error(&self, field: &str) -> Option<&str> {
        self.core.field_error(field)
    }

    #[must_use]
    pub fn visible_field_error(&self, field: &str) -> Option<&str> {
        self.core.visible_field_error(field)
    }

    /// Raw escape hatch: returns the bound [`Entity<InputState>`] for a text/password/number field.
    #[must_use]
    pub fn input_state(&self, field: &str) -> Option<&Entity<InputState>> {
        self.bindings.get(field)?.binding.input_state()
    }

    /// Raw escape hatch: returns the bound [`Entity<TextareaState>`] for a multiline field.
    #[must_use]
    pub fn textarea_state(&self, field: &str) -> Option<&Entity<TextareaState>> {
        self.bindings.get(field)?.binding.textarea_state()
    }

    /// Raw escape hatch: returns the bound [`Entity<SelectState>`] for a select field of value `V`.
    #[must_use]
    pub fn select_state<V: Clone + PartialEq + 'static>(
        &self,
        field: &str,
    ) -> Option<&Entity<SelectState<SearchableVec<FormSelectOption<V>>>>> {
        self.bindings.get(field)?.binding.select_state()
    }

    /// Raw escape hatch: returns the bound [`Entity<SliderState>`] for a slider field.
    #[must_use]
    pub fn slider_state(&self, field: &str) -> Option<&Entity<SliderState>> {
        self.bindings.get(field)?.binding.slider_state()
    }

    /// Raw escape hatch: returns the bound [`Entity<DatePickerState>`] for a date field.
    #[must_use]
    pub fn date_picker_state(&self, field: &str) -> Option<&Entity<DatePickerState>> {
        self.bindings.get(field)?.binding.date_picker_state()
    }

    pub(super) fn text_flags(&self, field: &str) -> Option<(bool, bool)> {
        self.bindings.get(field)?.binding.text_flags()
    }

    pub(super) fn register_binding(
        &mut self,
        key: SharedString,
        binding: FieldBinding<T>,
        sub: Subscription,
    ) {
        self.bindings.insert(key, BoundEntry { binding, _sub: sub });
    }
}

impl<T: Clone + PartialEq + FormValidate + 'static> FormState<T> {
    /// Wires [`FormValidate::validate`] as the synchronous form validator.
    #[must_use]
    pub fn with_form_validate(mut self) -> Self {
        self.core = self.core.with_form_validate();
        self
    }
}
