//! Pure-Rust form state core ([`FormCore`]) layered directly over [`DraftController`],
//! [`FieldErrors`], and [`FormValidate`] with zero competing draft state.

use std::collections::{HashMap, HashSet};

use gpui_kit::SharedString;

use crate::business::draft::{DraftController, SaveState};
use crate::business::validation::{FieldErrors, FormValidate};

pub(super) type ValidatorFn<T> = Box<dyn Fn(&T) -> FieldErrors>;

/// Controls when validation errors become visible on rendered form fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ValidationMode {
    /// Show errors immediately as fields change.
    OnChange,
    /// Show errors once a field has blurred (been touched) or the form has been submitted;
    /// once shown, keep updating as the user edits so errors clear immediately when fixed.
    #[default]
    OnBlurThenChange,
    /// Validate and reveal errors only when a field blurs or when the form is submitted.
    OnBlur,
    /// Suppress inline field errors until the user attempts to submit the form.
    OnSubmit,
}

/// Monotonic token matching an in-flight async field validation so stale or superseded responses
/// are safely discarded.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AsyncValidateTicket {
    pub(super) field: SharedString,
    pub(super) token: u64,
    pub(super) revision: u64,
}

impl AsyncValidateTicket {
    /// Field key associated with this async validation request.
    #[must_use]
    pub fn field(&self) -> &str {
        self.field.as_ref()
    }

    /// Monotonic token uniquely identifying this async validation run.
    #[must_use]
    pub const fn token(&self) -> u64 {
        self.token
    }

    /// Draft revision snapshotted when validation started.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }
}

/// Outcome returned by [`FormCore::complete_async_validation`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AsyncValidateOutcome {
    /// Result belonged to the latest active request for this field and was applied.
    Applied,
    /// Result belonged to an older edit, canceled request, or previous record and was dropped.
    IgnoredStale,
}

/// Per-field interaction and visibility metadata tracked in O(1) per field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldMeta {
    pub touched: bool,
    pub visible: bool,
    pub disabled: bool,
    pub validating: bool,
}

impl Default for FieldMeta {
    fn default() -> Self {
        Self {
            touched: false,
            visible: true,
            disabled: false,
            validating: false,
        }
    }
}

/// Pure-Rust form controller wrapping [`DraftController<T>`] with validation modes,
/// per-field touched/dirty/visible/disabled metadata, numeric/custom parse error tracking,
/// and stale-safe async field validation.
pub struct FormCore<T> {
    pub(super) draft: DraftController<T>,
    pub(super) validator: Option<ValidatorFn<T>>,
    pub(super) validation_mode: ValidationMode,
    pub(super) submitted: bool,
    pub(super) disabled: bool,
    pub(super) disable_while_saving: bool,
    pub(super) fields: HashMap<SharedString, FieldMeta>,
    pub(super) dirty_fields: HashSet<SharedString>,
    pub(super) parse_errors: FieldErrors,
    pub(super) async_errors: FieldErrors,
    pub(super) active_async: HashMap<SharedString, AsyncValidateTicket>,
    pub(super) next_async_token: u64,
}

impl<T: Clone + PartialEq> FormCore<T> {
    /// Creates a clean [`FormCore`] anchored on `initial`.
    #[must_use]
    pub fn new(initial: T) -> Self {
        Self {
            draft: DraftController::new(initial),
            validator: None,
            validation_mode: ValidationMode::default(),
            submitted: false,
            disabled: false,
            disable_while_saving: false,
            fields: HashMap::new(),
            dirty_fields: HashSet::new(),
            parse_errors: FieldErrors::new(),
            async_errors: FieldErrors::new(),
            active_async: HashMap::new(),
            next_async_token: 1,
        }
    }

    /// Configures maximum undo history depth on the underlying [`DraftController`].
    #[must_use]
    pub fn with_max_history(mut self, max_history: usize) -> Self {
        self.draft = self.draft.with_max_history(max_history);
        self
    }

    /// Registers a synchronous field + cross-field validator closure.
    #[must_use]
    pub fn with_validator(mut self, validator: impl Fn(&T) -> FieldErrors + 'static) -> Self {
        self.validator = Some(Box::new(validator));
        self
    }

    /// Configures when inline errors become visible (default: [`ValidationMode::OnBlurThenChange`]).
    #[must_use]
    pub const fn with_validation_mode(mut self, mode: ValidationMode) -> Self {
        self.validation_mode = mode;
        self
    }

    /// Controls whether form controls are automatically disabled while an async save is in flight
    /// (default: `false`, preserving edit-during-save workflows).
    #[must_use]
    pub const fn with_disable_while_saving(mut self, disable: bool) -> Self {
        self.disable_while_saving = disable;
        self
    }

    #[must_use]
    pub const fn draft(&self) -> &T {
        self.draft.draft()
    }

    #[must_use]
    pub const fn saved(&self) -> &T {
        self.draft.saved()
    }

    #[must_use]
    pub const fn draft_controller(&self) -> &DraftController<T> {
        &self.draft
    }

    pub fn draft_controller_mut(&mut self) -> &mut DraftController<T> {
        &mut self.draft
    }

    #[must_use]
    pub const fn validation_mode(&self) -> ValidationMode {
        self.validation_mode
    }

    pub fn set_validation_mode(&mut self, mode: ValidationMode) {
        self.validation_mode = mode;
    }

    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.draft.revision()
    }

    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.draft.is_dirty() || !self.parse_errors.is_empty()
    }

    #[must_use]
    pub fn is_field_dirty(&self, field: &str) -> bool {
        self.dirty_fields.contains(field) || self.parse_errors.contains(field)
    }

    #[must_use]
    pub fn is_touched(&self, field: &str) -> bool {
        self.fields.get(field).is_some_and(|meta| meta.touched)
    }

    #[must_use]
    pub fn any_touched(&self) -> bool {
        self.fields.values().any(|meta| meta.touched)
    }

    #[must_use]
    pub const fn is_submitted(&self) -> bool {
        self.submitted
    }

    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled || (self.disable_while_saving && self.draft.is_saving())
    }

    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
    }

    #[must_use]
    pub fn is_field_disabled(&self, field: &str) -> bool {
        self.is_disabled() || self.fields.get(field).is_some_and(|meta| meta.disabled)
    }

    pub fn set_field_disabled(&mut self, field: impl Into<SharedString>, disabled: bool) {
        self.field_meta_mut(field).disabled = disabled;
    }

    #[must_use]
    pub fn is_field_visible(&self, field: &str) -> bool {
        self.fields.get(field).is_none_or(|meta| meta.visible)
    }

    #[must_use]
    pub const fn is_saving(&self) -> bool {
        self.draft.is_saving()
    }

    #[must_use]
    pub const fn save_state(&self) -> &SaveState {
        self.draft.save_state()
    }

    #[must_use]
    pub fn is_validating(&self) -> bool {
        !self.active_async.is_empty()
    }

    #[must_use]
    pub fn is_field_validating(&self, field: &str) -> bool {
        self.active_async.contains_key(field)
    }

    #[must_use]
    pub fn can_undo(&self) -> bool {
        self.draft.can_undo()
    }

    #[must_use]
    pub fn can_redo(&self) -> bool {
        self.draft.can_redo()
    }

    pub(super) fn field_meta_mut(&mut self, field: impl Into<SharedString>) -> &mut FieldMeta {
        self.fields.entry(field.into()).or_default()
    }
}

impl<T: Clone + PartialEq + FormValidate + 'static> FormCore<T> {
    /// Wires [`FormValidate::validate`] as the synchronous form validator.
    #[must_use]
    pub fn with_form_validate(self) -> Self {
        self.with_validator(FormValidate::validate)
    }
}
