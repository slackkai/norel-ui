//! Adaptive multi-line text input frame ([`NorelTextareaFrame`]) and width-stable numeric stepper
//! ([`NorelStepper`]), driven across all six Norel design languages by [`InputStyle`] & [`CardStyle`].

use std::rc::Rc;

use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::{IconName, Sizable, Size};
use gpui_kit::{
    App, ElementId, Entity, Focusable as _, IntoElement, ParentElement as _, Pixels,
    Refineable as _, RenderOnce, SharedString, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::{InputStyle, NorelScope};

use crate::button::{NorelButton, NorelButtonSize};
use crate::form_inputs_style::{TextareaBorder, render_stepper_readout, resolve_textarea_visual};
use crate::theme_bridge::{
    active_backdrop_status, active_design_preset, density_control_size, norel_mono_font,
    rgba_to_hsla,
};

type StepperChangeHandler = Rc<dyn Fn(f64, &mut Window, &mut App) + 'static>;

/// Multi-line adaptive textarea frame wrapping upstream `Textarea::new(&state).appearance(false).bordered(false)`
/// across all six [`InputStyle`] paradigms while preserving full CJK IME, selection, and undo/redo.
#[derive(IntoElement)]
pub struct NorelTextareaFrame {
    state: Entity<TextareaState>,
    size: Option<Size>,
    height: Pixels,
    disabled: bool,
    readonly: bool,
    input_style_override: Option<InputStyle>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelTextareaFrame {
    /// Creates a new adaptive textarea frame bound to `state` (default height `96px`).
    #[must_use]
    pub fn new(state: &Entity<TextareaState>) -> Self {
        Self {
            state: state.clone(),
            size: None,
            height: px(96.0),
            disabled: false,
            readonly: false,
            input_style_override: None,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets an explicit upstream [`Size`] instead of inheriting preset [`norel_design::Density`].
    #[must_use]
    pub fn size(mut self, size: Size) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the textarea viewport height (defaults to `px(96.0)`).
    #[must_use]
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    /// Disables editing and pointer interaction.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the textarea read-only (selectable and copyable, rejects text mutations).
    #[must_use]
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Overrides the active preset's [`InputStyle`].
    #[must_use]
    pub fn input_style(mut self, style: InputStyle) -> Self {
        self.input_style_override = Some(style);
        self
    }

    /// Applies an optional local [`NorelScope`] override.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }
}

impl Sizable for NorelTextareaFrame {
    fn with_size(self, size: impl Into<Size>) -> Self {
        self.size(size.into())
    }
}

impl Styled for NorelTextareaFrame {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelTextareaFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let (backdrop, _) = active_backdrop_status(cx);
        let scope = self.scope.unwrap_or_default();
        let style = &preset.style;

        let density = scope.density.unwrap_or(style.density);
        let size = self.size.unwrap_or_else(|| density_control_size(density));
        let input_style = self.input_style_override.unwrap_or(style.input_style);
        let focused = !self.disabled && self.state.read(cx).focus_handle(cx).is_focused(window);
        let visual = resolve_textarea_visual(style, input_style, focused, scope, backdrop);

        let inner = Textarea::new(&self.state)
            .appearance(false)
            .bordered(false)
            .with_size(size)
            .h(self.height)
            .disabled(self.disabled)
            .readonly(self.readonly);

        let has_overlay = visual.top_overlay.is_some() || visual.bottom_overlay.is_some();
        let inner_r = (visual.radius_px - 1.0).max(0.0);

        let mut frame = div()
            .when(has_overlay, |this| this.relative())
            .w_full()
            .min_w(px(0.0))
            .rounded(px(visual.radius_px))
            .when_some(visual.bg, |this, bg| this.bg(rgba_to_hsla(bg)))
            .when(visual.pad_x_px > 0.0, |this| this.px(px(visual.pad_x_px)))
            .when(!visual.shadows.is_empty(), |this| {
                this.shadow(visual.shadows)
            })
            .when(self.disabled, |this| this.opacity(0.62));

        frame = match visual.border {
            TextareaBorder::All1(color) => frame.border_1().border_color(color),
            TextareaBorder::All2(color) => frame.border_2().border_color(color),
            TextareaBorder::BottomOnly {
                thickness_px,
                pad_bottom_px,
                color,
            } => frame
                .when(thickness_px > 1.5, |this| this.border_b_2())
                .when(thickness_px <= 1.5, |this| this.border_b_1())
                .pb(px(pad_bottom_px))
                .border_color(color),
        };

        frame.style().refine(&self.style);
        frame
            .child(inner)
            .when_some(visual.top_overlay, |this, color| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(inner_r))
                        .border_t_1()
                        .border_color(color),
                )
            })
            .when_some(visual.bottom_overlay, |this, color| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(inner_r))
                        .border_b_1()
                        .border_color(color),
                )
            })
    }
}

/// Steps `current` by `delta`, clamps cleanly to `[min, max]` (normalizing inverted bounds and
/// non-finite values), and rounds to `precision` decimal places to eliminate floating-point drift.
#[must_use]
pub fn clamp_step_value(current: f64, delta: f64, min: f64, max: f64, precision: usize) -> f64 {
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    let base = if current.is_finite() {
        current
    } else if lo.is_finite() {
        lo
    } else {
        0.0
    };
    let step = if delta.is_finite() { delta } else { 0.0 };
    let clamped = (base + step).clamp(lo, hi);
    let factor = 10_f64.powi(precision.min(6) as i32);
    let rounded = ((clamped * factor).round() / factor).clamp(lo, hi);
    if rounded == 0.0 { 0.0 } else { rounded }
}

fn format_stepper_value(value: f64, precision: usize, suffix: Option<&str>) -> SharedString {
    let normalized = if value == 0.0 { 0.0 } else { value };
    let prec = precision.min(6);
    match suffix {
        Some(sfx) if !sfx.is_empty() => SharedString::from(format!("{normalized:.prec$}{sfx}")),
        _ => SharedString::from(format!("{normalized:.prec$}")),
    }
}

/// Numeric stepper (`- / NorelStableSlot / +`) built from [`NorelButton`] and [`NorelStableSlot`]
/// so sibling layout never jitters as digit count or sign changes.
#[derive(IntoElement)]
pub struct NorelStepper {
    id: ElementId,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    precision: usize,
    suffix: Option<SharedString>,
    disabled: bool,
    scope: Option<NorelScope>,
    on_change: Option<StepperChangeHandler>,
    style: StyleRefinement,
}

impl NorelStepper {
    /// Creates a new stepper keyed by `id` displaying `value` (default step `1.0`, precision `0`).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, value: f64) -> Self {
        Self {
            id: id.into(),
            value,
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
            step: 1.0,
            precision: 0,
            suffix: None,
            disabled: false,
            scope: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the inclusive minimum value.
    #[must_use]
    pub fn min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    /// Sets the inclusive maximum value.
    #[must_use]
    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    /// Sets the positive increment/decrement delta per click.
    #[must_use]
    pub fn step(mut self, step: f64) -> Self {
        self.step = step.abs().max(f64::EPSILON);
        self
    }

    /// Sets the number of displayed and rounded decimal places (`0..=6`).
    #[must_use]
    pub fn precision(mut self, precision: usize) -> Self {
        self.precision = precision;
        self
    }

    /// Appends a unit suffix (e.g. `" px"` or `"%"`) to both the displayed readout and slot samples.
    #[must_use]
    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    /// Disables decrement and increment actions.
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

    /// Registers a change callback receiving `(next_value, window, cx)`.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for NorelStepper {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelStepper {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let style = &preset.style;
        let scope = self.scope.unwrap_or_default();
        let card_style = scope.card_style.unwrap_or(style.card_style);
        let (lo, hi) = if self.min <= self.max {
            (self.min, self.max)
        } else {
            (self.max, self.min)
        };
        let current = clamp_step_value(self.value, 0.0, lo, hi, self.precision);
        let dec_val = clamp_step_value(current, -self.step, lo, hi, self.precision);
        let inc_val = clamp_step_value(current, self.step, lo, hi, self.precision);
        let at_min = self.disabled || (current - lo).abs() < 1e-9 || current <= lo;
        let at_max = self.disabled || (hi - current).abs() < 1e-9 || current >= hi;

        let sfx = self.suffix.as_deref();
        let active_text = format_stepper_value(current, self.precision, sfx);
        let mut candidates = vec![active_text.clone()];
        if lo.is_finite() {
            candidates.push(format_stepper_value(lo, self.precision, sfx));
        }
        if hi.is_finite() {
            candidates.push(format_stepper_value(hi, self.precision, sfx));
        }

        let dec_cb = self.on_change.clone();
        let inc_cb = self.on_change;
        let dec_btn = NorelButton::new((self.id.clone(), "dec"))
            .outline()
            .size(NorelButtonSize::Small)
            .icon(IconName::Minus)
            .disabled(at_min)
            .when_some(self.scope, |this, sc| this.scope(sc))
            .when_some(dec_cb, move |this, cb| {
                this.on_click(move |_, win, cx| cb(dec_val, win, cx))
            });
        let inc_btn = NorelButton::new((self.id, "inc"))
            .outline()
            .size(NorelButtonSize::Small)
            .icon(IconName::Plus)
            .disabled(at_max)
            .when_some(self.scope, |this, sc| this.scope(sc))
            .when_some(inc_cb, move |this, cb| {
                this.on_click(move |_, win, cx| cb(inc_val, win, cx))
            });

        let readout = render_stepper_readout(
            active_text,
            candidates,
            card_style,
            style,
            scope,
            norel_mono_font(cx),
            rgba_to_hsla(style.colors.on_surface),
        );

        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .flex_shrink_0()
            .gap(px(6.0))
            .when(self.disabled, |this| this.opacity(0.55));
        row.style().refine(&self.style);
        row.child(dec_btn).child(readout).child(inc_btn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_step_value_handles_bounds_precision_and_edge_cases() {
        assert!((clamp_step_value(16.0, 2.0, 8.0, 32.0, 0) - 18.0).abs() < 1e-9);
        assert!((clamp_step_value(31.0, 4.0, 8.0, 32.0, 0) - 32.0).abs() < 1e-9);
        assert!((clamp_step_value(9.0, -4.0, 8.0, 32.0, 0) - 8.0).abs() < 1e-9);
        assert_eq!(clamp_step_value(0.1, 0.2, 0.0, 1.0, 1), 0.3);
        assert_eq!(clamp_step_value(-0.5, 0.5, 10.0, -10.0, 1), 0.0);
        assert!(!clamp_step_value(-0.5, 0.5, 10.0, -10.0, 1).is_sign_negative());
        assert_eq!(clamp_step_value(f64::NAN, 1.0, 4.0, 12.0, 0), 5.0);
        assert_eq!(clamp_step_value(10.0, f64::INFINITY, 4.0, 12.0, 0), 10.0);

        let formatted = format_stepper_value(16.0, 0, Some(" px"));
        assert_eq!(formatted.as_ref(), "16 px");
    }
}
