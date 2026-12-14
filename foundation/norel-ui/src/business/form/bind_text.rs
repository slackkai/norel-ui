//! Text, password, optional text, multiline, and numeric widget bindings for [`FormState`].

use std::fmt::Display;
use std::rc::Rc;
use std::str::FromStr;

use gpui_kit::{AppContext as _, Context, Entity, SharedString, Window};

use crate::upstream::{InputEvent, InputState, TextareaState};

use super::bindings::{FieldBinding, NumberFieldOpts, TextFieldOpts};
use super::state::FormState;

impl<T: Clone + PartialEq + 'static> FormState<T> {
    /// Binds a single-line `String` field to an owned [`InputState`].
    #[must_use]
    pub fn bind_text(
        self,
        key: impl Into<SharedString>,
        get: impl Fn(&T) -> &str + 'static,
        set: impl Fn(&mut T, String) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        self.bind_text_with(key, TextFieldOpts::default(), get, set, window, cx)
    }

    /// Binds a single-line `String` field with custom [`TextFieldOpts`].
    #[must_use]
    pub fn bind_text_with(
        mut self,
        key: impl Into<SharedString>,
        opts: TextFieldOpts,
        get: impl Fn(&T) -> &str + 'static,
        set: impl Fn(&mut T, String) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let key = key.into();
        let initial = get(self.core.draft()).to_owned();
        let input = build_input_state(initial, &opts, window, cx);
        let sub_key = key.clone();
        let sub = cx.subscribe_in(
            &input,
            window,
            move |this, st, ev: &InputEvent, _, cx| match ev {
                InputEvent::Change => {
                    if st.read(cx).is_composing() {
                        return;
                    }
                    let val = st.read(cx).value().to_string();
                    this.handle_widget_edit(&sub_key, |m| set(m, val), cx);
                }
                InputEvent::Blur => this.handle_widget_blur(&sub_key, cx),
                InputEvent::PressEnter { .. } => this.handle_widget_enter(&sub_key, cx),
                InputEvent::Focus => {}
            },
        );
        self.register_binding(
            key,
            FieldBinding::Text {
                state: input,
                format: Box::new(move |m| get(m).to_owned()),
                matches_current: None,
                is_password: opts.masked || opts.mask_toggle,
                cleanable: opts.cleanable,
            },
            sub,
        );
        self
    }

    /// Binds a masked password `String` field (with password mask toggle enabled by default).
    #[must_use]
    pub fn bind_password(
        self,
        key: impl Into<SharedString>,
        get: impl Fn(&T) -> &str + 'static,
        set: impl Fn(&mut T, String) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        self.bind_text_with(key, TextFieldOpts::new().password(), get, set, window, cx)
    }

    /// Binds an `Option<String>` field (blank text maps to `None`, non-empty maps to `Some`).
    #[must_use]
    pub fn bind_optional_text(
        self,
        key: impl Into<SharedString>,
        get: impl Fn(&T) -> Option<&str> + 'static,
        set: impl Fn(&mut T, Option<String>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        self.bind_optional_text_with(
            key,
            TextFieldOpts::new().cleanable(true),
            get,
            set,
            window,
            cx,
        )
    }

    /// Binds an `Option<String>` field with custom [`TextFieldOpts`].
    #[must_use]
    pub fn bind_optional_text_with(
        mut self,
        key: impl Into<SharedString>,
        opts: TextFieldOpts,
        get: impl Fn(&T) -> Option<&str> + 'static,
        set: impl Fn(&mut T, Option<String>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let key = key.into();
        let initial = get(self.core.draft()).unwrap_or("").to_owned();
        let input = build_input_state(initial, &opts, window, cx);
        let sub_key = key.clone();
        let sub = cx.subscribe_in(
            &input,
            window,
            move |this, st, ev: &InputEvent, _, cx| match ev {
                InputEvent::Change => {
                    if st.read(cx).is_composing() {
                        return;
                    }
                    let raw = st.read(cx).value().to_string();
                    let next = (!raw.trim().is_empty()).then_some(raw);
                    this.handle_widget_edit(&sub_key, |m| set(m, next), cx);
                }
                InputEvent::Blur => this.handle_widget_blur(&sub_key, cx),
                InputEvent::PressEnter { .. } => this.handle_widget_enter(&sub_key, cx),
                InputEvent::Focus => {}
            },
        );
        self.register_binding(
            key,
            FieldBinding::Text {
                state: input,
                format: Box::new(move |m| get(m).unwrap_or("").to_owned()),
                matches_current: None,
                is_password: opts.masked || opts.mask_toggle,
                cleanable: opts.cleanable,
            },
            sub,
        );
        self
    }

    /// Binds a multiline `String` field to an owned [`TextareaState`].
    #[must_use]
    pub fn bind_multiline(
        mut self,
        key: impl Into<SharedString>,
        placeholder: impl Into<SharedString>,
        get: impl Fn(&T) -> &str + 'static,
        set: impl Fn(&mut T, String) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let key = key.into();
        let initial = get(self.core.draft()).to_owned();
        let placeholder = placeholder.into();
        let textarea = cx.new(|cx| {
            let mut ta = TextareaState::new(window, cx).default_value(initial);
            if !placeholder.is_empty() {
                ta = ta.placeholder(placeholder);
            }
            ta
        });
        let sub_key = key.clone();
        let sub = cx.subscribe_in(
            &textarea,
            window,
            move |this, st, ev: &InputEvent, _, cx| match ev {
                InputEvent::Change => {
                    if st.read(cx).is_composing() {
                        return;
                    }
                    let val = st.read(cx).value().to_string();
                    this.handle_widget_edit(&sub_key, |m| set(m, val), cx);
                }
                InputEvent::Blur => this.handle_widget_blur(&sub_key, cx),
                InputEvent::Focus | InputEvent::PressEnter { .. } => {}
            },
        );
        self.register_binding(
            key,
            FieldBinding::Textarea {
                state: textarea,
                format: Box::new(move |m| get(m).to_owned()),
            },
            sub,
        );
        self
    }

    /// Binds a typed numeric field (`i32`, `u32`, `f32`, `f64`, etc.) to a text [`InputState`].
    #[must_use]
    pub fn bind_number<N>(
        self,
        key: impl Into<SharedString>,
        get: impl Fn(&T) -> N + 'static,
        set: impl Fn(&mut T, N) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self
    where
        N: Copy + PartialEq + Display + FromStr + 'static,
    {
        self.bind_number_with(key, NumberFieldOpts::default(), get, set, window, cx)
    }

    /// Binds a typed numeric field with custom [`NumberFieldOpts`], preserving invalid draft text
    /// without clobbering the cursor.
    #[must_use]
    pub fn bind_number_with<N>(
        mut self,
        key: impl Into<SharedString>,
        opts: NumberFieldOpts,
        get: impl Fn(&T) -> N + 'static,
        set: impl Fn(&mut T, N) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self
    where
        N: Copy + PartialEq + Display + FromStr + 'static,
    {
        let key = key.into();
        let initial = get(self.core.draft()).to_string();
        let text_opts = TextFieldOpts {
            placeholder: opts.placeholder,
            cleanable: opts.cleanable,
            masked: false,
            mask_toggle: false,
        };
        let input = build_input_state(initial, &text_opts, window, cx);
        let sub_key = key.clone();
        let invalid_msg = opts.invalid_message;
        let sub = cx.subscribe_in(
            &input,
            window,
            move |this, st, ev: &InputEvent, _, cx| match ev {
                InputEvent::Change => {
                    if st.read(cx).is_composing() {
                        return;
                    }
                    let raw = st.read(cx).value();
                    match raw.trim().parse::<N>() {
                        Ok(parsed) => this.handle_widget_edit(&sub_key, |m| set(m, parsed), cx),
                        Err(_) => {
                            this.handle_widget_parse_error(&sub_key, invalid_msg.to_string(), cx)
                        }
                    }
                }
                InputEvent::Blur => this.handle_widget_blur(&sub_key, cx),
                InputEvent::PressEnter { .. } => this.handle_widget_enter(&sub_key, cx),
                InputEvent::Focus => {}
            },
        );
        let get_rc = Rc::new(get);
        let get_fmt = Rc::clone(&get_rc);
        self.register_binding(
            key,
            FieldBinding::Text {
                state: input,
                format: Box::new(move |m| get_fmt(m).to_string()),
                matches_current: Some(Box::new(move |m, raw| {
                    raw.trim()
                        .parse::<N>()
                        .is_ok_and(|parsed| parsed == get_rc(m))
                })),
                is_password: false,
                cleanable: opts.cleanable,
            },
            sub,
        );
        self
    }

    /// Binds an `Option<N>` numeric field with default [`NumberFieldOpts`].
    #[must_use]
    pub fn bind_optional_number<N>(
        self,
        key: impl Into<SharedString>,
        get: impl Fn(&T) -> Option<N> + 'static,
        set: impl Fn(&mut T, Option<N>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self
    where
        N: Copy + PartialEq + Display + FromStr + 'static,
    {
        self.bind_optional_number_with(key, NumberFieldOpts::default(), get, set, window, cx)
    }

    /// Binds an `Option<N>` numeric field with custom [`NumberFieldOpts`] (empty maps to `None`;
    /// invalid text preserves raw input without clobbering cursor).
    #[must_use]
    pub fn bind_optional_number_with<N>(
        mut self,
        key: impl Into<SharedString>,
        opts: NumberFieldOpts,
        get: impl Fn(&T) -> Option<N> + 'static,
        set: impl Fn(&mut T, Option<N>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self
    where
        N: Copy + PartialEq + Display + FromStr + 'static,
    {
        let key = key.into();
        let initial = get(self.core.draft())
            .map(|v| v.to_string())
            .unwrap_or_default();
        let text_opts = TextFieldOpts {
            placeholder: opts.placeholder,
            cleanable: opts.cleanable,
            masked: false,
            mask_toggle: false,
        };
        let input = build_input_state(initial, &text_opts, window, cx);
        let sub_key = key.clone();
        let invalid_msg = opts.invalid_message;
        let sub = cx.subscribe_in(
            &input,
            window,
            move |this, st, ev: &InputEvent, _, cx| match ev {
                InputEvent::Change => {
                    if st.read(cx).is_composing() {
                        return;
                    }
                    let raw = st.read(cx).value();
                    let trimmed = raw.trim();
                    if trimmed.is_empty() {
                        this.handle_widget_edit(&sub_key, |m| set(m, None), cx);
                    } else if let Ok(parsed) = trimmed.parse::<N>() {
                        this.handle_widget_edit(&sub_key, |m| set(m, Some(parsed)), cx);
                    } else {
                        this.handle_widget_parse_error(&sub_key, invalid_msg.to_string(), cx);
                    }
                }
                InputEvent::Blur => this.handle_widget_blur(&sub_key, cx),
                InputEvent::PressEnter { .. } => this.handle_widget_enter(&sub_key, cx),
                InputEvent::Focus => {}
            },
        );
        let get_rc = Rc::new(get);
        let get_fmt = Rc::clone(&get_rc);
        self.register_binding(
            key,
            FieldBinding::Text {
                state: input,
                format: Box::new(move |m| get_fmt(m).map(|v| v.to_string()).unwrap_or_default()),
                matches_current: Some(Box::new(move |m, raw| {
                    let trimmed = raw.trim();
                    match get_rc(m) {
                        None => trimmed.is_empty(),
                        Some(expected) => {
                            trimmed.parse::<N>().is_ok_and(|parsed| parsed == expected)
                        }
                    }
                })),
                is_password: false,
                cleanable: opts.cleanable,
            },
            sub,
        );
        self
    }
}

fn build_input_state<T: 'static>(
    initial: String,
    opts: &TextFieldOpts,
    window: &mut Window,
    cx: &mut Context<FormState<T>>,
) -> Entity<InputState> {
    let placeholder = opts.placeholder.clone();
    let masked = opts.masked;
    cx.new(|cx| {
        let mut input = InputState::new(window, cx).default_value(initial);
        if let Some(ph) = placeholder {
            input = input.placeholder(ph);
        }
        if masked {
            input = input.masked(true);
        }
        input
    })
}
