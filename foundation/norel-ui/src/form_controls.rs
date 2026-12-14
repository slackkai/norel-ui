//! Adaptive form control primitives: [`NorelField`], [`NorelCheckbox`], and [`NorelRadioGroup`]
//! with [`NorelRadioOption`] & [`RadioLayout`], morphing across all six Norel design languages
//! purely through [`norel_design::spec::StyleSpec`] tokens.

use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::component::IconName;
use gpui_kit::{
    AnyElement, App, BoxShadow, ClickEvent, ElementId, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, Refineable as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Toggled, Window, div,
    prelude::FluentBuilder as _, px, relative,
};
use norel_design::spec::{CardStyle, NorelScope, SpringSpec};

use crate::a11y_focus::{
    A11yProps, FocusRingPlacement, SuppressMouseFocusExt as _, element_id_fallback_label,
    focus_ring_box_shadows, is_keyboard_focused, use_keyed_focus_handle,
};
use crate::form_controls_radio::sample_control_spring;
pub use crate::form_controls_radio::{NorelRadioGroup, NorelRadioOption, RadioLayout};
use crate::form_controls_style::{
    CheckboxVisual, render_checkbox_box, render_option_copy, resolve_checkbox_visual,
};
#[cfg(test)]
use crate::form_controls_style::{lerp_hsla, lerp_opt_hsla};
use crate::scope::with_scoped_preset;
use crate::theme_bridge::rgba_to_hsla;

type CheckboxChangeHandler = Rc<dyn Fn(bool, &ClickEvent, &mut Window, &mut App) + 'static>;

/// Structured form field wrapper providing label, optional required indicator, control slot,
/// and helper/error feedback (error text takes precedence over helper text).
#[derive(IntoElement)]
pub struct NorelField {
    label: SharedString,
    control: AnyElement,
    required: bool,
    helper: Option<SharedString>,
    error: Option<SharedString>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelField {
    /// Creates a new field pairing `label` with `control`.
    #[must_use]
    pub fn new(label: impl Into<SharedString>, control: impl IntoElement) -> Self {
        Self {
            label: label.into(),
            control: control.into_any_element(),
            required: false,
            helper: None,
            error: None,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Displays a semantic danger required marker (`*`) beside the field label.
    #[must_use]
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Sets muted helper copy displayed below the control when no error is active.
    #[must_use]
    pub fn helper(mut self, text: impl Into<SharedString>) -> Self {
        self.helper = Some(text.into());
        self
    }

    /// Sets an active validation error message (overrides [`Self::helper`] and renders in danger color).
    #[must_use]
    pub fn error(mut self, text: impl Into<SharedString>) -> Self {
        self.error = Some(text.into());
        self
    }

    /// Sets or clears the validation error message from an `Option<SharedString>`.
    #[must_use]
    pub fn optional_error(mut self, error: Option<SharedString>) -> Self {
        self.error = error;
        self
    }

    /// Ergonomic variant of [`Self::optional_error`] accepting `Option<&str>`, `Option<String>`, or `Option<SharedString>`.
    #[must_use]
    pub fn error_opt(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// Applies an optional local [`NorelScope`] override.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }
}

impl Styled for NorelField {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelField {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = self.scope.unwrap_or_default();
        let (label_weight, label_px, caption_px, on_surface, danger, on_surface_muted) =
            with_scoped_preset(self.scope.as_ref(), cx, |resolved| {
                let style = &resolved.preset().style;
                let colors = &style.colors;
                let card_style = scope.card_style.unwrap_or(style.card_style);
                let label_weight = match card_style {
                    CardStyle::HardOffsetCard | CardStyle::BeveledChassis => FontWeight::SEMIBOLD,
                    _ => FontWeight::MEDIUM,
                };
                (
                    label_weight,
                    style.typography.caption_px.max(12.0),
                    style.typography.caption_px,
                    rgba_to_hsla(colors.on_surface),
                    rgba_to_hsla(colors.danger),
                    rgba_to_hsla(colors.on_surface_muted),
                )
            });

        let message = self
            .error
            .map(|text| (text, danger))
            .or_else(|| self.helper.map(|text| (text, on_surface_muted)));

        let mut root = div().flex().flex_col().w_full().min_w(px(0.0)).gap(px(5.0));
        root.style().refine(&self.style);

        root.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .min_w(px(0.0))
                .child(
                    div()
                        .text_size(px(label_px))
                        .font_weight(label_weight)
                        .text_color(on_surface)
                        .child(self.label),
                )
                .when(self.required, |this| {
                    this.child(
                        div()
                            .text_size(px(label_px))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(danger)
                            .child("*"),
                    )
                }),
        )
        .child(div().w_full().min_w(px(0.0)).child(self.control))
        .when_some(message, |this, (text, color)| {
            this.child(
                div()
                    .w_full()
                    .min_w(px(0.0))
                    .text_size(px(caption_px))
                    .line_height(relative(1.35))
                    .text_color(color)
                    .child(text),
            )
        })
    }
}

/// Six-language adaptive checkbox supporting unchecked, checked, and indeterminate states
/// plus optional label and muted description.
#[derive(IntoElement)]
pub struct NorelCheckbox {
    id: ElementId,
    checked: bool,
    indeterminate: bool,
    label: Option<SharedString>,
    aria_label: Option<SharedString>,
    description: Option<SharedString>,
    disabled: bool,
    scope: Option<NorelScope>,
    on_change: Option<CheckboxChangeHandler>,
    style: StyleRefinement,
}

impl NorelCheckbox {
    /// Creates a new unchecked checkbox keyed by `id`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            indeterminate: false,
            label: None,
            aria_label: None,
            description: None,
            disabled: false,
            scope: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the checked state.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Sets the mixed/indeterminate visual state (renders a minus glyph and toggles to `true` on click).
    #[must_use]
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Sets the primary label rendered beside the checkbox.
    #[must_use]
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.label = Some(text.into());
        self
    }

    /// Sets an explicit accessible name (`aria-label`), overriding the label / id fallback.
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Sets secondary muted explanatory text rendered beneath the label.
    #[must_use]
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Disables pointer interaction and dims the control.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Applies an optional local [`NorelScope`] override.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }

    /// Registers a toggle callback receiving `(next_checked, click_event, window, cx)`.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(bool, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for NorelCheckbox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct CheckboxResolved {
    spring_control: SpringSpec,
    focus_ring: Vec<BoxShadow>,
    off: CheckboxVisual,
    on: CheckboxVisual,
    body_px: f32,
    caption_px: f32,
    on_surface: Hsla,
    on_surface_muted: Hsla,
}

fn resolve_checkbox_tokens(
    scope_opt: Option<&NorelScope>,
    kb_focused: bool,
    cx: &App,
) -> CheckboxResolved {
    let scope = scope_opt.copied().unwrap_or_default();
    with_scoped_preset(scope_opt, cx, |resolved| {
        let preset = resolved.preset();
        let style = &preset.style;
        let backdrop = resolved.backdrop();
        let focus_ring = if kb_focused {
            focus_ring_box_shadows(style, &preset.feedback, FocusRingPlacement::Outset)
        } else {
            Vec::new()
        };
        CheckboxResolved {
            spring_control: preset.motion.spring_control,
            focus_ring,
            off: resolve_checkbox_visual(style, false, scope, backdrop),
            on: resolve_checkbox_visual(style, true, scope, backdrop),
            body_px: style.typography.body_px,
            caption_px: style.typography.caption_px,
            on_surface: rgba_to_hsla(style.colors.on_surface),
            on_surface_muted: rgba_to_hsla(style.colors.on_surface_muted),
        }
    })
}

impl RenderOnce for NorelCheckbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = self.checked || self.indeterminate;
        let focus_handle =
            use_keyed_focus_handle((self.id.clone(), "cb-focus"), !self.disabled, window, cx);
        let is_focused = focus_handle.is_focused(window);
        let kb_focused = !self.disabled && is_keyboard_focused(&focus_handle, window);
        let CheckboxResolved {
            spring_control,
            focus_ring,
            off,
            on,
            body_px,
            caption_px,
            on_surface,
            on_surface_muted,
        } = resolve_checkbox_tokens(self.scope.as_ref(), kb_focused, cx);
        let progress = sample_control_spring(
            ElementId::from((self.id.clone(), "cb-spring")),
            if active { 1.0 } else { 0.0 },
            spring_control,
            window,
            cx,
        );
        let next_checked = self.indeterminate || !self.checked;
        let group_name = SharedString::from(format!("norel-cb-{:?}", self.id));
        let glyph = self
            .indeterminate
            .then_some(IconName::Minus)
            .or_else(|| (progress > 0.02).then_some(IconName::Check));
        let toggled = match (self.indeterminate, self.checked) {
            (true, _) => Toggled::Mixed,
            (false, true) => Toggled::True,
            (false, false) => Toggled::False,
        };
        let a11y_label = self
            .aria_label
            .or_else(|| self.label.clone())
            .unwrap_or_else(|| element_id_fallback_label(&self.id));

        let mut row = A11yProps {
            role: Some(Role::CheckBox),
            label: Some(a11y_label),
            toggled: Some(toggled),
            ..A11yProps::default()
        }
        .apply(
            div()
                .id(self.id)
                .flex()
                .flex_row()
                .items_start()
                .gap(px(9.0))
                .min_w(px(0.0))
                .suppress_mouse_focus()
                .when(!self.disabled || is_focused, |t| {
                    t.track_focus(&focus_handle)
                })
                .when(!self.disabled, |t| {
                    t.group(group_name.clone()).cursor_pointer()
                })
                .when(self.disabled, |t| t.cursor_not_allowed().opacity(0.48))
                .when_some(
                    (!self.disabled).then_some(self.on_change).flatten(),
                    move |t, cb| t.on_click(move |ev, win, cx| cb(next_checked, ev, win, cx)),
                ),
        );
        row.style().refine(&self.style);

        let indicator = render_checkbox_box(
            &off,
            &on,
            progress,
            glyph,
            !self.disabled,
            group_name,
            focus_ring,
        );
        let text_col = render_option_copy(
            self.label,
            self.description,
            body_px,
            caption_px,
            on_surface,
            on_surface_muted,
        );

        row.child(indicator)
            .when_some(text_col, |t, col| t.child(col))
            .a11y_disabled(self.disabled)
    }
}

#[cfg(test)]
#[path = "form_controls_tests.rs"]
mod tests;
