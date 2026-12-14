//! Internal typed widget binding adapters for [`super::FormState`].
//!
//! Preserves cursor position, selection range, and active CJK IME composition when synchronizing
//! `InputState` / `TextareaState` from programmatic edits, and uses `Box<dyn Any>` type erasure
//! so a single `FormState<T>` can host heterogeneous `SelectState` types without extra generics.

use std::any::Any;

use gpui_kit::component::searchable_list::SearchableListItem;
use gpui_kit::{App, Entity, SharedString, Window};

use crate::upstream::{Date, DatePickerState, InputState, SelectState, SliderState, TextareaState};

/// Sync strategy controlling whether active cursor/selection and IME composition are preserved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SyncMode {
    /// Same-record update (external edit, undo, redo, revert): never clobber an active IME
    /// composition, skip unchanged inputs, and preserve clamped selection on changed text inputs.
    PreserveEditing,
    /// Record switch or hard reset (`reset_to`): synchronize every bound control cleanly.
    ResetRecord,
}

/// Reusable option item for [`super::FormState::bind_select`] / [`super::FormState::bind_optional_select`]
/// implementing upstream [`SearchableListItem`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormSelectOption<V> {
    pub value: V,
    pub label: SharedString,
    pub keywords: SharedString,
}

impl<V> FormSelectOption<V> {
    /// Creates a selectable option pairing domain `value` with display `label`.
    #[must_use]
    pub fn new(value: V, label: impl Into<SharedString>) -> Self {
        Self {
            value,
            label: label.into(),
            keywords: SharedString::default(),
        }
    }

    /// Attaches extra searchable keywords (e.g. bilingual aliases or abbreviations).
    #[must_use]
    pub fn keywords(mut self, keywords: impl Into<SharedString>) -> Self {
        self.keywords = keywords.into();
        self
    }
}

impl<V: Clone + PartialEq + 'static> SearchableListItem for FormSelectOption<V> {
    type Value = V;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn value(&self) -> &Self::Value {
        &self.value
    }

    fn matches(&self, query: &str) -> bool {
        let q = query.trim();
        if q.is_empty() {
            return true;
        }
        let q_lower = q.to_lowercase();
        self.label.to_lowercase().contains(&q_lower)
            || (!self.keywords.is_empty() && self.keywords.to_lowercase().contains(&q_lower))
    }
}

/// Configuration for single-line text, password, and numeric text form fields.
#[derive(Clone, Debug, Default)]
pub struct TextFieldOpts {
    pub placeholder: Option<SharedString>,
    pub cleanable: bool,
    pub masked: bool,
    pub mask_toggle: bool,
}

impl TextFieldOpts {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    #[must_use]
    pub const fn cleanable(mut self, cleanable: bool) -> Self {
        self.cleanable = cleanable;
        self
    }

    #[must_use]
    pub const fn password(mut self) -> Self {
        self.masked = true;
        self.mask_toggle = true;
        self
    }
}

/// Configuration for numeric text inputs (`i32`, `u32`, `i64`, `u64`, `f32`, `f64`, etc.).
#[derive(Clone, Debug)]
pub struct NumberFieldOpts {
    pub placeholder: Option<SharedString>,
    pub invalid_message: SharedString,
    pub cleanable: bool,
}

impl Default for NumberFieldOpts {
    fn default() -> Self {
        Self {
            placeholder: None,
            invalid_message: "Enter a valid number".into(),
            cleanable: false,
        }
    }
}

impl NumberFieldOpts {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    #[must_use]
    pub fn invalid_message(mut self, message: impl Into<SharedString>) -> Self {
        self.invalid_message = message.into();
        self
    }

    #[must_use]
    pub const fn cleanable(mut self, cleanable: bool) -> Self {
        self.cleanable = cleanable;
        self
    }
}

type FormatTextFn<T> = Box<dyn Fn(&T) -> String>;
type MatchesTextFn<T> = Box<dyn Fn(&T, &str) -> bool>;
type SyncAnyFn<T> = Box<dyn Fn(&T, &mut Window, &mut App)>;

pub(crate) enum FieldBinding<T> {
    Text {
        state: Entity<InputState>,
        format: FormatTextFn<T>,
        matches_current: Option<MatchesTextFn<T>>,
        is_password: bool,
        cleanable: bool,
    },
    Textarea {
        state: Entity<TextareaState>,
        format: FormatTextFn<T>,
    },
    Select {
        entity: Box<dyn Any>,
        sync: SyncAnyFn<T>,
    },
    Slider {
        state: Entity<SliderState>,
        get: Box<dyn Fn(&T) -> f32>,
    },
    Date {
        state: Entity<DatePickerState>,
        get: Box<dyn Fn(&T) -> Date>,
    },
}

impl<T> FieldBinding<T> {
    pub(crate) fn sync(
        &self,
        model: &T,
        mode: SyncMode,
        has_parse_error: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        match self {
            Self::Text {
                state,
                format,
                matches_current,
                ..
            } => {
                let desired = format(model);
                sync_input_state(
                    state,
                    &desired,
                    matches_current.as_deref().map(|f| (f, model)),
                    mode,
                    has_parse_error,
                    window,
                    cx,
                );
            }
            Self::Textarea { state, format } => {
                let desired = format(model);
                sync_textarea_state(state, &desired, mode, window, cx);
            }
            Self::Select { sync, .. } => sync(model, window, cx),
            Self::Slider { state, get } => {
                let desired = get(model);
                if (state.read(cx).value().end() - desired).abs() > f32::EPSILON {
                    state.update(cx, |s, cx| s.set_value(desired, window, cx));
                }
            }
            Self::Date { state, get } => {
                let desired = get(model);
                if state.read(cx).date() != desired {
                    state.update(cx, |s, cx| s.set_date(desired, window, cx));
                }
            }
        }
    }

    pub(crate) fn input_state(&self) -> Option<&Entity<InputState>> {
        match self {
            Self::Text { state, .. } => Some(state),
            _ => None,
        }
    }

    pub(crate) fn text_flags(&self) -> Option<(bool, bool)> {
        match self {
            Self::Text {
                is_password,
                cleanable,
                ..
            } => Some((*is_password, *cleanable)),
            _ => None,
        }
    }

    pub(crate) fn textarea_state(&self) -> Option<&Entity<TextareaState>> {
        match self {
            Self::Textarea { state, .. } => Some(state),
            _ => None,
        }
    }

    pub(crate) fn select_state<V: Clone + PartialEq + 'static>(
        &self,
    ) -> Option<&Entity<SelectState<crate::upstream::SearchableVec<FormSelectOption<V>>>>> {
        match self {
            Self::Select { entity, .. } => entity.downcast_ref(),
            _ => None,
        }
    }

    pub(crate) fn slider_state(&self) -> Option<&Entity<SliderState>> {
        match self {
            Self::Slider { state, .. } => Some(state),
            _ => None,
        }
    }

    pub(crate) fn date_picker_state(&self) -> Option<&Entity<DatePickerState>> {
        match self {
            Self::Date { state, .. } => Some(state),
            _ => None,
        }
    }
}

type NumericMatcher<'a, T> = (&'a dyn Fn(&T, &str) -> bool, &'a T);

fn sync_input_state<T>(
    state: &Entity<InputState>,
    desired: &str,
    numeric_match: Option<NumericMatcher<'_, T>>,
    mode: SyncMode,
    has_parse_error: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let (current, composing, sel_range, sel_reversed) = {
        let s = state.read(cx);
        (
            s.value(),
            s.is_composing(),
            s.selected_range(),
            s.is_selection_reversed(),
        )
    };
    if mode == SyncMode::PreserveEditing {
        if composing {
            return;
        }
        if current.as_str() == desired {
            return;
        }
        if !has_parse_error
            && let Some((matches, model)) = numeric_match
            && matches(model, current.as_str())
        {
            return;
        }
    } else if !composing && !has_parse_error && current.as_str() == desired {
        return;
    }

    let next_len = desired.len();
    let desired_owned = desired.to_owned();
    state.update(cx, |input, cx| {
        input.set_value(desired_owned, window, cx);
        if mode == SyncMode::PreserveEditing {
            let start = sel_range.start.min(next_len);
            let end = sel_range.end.min(next_len);
            input.set_selected_range_with_direction(start..end, sel_reversed, cx);
        }
    });
}

fn sync_textarea_state(
    state: &Entity<TextareaState>,
    desired: &str,
    mode: SyncMode,
    window: &mut Window,
    cx: &mut App,
) {
    let (current, composing, sel_range, sel_reversed) = {
        let s = state.read(cx);
        (
            s.value(),
            s.is_composing(),
            s.selected_range(),
            s.is_selection_reversed(),
        )
    };
    if mode == SyncMode::PreserveEditing && (composing || current.as_str() == desired) {
        return;
    }
    if mode == SyncMode::ResetRecord && !composing && current.as_str() == desired {
        return;
    }
    let next_len = desired.len();
    let desired_owned = desired.to_owned();
    state.update(cx, |ta, cx| {
        ta.set_value(desired_owned, window, cx);
        if mode == SyncMode::PreserveEditing {
            let start = sel_range.start.min(next_len);
            let end = sel_range.end.min(next_len);
            ta.set_selected_range_with_direction(start..end, sel_reversed, cx);
        }
    });
}
