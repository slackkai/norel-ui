//! Adaptive multi-line text input frame ([`NorelTextareaFrame`]) and width-stable numeric stepper
//! ([`NorelStepper`]), driven across all six Norel design languages by [`InputStyle`] & [`CardStyle`].

use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::{IconName, Sizable, Size};
use gpui_kit::{
    AccessibleAction, App, ElementId, Entity, Focusable as _, InteractiveElement as _, IntoElement,
    Keystroke, ParentElement as _, Pixels, Refineable as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::{InputStyle, NorelScope};

use crate::a11y_focus::{
    FocusRingExt as _, FocusRingPlacement, SuppressMouseFocusExt as _, element_id_fallback_label,
    focus_ring_box_shadows, use_keyed_focus_handle,
};
use crate::button::{NorelButton, NorelButtonSize};
use crate::form_inputs_style::{TextareaBorder, render_stepper_readout, resolve_textarea_visual};
use crate::scope::resolve_scoped_preset;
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

macro_rules! fi_setters {
    ($($(#[$m:meta])* $f:ident($a:ident: $t:ty) => $field:ident = $val:expr;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(mut self, $a: $t) -> Self { self.$field = $val; self })*
    };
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

    fi_setters! {
        /// Sets an explicit upstream [`Size`] instead of inheriting preset [`norel_design::Density`].
        size(v: Size) => size = Some(v);
        /// Sets the textarea viewport height (defaults to `px(96.0)`).
        height(v: Pixels) => height = v;
        /// Disables editing and pointer interaction.
        disabled(v: bool) => disabled = v;
        /// Marks the textarea read-only (selectable and copyable, rejects text mutations).
        readonly(v: bool) => readonly = v;
        /// Overrides the active preset's [`InputStyle`].
        input_style(v: InputStyle) => input_style_override = Some(v);
        /// Applies an optional local [`NorelScope`] override.
        scope(v: NorelScope) => scope = Some(v);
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
        let (scope, style) = (self.scope.unwrap_or_default(), &preset.style);
        let size = self
            .size
            .unwrap_or_else(|| density_control_size(scope.density.unwrap_or(style.density)));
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
            .when(has_overlay, |t| t.relative())
            .w_full()
            .min_w(px(0.0))
            .rounded(px(visual.radius_px))
            .when_some(visual.bg, |t, bg| t.bg(rgba_to_hsla(bg)))
            .when(visual.pad_x_px > 0.0, |t| t.px(px(visual.pad_x_px)))
            .when(!visual.shadows.is_empty(), |t| t.shadow(visual.shadows))
            .when(self.disabled, |t| t.opacity(0.62));
        frame = match visual.border {
            TextareaBorder::All1(c) => frame.border_1().border_color(c),
            TextareaBorder::All2(c) => frame.border_2().border_color(c),
            TextareaBorder::BottomOnly {
                thickness_px,
                pad_bottom_px,
                color,
            } => frame
                .when(thickness_px > 1.5, |t| t.border_b_2())
                .when(thickness_px <= 1.5, |t| t.border_b_1())
                .pb(px(pad_bottom_px))
                .border_color(color),
        };
        frame.style().refine(&self.style);
        frame
            .child(inner)
            .when_some(visual.top_overlay, |t, c| {
                t.child(ta_rim(inner_r, c, false))
            })
            .when_some(visual.bottom_overlay, |t, c| {
                t.child(ta_rim(inner_r, c, true))
            })
    }
}

fn ta_rim(r: f32, color: gpui_kit::Hsla, bottom: bool) -> gpui_kit::Div {
    let el = div()
        .absolute()
        .inset_0()
        .rounded(px(r))
        .border_color(color);
    if bottom {
        el.border_b_1()
    } else {
        el.border_t_1()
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

/// Resolves the target value for a [`NorelStepper`] keyboard event (`None` if unhandled).
#[must_use]
fn stepper_key_target(
    keystroke: &Keystroke,
    current: f64,
    step: f64,
    lo: f64,
    hi: f64,
    precision: usize,
) -> Option<f64> {
    if keystroke.modifiers.modified() {
        return None;
    }
    match keystroke.key.as_str() {
        "up" | "right" => Some(clamp_step_value(current, step, lo, hi, precision)),
        "down" | "left" => Some(clamp_step_value(current, -step, lo, hi, precision)),
        "pageup" => Some(clamp_step_value(current, step * 10.0, lo, hi, precision)),
        "pagedown" => Some(clamp_step_value(current, -step * 10.0, lo, hi, precision)),
        "home" if lo.is_finite() => Some(clamp_step_value(lo, 0.0, lo, hi, precision)),
        "end" if hi.is_finite() => Some(clamp_step_value(hi, 0.0, lo, hi, precision)),
        _ => None,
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
    aria_label: Option<SharedString>,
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
            aria_label: None,
            disabled: false,
            scope: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    fi_setters! {
        /// Sets the inclusive minimum value.
        min(v: f64) => min = v;
        /// Sets the inclusive maximum value.
        max(v: f64) => max = v;
        /// Sets the positive increment/decrement delta per click.
        step(v: f64) => step = v.abs().max(f64::EPSILON);
        /// Sets the number of displayed and rounded decimal places (`0..=6`).
        precision(v: usize) => precision = v;
        /// Appends a unit suffix (e.g. `" px"` or `"%"`) to both the displayed readout and slot samples.
        suffix(v: impl Into<SharedString>) => suffix = Some(v.into());
        /// Sets an explicit accessible name (`aria-label`) on the `SpinButton` container.
        aria_label(v: impl Into<SharedString>) => aria_label = Some(v.into());
        /// Disables decrement and increment actions.
        disabled(v: bool) => disabled = v;
        /// Applies an optional local [`NorelScope`] override.
        scope(v: NorelScope) => scope = Some(v);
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

fn stepper_btn(
    id: ElementId,
    (icon, label, disabled, target): (IconName, &'static str, bool, f64),
    scope: Option<NorelScope>,
    cb: Option<StepperChangeHandler>,
) -> NorelButton {
    NorelButton::new(id)
        .outline()
        .size(NorelButtonSize::Small)
        .icon(icon)
        .tab_stop(false)
        .aria_label(label)
        .disabled(disabled)
        .when_some(scope, |t, sc| t.scope(sc))
        .when_some(cb, move |t, f| t.on_click(move |_, w, cx| f(target, w, cx)))
}

fn attach_stepper_controls(
    row: gpui_kit::Stateful<gpui_kit::Div>,
    (current, step, lo, hi, precision): (f64, f64, f64, f64, usize),
    (dec_val, inc_val, disabled, at_min, at_max): (f64, f64, bool, bool, bool),
    on_change: Option<StepperChangeHandler>,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let (key_cb, inc_cb, dec_cb) = (on_change.clone(), on_change.clone(), on_change);
    row.when_some((!disabled).then_some(key_cb).flatten(), move |t, cb| {
        t.on_key_down(move |ev, win, cx| {
            if let Some(next) = stepper_key_target(&ev.keystroke, current, step, lo, hi, precision)
            {
                if (next - current).abs() > 1e-12 {
                    cb(next, win, cx);
                }
                cx.stop_propagation();
            }
        })
    })
    .when_some((!at_max).then_some(inc_cb).flatten(), move |t, cb| {
        t.on_a11y_action(AccessibleAction::Increment, move |_, w, cx| {
            cb(inc_val, w, cx)
        })
    })
    .when_some((!at_min).then_some(dec_cb).flatten(), move |t, cb| {
        t.on_a11y_action(AccessibleAction::Decrement, move |_, w, cx| {
            cb(dec_val, w, cx)
        })
    })
}

impl RenderOnce for NorelStepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let (style, scope) = (&preset.style, self.scope.unwrap_or_default());
        let (lo, hi) = (self.min.min(self.max), self.min.max(self.max));
        let current = clamp_step_value(self.value, 0.0, lo, hi, self.precision);
        let dec_val = clamp_step_value(current, -self.step, lo, hi, self.precision);
        let inc_val = clamp_step_value(current, self.step, lo, hi, self.precision);
        let at_min = self.disabled || (current - lo).abs() < 1e-9 || current <= lo;
        let at_max = self.disabled || (hi - current).abs() < 1e-9 || current >= hi;
        let fh = use_keyed_focus_handle((self.id.clone(), "stepper"), !self.disabled, window, cx);
        let is_focused = fh.is_focused(window);
        let ring = if !self.disabled {
            focus_ring_box_shadows(style, &preset.feedback, FocusRingPlacement::Outset)
        } else {
            Vec::new()
        };
        let sfx = self.suffix.as_deref();
        let active_text = format_stepper_value(current, self.precision, sfx);
        let mut candidates = vec![active_text.clone()];
        candidates.extend(
            [lo, hi]
                .into_iter()
                .filter(|v| v.is_finite())
                .map(|v| format_stepper_value(v, self.precision, sfx)),
        );
        let mk_btn = |tag, spec| {
            stepper_btn(
                (self.id.clone(), tag).into(),
                spec,
                self.scope,
                self.on_change.clone(),
            )
        };
        let dec_btn = mk_btn("dec", (IconName::Minus, "Decrement", at_min, dec_val));
        let inc_btn = mk_btn("inc", (IconName::Plus, "Increment", at_max, inc_val));
        let readout = render_stepper_readout(
            active_text.clone(),
            candidates,
            scope.card_style.unwrap_or(style.card_style),
            style,
            scope,
            norel_mono_font(cx),
            rgba_to_hsla(style.colors.on_surface),
        );
        let a11y_label = self
            .aria_label
            .unwrap_or_else(|| element_id_fallback_label(&self.id));
        let mut row = attach_stepper_controls(
            div()
                .id(self.id)
                .flex()
                .flex_row()
                .items_center()
                .flex_shrink_0()
                .gap(px(6.0))
                .rounded(px(style.radius.sm))
                .role(Role::SpinButton)
                .aria_label(a11y_label)
                .aria_numeric_value(current)
                .aria_numeric_value_step(self.step)
                .aria_value(active_text)
                .when(lo.is_finite(), |t| t.aria_min_numeric_value(lo))
                .when(hi.is_finite(), |t| t.aria_max_numeric_value(hi))
                .suppress_mouse_focus()
                .when(!self.disabled || is_focused, |t| t.track_focus(&fh))
                .norel_focus_ring(Vec::new(), ring)
                .when(self.disabled, |t| t.opacity(0.55)),
            (current, self.step, lo, hi, self.precision),
            (dec_val, inc_val, self.disabled, at_min, at_max),
            self.on_change,
        );
        row.style().refine(&self.style);
        row.child(dec_btn)
            .child(readout)
            .child(inc_btn)
            .a11y_disabled(self.disabled)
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
        assert_eq!(format_stepper_value(16.0, 0, Some(" px")).as_ref(), "16 px");

        let none = gpui_kit::Modifiers::none();
        for (k, mods, cur, want) in [
            ("up", none, 10.0, Some(12.0)),
            ("down", none, 10.0, Some(8.0)),
            ("pageup", none, 10.0, Some(30.0)),
            ("pagedown", none, 10.0, Some(4.0)),
            ("home", none, 50.0, Some(4.0)),
            ("end", none, 50.0, Some(100.0)),
            ("up", gpui_kit::Modifiers::command(), 10.0, None),
        ] {
            let ks = Keystroke {
                modifiers: mods,
                key: k.to_string(),
                key_char: None,
            };
            assert_eq!(stepper_key_target(&ks, cur, 2.0, 4.0, 100.0, 0), want);
        }
    }
}
