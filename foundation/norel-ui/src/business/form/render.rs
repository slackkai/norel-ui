//! Low-boilerplate, composable field rendering helpers for [`FormState`].
//!
//! Renders bound stateful controls (`text_field`, `textarea_field`, `select_field`,
//! `slider_field`, `date_field`), stateless controlled widgets (`FormControl::checkbox`,
//! `switch`, `radio_group`, `stepper`), and arbitrary custom GPUI elements (`field`) with
//! automatic error visibility, disabled state, and conditional field visibility.

use std::sync::Arc;

use gpui_kit::component::h_flex;
use gpui_kit::{
    AnyElement, App, ElementId, Entity, IntoElement, ParentElement as _, Pixels, SharedString,
    Styled as _, div, px,
};

use crate::datetime::NorelDatePicker;
use crate::form_controls::{NorelCheckbox, NorelField, NorelRadioGroup, NorelRadioOption};
use crate::form_inputs::{NorelStepper, NorelTextareaFrame};
use crate::input_frame::NorelInputFrame;
use crate::picker::NorelSelect;
use crate::switch::NorelSwitch;
use crate::theme_bridge::{norel_mono_font, rgba_to_hsla, with_active_design_state};
use crate::upstream::Slider;

use super::state::FormState;

fn control_id(prefix: &'static str, key: SharedString) -> ElementId {
    ElementId::NamedChild(Arc::new(ElementId::from(prefix)), key)
}

impl<T: Clone + PartialEq + 'static> FormState<T> {
    /// Wraps any custom GPUI control inside [`NorelField`] with automatic visible error binding
    /// (escape hatch for custom widgets).
    #[must_use]
    pub fn field(
        &self,
        key: &str,
        label: impl Into<SharedString>,
        control: impl IntoElement,
    ) -> NorelField {
        NorelField::new(label, control).error_opt(self.visible_field_error(key))
    }

    /// Renders a bound single-line text, password, or numeric field inside [`NorelField`] with
    /// automatic `invalid`, `error_opt`, `disabled`, `cleanable`, and `mask_toggle` wiring.
    ///
    /// Returns an empty element when the field is hidden via [`Self::set_field_visible`].
    #[must_use]
    pub fn text_field(&self, key: &str, label: impl Into<SharedString>) -> AnyElement {
        self.text_field_with(key, label, false, None)
    }

    /// Renders a bound single-line text, password, or numeric field with explicit `required` and
    /// optional `helper` copy.
    #[must_use]
    pub fn text_field_with(
        &self,
        key: &str,
        label: impl Into<SharedString>,
        required: bool,
        helper: Option<SharedString>,
    ) -> AnyElement {
        if !self.is_field_visible(key) {
            return div().into_any_element();
        }
        let Some(input) = self.input_state(key) else {
            return div().into_any_element();
        };
        let label: SharedString = label.into();
        let (is_password, cleanable) = self.text_flags(key).unwrap_or((false, false));
        let err = self.visible_field_error(key);
        let frame = NorelInputFrame::new(input)
            .cleanable(cleanable)
            .mask_toggle(is_password)
            .invalid(err.is_some())
            .disabled(self.is_field_disabled(key))
            .aria_label(label.clone());
        apply_field_meta(NorelField::new(label, frame), required, helper, err).into_any_element()
    }

    /// Renders a bound multiline field inside [`NorelField`] + [`NorelTextareaFrame`].
    #[must_use]
    pub fn textarea_field(
        &self,
        key: &str,
        label: impl Into<SharedString>,
        height: Pixels,
        required: bool,
        helper: Option<SharedString>,
    ) -> AnyElement {
        if !self.is_field_visible(key) {
            return div().into_any_element();
        }
        let Some(ta) = self.textarea_state(key) else {
            return div().into_any_element();
        };
        let label: SharedString = label.into();
        let err = self.visible_field_error(key);
        let frame = NorelTextareaFrame::new(ta)
            .height(height)
            .invalid(err.is_some())
            .disabled(self.is_field_disabled(key))
            .aria_label(label.clone());
        apply_field_meta(NorelField::new(label, frame), required, helper, err).into_any_element()
    }

    /// Renders a bound single-select field inside [`NorelField`] + [`NorelSelect`].
    #[must_use]
    pub fn select_field<V: Clone + PartialEq + 'static>(
        &self,
        key: &str,
        label: impl Into<SharedString>,
        placeholder: impl Into<SharedString>,
        cleanable: bool,
        required: bool,
    ) -> AnyElement {
        if !self.is_field_visible(key) {
            return div().into_any_element();
        }
        let Some(sel) = self.select_state::<V>(key) else {
            return div().into_any_element();
        };
        let label: SharedString = label.into();
        let err = self.visible_field_error(key);
        let picker = NorelSelect::new(sel)
            .placeholder(placeholder)
            .cleanable(cleanable)
            .invalid(err.is_some())
            .disabled(self.is_field_disabled(key))
            .aria_label(label.clone());
        apply_field_meta(NorelField::new(label, picker), required, None, err).into_any_element()
    }

    /// Renders a bound slider field inside [`NorelField`] with an optional formatted readout.
    #[must_use]
    pub fn slider_field(
        &self,
        key: &str,
        label: impl Into<SharedString>,
        readout: Option<SharedString>,
        cx: &App,
    ) -> AnyElement {
        if !self.is_field_visible(key) {
            return div().into_any_element();
        }
        let Some(slider) = self.slider_state(key) else {
            return div().into_any_element();
        };
        let label: SharedString = label.into();
        let err = self.visible_field_error(key);
        let control = Slider::new(slider)
            .disabled(self.is_field_disabled(key))
            .accessibility_label(label.clone());
        let body: AnyElement = if let Some(value_text) = readout {
            let (caption_px, muted) = with_active_design_state(cx, |preset, _| {
                (
                    preset.style.typography.caption_px,
                    rgba_to_hsla(preset.style.colors.on_surface_muted),
                )
            });
            h_flex()
                .w_full()
                .items_center()
                .gap(px(10.0))
                .child(div().flex_1().min_w(px(0.0)).child(control))
                .child(
                    div()
                        .flex_shrink_0()
                        .font_family(norel_mono_font(cx))
                        .text_size(px(caption_px))
                        .text_color(muted)
                        .child(value_text),
                )
                .into_any_element()
        } else {
            control.into_any_element()
        };
        apply_field_meta(NorelField::new(label, body), false, None, err).into_any_element()
    }

    /// Renders a bound date picker field inside [`NorelField`] + [`NorelDatePicker`].
    #[must_use]
    pub fn date_field(
        &self,
        key: &str,
        label: impl Into<SharedString>,
        placeholder: impl Into<SharedString>,
        cleanable: bool,
        required: bool,
    ) -> AnyElement {
        if !self.is_field_visible(key) {
            return div().into_any_element();
        }
        let Some(picker) = self.date_picker_state(key) else {
            return div().into_any_element();
        };
        let err = self.visible_field_error(key);
        let dp = NorelDatePicker::new(picker)
            .placeholder(placeholder)
            .cleanable(cleanable)
            .invalid(err.is_some())
            .disabled(self.is_field_disabled(key));
        apply_field_meta(NorelField::new(label, dp), required, None, err).into_any_element()
    }
}

/// Stateless controlled-widget bindings backed directly by an `Entity<FormState<T>>` (zero extra
/// GPUI entities or manual subscriptions required).
pub struct FormControl;

impl FormControl {
    /// Renders a two-way bound [`NorelCheckbox`] connected to `form`.
    #[must_use]
    pub fn checkbox<T: Clone + PartialEq + 'static>(
        form: &Entity<FormState<T>>,
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        get: impl Fn(&T) -> bool,
        set: impl Fn(&mut T, bool) + 'static,
        cx: &App,
    ) -> AnyElement {
        let key = key.into();
        let state = form.read(cx);
        if !state.is_field_visible(key.as_ref()) {
            return div().into_any_element();
        }
        let checked = get(state.draft());
        let disabled = state.is_field_disabled(key.as_ref());
        let weak = form.downgrade();
        let cb_key = key.clone();
        NorelCheckbox::new(control_id("form-cb", key))
            .label(label)
            .checked(checked)
            .disabled(disabled)
            .on_change(move |next, _, w, cx| {
                let _ = weak.update(cx, |f, cx| {
                    let _ = f.edit_field(cb_key.clone(), |m| set(m, next), w, cx);
                    f.mark_touched(cb_key.clone(), cx);
                });
            })
            .into_any_element()
    }

    /// Renders a two-way bound [`NorelSwitch`] connected to `form`.
    #[must_use]
    pub fn switch<T: Clone + PartialEq + 'static>(
        form: &Entity<FormState<T>>,
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        get: impl Fn(&T) -> bool,
        set: impl Fn(&mut T, bool) + 'static,
        cx: &App,
    ) -> AnyElement {
        let key = key.into();
        let state = form.read(cx);
        if !state.is_field_visible(key.as_ref()) {
            return div().into_any_element();
        }
        let checked = get(state.draft());
        let disabled = state.is_field_disabled(key.as_ref());
        let weak = form.downgrade();
        let cb_key = key.clone();
        NorelSwitch::new(control_id("form-sw", key))
            .label(label)
            .checked(checked)
            .disabled(disabled)
            .on_change(move |next, _, w, cx| {
                let _ = weak.update(cx, |f, cx| {
                    let _ = f.edit_field(cb_key.clone(), |m| set(m, next), w, cx);
                    f.mark_touched(cb_key.clone(), cx);
                });
            })
            .into_any_element()
    }

    /// Renders a two-way bound [`NorelRadioGroup`] wrapped in [`NorelField`].
    #[must_use]
    pub fn radio_group<T: Clone + PartialEq + 'static>(
        form: &Entity<FormState<T>>,
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        options: Vec<NorelRadioOption>,
        get: impl Fn(&T) -> SharedString,
        set: impl Fn(&mut T, SharedString) + 'static,
        cx: &App,
    ) -> AnyElement {
        let key = key.into();
        let state = form.read(cx);
        if !state.is_field_visible(key.as_ref()) {
            return div().into_any_element();
        }
        let active = get(state.draft());
        let disabled = state.is_field_disabled(key.as_ref());
        let err = state.visible_field_error(key.as_ref()).map(str::to_owned);
        let weak = form.downgrade();
        let cb_key = key.clone();
        let group = NorelRadioGroup::new(control_id("form-radio", key), options, active)
            .disabled(disabled)
            .on_change(move |next, w, cx| {
                let val = next.clone();
                let _ = weak.update(cx, |f, cx| {
                    let _ = f.edit_field(cb_key.clone(), |m| set(m, val), w, cx);
                    f.mark_touched(cb_key.clone(), cx);
                });
            });
        NorelField::new(label, group)
            .error_opt(err)
            .into_any_element()
    }

    /// Renders a two-way bound [`NorelStepper`] wrapped in [`NorelField`].
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn stepper<T: Clone + PartialEq + 'static>(
        form: &Entity<FormState<T>>,
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        range: std::ops::RangeInclusive<f64>,
        step: f64,
        precision: usize,
        suffix: Option<SharedString>,
        get: impl Fn(&T) -> f64,
        set: impl Fn(&mut T, f64) + 'static,
        cx: &App,
    ) -> AnyElement {
        let key = key.into();
        let state = form.read(cx);
        if !state.is_field_visible(key.as_ref()) {
            return div().into_any_element();
        }
        let value = get(state.draft());
        let disabled = state.is_field_disabled(key.as_ref());
        let err = state.visible_field_error(key.as_ref()).map(str::to_owned);
        let weak = form.downgrade();
        let cb_key = key.clone();
        let mut stepper = NorelStepper::new(control_id("form-step", key), value)
            .min(*range.start())
            .max(*range.end())
            .step(step)
            .precision(precision)
            .disabled(disabled)
            .on_change(move |next, w, cx| {
                let _ = weak.update(cx, |f, cx| {
                    let _ = f.edit_field(cb_key.clone(), |m| set(m, next), w, cx);
                    f.mark_touched(cb_key.clone(), cx);
                });
            });
        if let Some(sfx) = suffix {
            stepper = stepper.suffix(sfx);
        }
        NorelField::new(label, stepper)
            .error_opt(err)
            .into_any_element()
    }
}

fn apply_field_meta(
    mut field: NorelField,
    required: bool,
    helper: Option<SharedString>,
    err: Option<&str>,
) -> NorelField {
    field = field.required(required).error_opt(err);
    if let Some(h) = helper {
        field = field.helper(h);
    }
    field
}
