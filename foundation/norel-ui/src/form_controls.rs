//! Adaptive form control primitives: [`NorelField`], [`NorelCheckbox`], and [`NorelRadioGroup`]
//! with [`NorelRadioOption`] & [`RadioLayout`], morphing across all six Norel design languages
//! purely through [`norel_design::spec::StyleSpec`] tokens.

use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    AnyElement, App, BoxShadow, ClickEvent, ElementId, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, Refineable as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Toggled, Window, div,
    prelude::FluentBuilder as _, px, relative,
};
use norel_design::spec::{CardStyle, NorelScope};

use crate::a11y_focus::{
    A11yProps, FocusRingPlacement, SuppressMouseFocusExt as _, element_id_fallback_label,
    focus_ring_box_shadows, is_keyboard_focused, use_keyed_focus_handle,
};
pub use crate::form_controls_radio::{NorelRadioGroup, NorelRadioOption, RadioLayout};
use crate::form_controls_radio::{lerp_hsla, lerp_opt_hsla, sample_control_spring};
use crate::form_controls_style::{CheckboxVisual, render_option_copy, resolve_checkbox_visual};
use crate::scope::resolve_scoped_preset;
use crate::theme_bridge::{active_backdrop_status, active_design_preset, rgba_to_hsla};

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
        let preset = active_design_preset(cx);
        let style = &preset.style;
        let colors = &style.colors;
        let scope = self.scope.unwrap_or_default();
        let card_style = scope.card_style.unwrap_or(style.card_style);
        let label_weight = match card_style {
            CardStyle::HardOffsetCard | CardStyle::BeveledChassis => FontWeight::SEMIBOLD,
            _ => FontWeight::MEDIUM,
        };
        let label_px = style.typography.caption_px.max(12.0);
        let caption_px = style.typography.caption_px;

        let message = self
            .error
            .map(|text| (text, rgba_to_hsla(colors.danger)))
            .or_else(|| {
                self.helper
                    .map(|text| (text, rgba_to_hsla(colors.on_surface_muted)))
            });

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
                        .text_color(rgba_to_hsla(colors.on_surface))
                        .child(self.label),
                )
                .when(self.required, |this| {
                    this.child(
                        div()
                            .text_size(px(label_px))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba_to_hsla(colors.danger))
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

impl RenderOnce for NorelCheckbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let (backdrop, _) = active_backdrop_status(cx);
        let style = &preset.style;
        let scope = self.scope.unwrap_or_default();
        let active = self.checked || self.indeterminate;
        let progress = sample_control_spring(
            ElementId::from((self.id.clone(), "cb-spring")),
            if active { 1.0 } else { 0.0 },
            preset.motion.spring_control,
            window,
            cx,
        );
        let focus_handle =
            use_keyed_focus_handle((self.id.clone(), "cb-focus"), !self.disabled, window, cx);
        let is_focused = focus_handle.is_focused(window);
        let kb_focused = !self.disabled && is_keyboard_focused(&focus_handle, window);
        let focus_ring = if kb_focused {
            focus_ring_box_shadows(style, &preset.feedback, FocusRingPlacement::Outset)
        } else {
            Vec::new()
        };
        let off = resolve_checkbox_visual(style, false, scope, backdrop);
        let on = resolve_checkbox_visual(style, true, scope, backdrop);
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
            style.typography.body_px,
            style.typography.caption_px,
            rgba_to_hsla(style.colors.on_surface),
            rgba_to_hsla(style.colors.on_surface_muted),
        );

        row.child(indicator)
            .when_some(text_col, |t, col| t.child(col))
            .a11y_disabled(self.disabled)
    }
}

fn render_checkbox_box(
    off: &CheckboxVisual,
    on: &CheckboxVisual,
    progress: f32,
    glyph: Option<IconName>,
    interactive: bool,
    group_name: SharedString,
    focus_ring: Vec<BoxShadow>,
) -> impl IntoElement {
    let t = progress.clamp(0.0, 1.0);
    let bg = lerp_hsla(off.bg, on.bg, t);
    let hover_bg = lerp_hsla(off.hover_bg, on.hover_bg, t);
    let border_color = lerp_hsla(off.border_color, on.border_color, t);
    let hover_border = lerp_hsla(off.hover_border_color, on.hover_border_color, t);
    let border_px = if t >= 0.999 {
        on.border_px
    } else {
        off.border_px
    };
    let inner_r = (on.radius_px - border_px).max(0.0);
    let top_overlay = lerp_opt_hsla(off.top_overlay, on.top_overlay, t);
    let bottom_lip = lerp_opt_hsla(off.bottom_lip, on.bottom_lip, t);
    let glyph_scale = (0.55 + 0.45 * progress).clamp(0.4, 1.12);
    let glyph_size = (on.glyph_px * glyph_scale)
        .min((on.box_px - border_px * 2.0 - 1.0).max(4.0))
        .max(4.0);
    let mut shadows = on.shadows.clone();
    shadows.extend(focus_ring);

    div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .mt(px(1.0))
        .w(px(on.box_px))
        .h(px(on.box_px))
        .rounded(px(on.radius_px))
        .bg(bg)
        .when(border_px > 0.0, |this| {
            this.border(px(border_px)).border_color(border_color)
        })
        .when(!shadows.is_empty(), |this| this.shadow(shadows))
        .when(interactive, move |this| {
            this.group_hover(group_name, move |s| {
                s.bg(hover_bg).border_color(hover_border)
            })
        })
        .when_some(glyph, |this, icon| {
            this.child(
                Icon::new(icon)
                    .size(px(glyph_size))
                    .text_color(on.glyph_color.opacity(t)),
            )
        })
        .when_some(top_overlay, |this, color| {
            this.child(cb_edge_overlay(inner_r, color, false))
        })
        .when_some(bottom_lip, |this, color| {
            this.child(cb_edge_overlay(inner_r, color, true))
        })
}

fn cb_edge_overlay(inner_r: f32, color: gpui_kit::Hsla, bottom: bool) -> gpui_kit::Div {
    let el = div()
        .absolute()
        .inset_0()
        .rounded(px(inner_r))
        .border_color(color);
    if bottom {
        el.border_b_2()
    } else {
        el.border_t_1()
    }
}

#[cfg(test)]
#[path = "form_controls_tests.rs"]
mod tests;
