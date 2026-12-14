//! Select, optional select, slider, and date picker widget bindings for [`FormState`].

use std::ops::RangeInclusive;

use gpui_kit::{AppContext as _, Context, SharedString, Window};

use crate::upstream::{
    Date, DatePickerEvent, DatePickerState, SearchableListDelegate as _, SearchableVec,
    SelectEvent, SelectState, SliderEvent, SliderState,
};

use super::bindings::{FieldBinding, FormSelectOption};
use super::state::FormState;

impl<T: Clone + PartialEq + 'static> FormState<T> {
    /// Binds a required single-select field (`V`) to an owned [`SelectState`].
    #[must_use]
    pub fn bind_select<V>(
        mut self,
        key: impl Into<SharedString>,
        options: Vec<FormSelectOption<V>>,
        get: impl Fn(&T) -> V + 'static,
        set: impl Fn(&mut T, V) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self
    where
        V: Clone + PartialEq + 'static,
    {
        let key = key.into();
        let initial = get(self.core.draft());
        let delegate = SearchableVec::new(options);
        let initial_ix = delegate.position(&initial);
        let select = cx.new(|cx| SelectState::new(delegate, initial_ix, window, cx));
        let sub_key = key.clone();
        let sub = cx.subscribe_in(
            &select,
            window,
            move |this, _, ev: &SelectEvent<SearchableVec<FormSelectOption<V>>>, _, cx| {
                let SelectEvent::Confirm(Some(val)) = ev else {
                    return;
                };
                let next = val.clone();
                this.handle_widget_edit(&sub_key, |m| set(m, next), cx);
                this.handle_widget_blur(&sub_key, cx);
            },
        );
        let sync_select = select.clone();
        self.register_binding(
            key,
            FieldBinding::Select {
                entity: Box::new(select),
                sync: Box::new(move |model, window, cx| {
                    let desired = get(model);
                    if sync_select.read(cx).selected_value() != Some(&desired) {
                        sync_select.update(cx, |s, cx| s.set_selected_value(&desired, window, cx));
                    }
                }),
            },
            sub,
        );
        self
    }

    /// Binds an optional single-select field (`Option<V>`) to an owned [`SelectState`].
    #[must_use]
    pub fn bind_optional_select<V>(
        mut self,
        key: impl Into<SharedString>,
        options: Vec<FormSelectOption<V>>,
        get: impl Fn(&T) -> Option<V> + 'static,
        set: impl Fn(&mut T, Option<V>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self
    where
        V: Clone + PartialEq + 'static,
    {
        let key = key.into();
        let initial = get(self.core.draft());
        let delegate = SearchableVec::new(options);
        let initial_ix = initial.as_ref().and_then(|v| delegate.position(v));
        let select = cx.new(|cx| SelectState::new(delegate, initial_ix, window, cx));
        let sub_key = key.clone();
        let sub = cx.subscribe_in(
            &select,
            window,
            move |this, _, ev: &SelectEvent<SearchableVec<FormSelectOption<V>>>, _, cx| {
                let SelectEvent::Confirm(val) = ev;
                let next = val.clone();
                this.handle_widget_edit(&sub_key, |m| set(m, next), cx);
                this.handle_widget_blur(&sub_key, cx);
            },
        );
        let sync_select = select.clone();
        self.register_binding(
            key,
            FieldBinding::Select {
                entity: Box::new(select),
                sync: Box::new(move |model, window, cx| {
                    let desired = get(model);
                    let current = sync_select.read(cx).selected_value();
                    if current != desired.as_ref() {
                        sync_select.update(cx, |s, cx| match &desired {
                            Some(v) => s.set_selected_value(v, window, cx),
                            None => s.set_selected_index(None, window, cx),
                        });
                    }
                }),
            },
            sub,
        );
        self
    }

    /// Binds an `f32` range slider field (`(range, step)`) to an owned [`SliderState`].
    #[must_use]
    pub fn bind_slider(
        mut self,
        key: impl Into<SharedString>,
        (range, step): (RangeInclusive<f32>, f32),
        get: impl Fn(&T) -> f32 + 'static,
        set: impl Fn(&mut T, f32) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let key = key.into();
        let (min, max) = (*range.start(), *range.end());
        let initial = get(self.core.draft()).clamp(min, max);
        let slider = cx.new(|_| {
            SliderState::new()
                .min(min)
                .max(max)
                .step(step)
                .default_value(initial)
        });
        let sub_key = key.clone();
        let sub = cx.subscribe_in(
            &slider,
            window,
            move |this, _, ev: &SliderEvent, _, cx| match ev {
                SliderEvent::Change(val) => {
                    let next = val.end();
                    this.handle_widget_edit(&sub_key, |m| set(m, next), cx);
                }
                SliderEvent::Release(val) => {
                    let next = val.end();
                    this.handle_widget_edit(&sub_key, |m| set(m, next), cx);
                    this.handle_widget_blur(&sub_key, cx);
                }
            },
        );
        self.register_binding(
            key,
            FieldBinding::Slider {
                state: slider,
                get: Box::new(get),
            },
            sub,
        );
        self
    }

    /// Binds a [`Date`] field (`Date::Single(Option<...>)` or `Date::Range(...)`) to an owned
    /// [`DatePickerState`].
    #[must_use]
    pub fn bind_date(
        mut self,
        key: impl Into<SharedString>,
        get: impl Fn(&T) -> Date + 'static,
        set: impl Fn(&mut T, Date) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let key = key.into();
        let initial = get(self.core.draft());
        let picker = cx.new(|cx| {
            let mut state = DatePickerState::new(window, cx);
            state.set_date(initial, window, cx);
            state
        });
        let sub_key = key.clone();
        let sub = cx.subscribe_in(
            &picker,
            window,
            move |this, _, ev: &DatePickerEvent, _, cx| {
                let DatePickerEvent::Change(dt) = ev;
                let next = dt.date();
                this.handle_widget_edit(&sub_key, |m| set(m, next), cx);
                this.handle_widget_blur(&sub_key, cx);
            },
        );
        self.register_binding(
            key,
            FieldBinding::Date {
                state: picker,
                get: Box::new(get),
            },
            sub,
        );
        self
    }
}
