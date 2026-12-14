//! Linear and circular progress indicators ([`NorelProgress`]) with razor-sharp analytical
//! anti-aliasing and strict `0.00%` idle CPU at rest.
//!
//! - Full-circle track and `100%` ring: one analytical GPU SDF ring quad each (zero paths).
//! - Partial arcs and indeterminate sweeps: one quantized Slug GPU Bézier stroke
//!   (`<= 200` sweep buckets + `72` indeterminate phases, bounded path-cache footprint;
//!   see `docs/BACKEND_QUIRKS.md §2`).
//! - Determinate `value` changes glide via a critically-damped `spring_control` spring that
//!   snaps on first frame, under `cx.reduce_motion()`, and whenever the window is inactive.
//! - Opt-in `indeterminate(true)` is strictly gated on
//!   `window.is_window_active() && !cx.reduce_motion()`.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use gpui_kit::{
    App, ElementId, IntoElement, RenderOnce, SharedString, SpringState, StyleRefinement, Styled,
    Window,
};
use norel_design::spec::{NorelScope, SpringSpec};

use crate::expand::step_expand_spring;
use crate::progress_render::{
    ProgressRenderArgs, ProgressValueReadout, render_circular_progress, render_linear_progress,
    resolve_progress_theme,
};
use crate::scope::with_scoped_preset;
use crate::theme_bridge::norel_mono_font;

const LINEAR_INDETERMINATE_PERIOD_SECS: f32 = 1.4;
/// Discrete partial-sweep buckets (`0.5%` steps) bounding the circular path cache.
pub(crate) const SWEEP_BUCKETS: f32 = 200.0;
/// Discrete indeterminate rotation phases (`5°` each, one phase per 60 Hz frame).
pub(crate) const INDETERMINATE_PHASES: u32 = 72;
const CIRCULAR_INDETERMINATE_PERIOD_SECS: f32 = INDETERMINATE_PHASES as f32 / 60.0;
/// Displayed value is sprung in permille so the `0.5` settle epsilon equals `0.05%`.
const VALUE_SPRING_SCALE: f32 = 1000.0;
const VALUE_SPRING_EPSILON: f32 = 0.5;

static PROGRESS_EPOCH: OnceLock<Instant> = OnceLock::new();

/// Semantic accent tone for [`NorelProgress`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelProgressTone {
    /// Primary design-system accent.
    #[default]
    Primary,
    /// Positive / healthy completion tone.
    Success,
    /// Cautionary progress tone.
    Warning,
    /// Error / critical threshold tone.
    Danger,
    /// Neutral muted ink tone.
    Neutral,
}

/// Visual geometry for [`NorelProgress`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelProgressKind {
    /// Horizontal bar indicator.
    #[default]
    Linear,
    /// Circular ring indicator (SDF track + quantized analytical Bézier arc).
    Circular,
}

/// Resolved active-arc plan for a circular ring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RingArc {
    /// Track only (`value < 0.1%`).
    Empty,
    /// Closed ring (`value >= 99.9%`): one SDF ring quad, zero paths.
    Full,
    /// Quantized partial arc stroked clockwise from `start_rad` by `sweep_rad`.
    Partial { start_rad: f32, sweep_rad: f32 },
}

#[derive(Clone, Copy, Debug)]
struct ProgressSpringState {
    spring: SpringState,
    target: f32,
    updated_at: Instant,
}

/// Determinate or opt-in indeterminate progress indicator supporting both linear bars and
/// circular rings across all six `CardStyle` paradigms.
///
/// Value transitions are keyed by call-site location by default; give loop-rendered
/// indicators a distinct [`NorelProgress::id`] (or label) so each keeps its own spring.
#[derive(IntoElement)]
pub struct NorelProgress {
    id: ElementId,
    kind: NorelProgressKind,
    value: f32,
    indeterminate: bool,
    tone: NorelProgressTone,
    label: Option<SharedString>,
    show_value: bool,
    thickness_px: Option<f32>,
    diameter_px: f32,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelProgress {
    /// Determinate linear progress bar (`value` clamped to `0.0..=1.0`).
    #[must_use]
    #[track_caller]
    pub fn linear(value: f32) -> Self {
        Self {
            id: ElementId::CodeLocation(*std::panic::Location::caller()),
            kind: NorelProgressKind::Linear,
            value: sanitize_progress(value),
            indeterminate: false,
            tone: NorelProgressTone::default(),
            label: None,
            show_value: false,
            thickness_px: None,
            diameter_px: 36.0,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Determinate circular ring indicator (`value` clamped to `0.0..=1.0`).
    #[must_use]
    #[track_caller]
    pub fn circular(value: f32) -> Self {
        Self {
            kind: NorelProgressKind::Circular,
            ..Self::linear(value)
        }
    }

    /// Overrides the call-site-derived identity keying the value-transition spring.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Opt-in indeterminate animation (default `false`; strictly gated by
    /// `window.is_window_active() && !cx.reduce_motion()`).
    #[must_use]
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Sets the semantic [`NorelProgressTone`].
    #[must_use]
    pub fn tone(mut self, tone: NorelProgressTone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets an optional descriptive label rendered above a linear bar or beside a circular ring.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Displays the formatted percentage readout (stabilized via `NorelStableSlot`).
    #[must_use]
    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    /// Overrides the bar height (linear) or stroke width (circular) in logical pixels.
    #[must_use]
    pub fn thickness(mut self, px_val: f32) -> Self {
        self.thickness_px = Some(px_val.max(2.0));
        self
    }

    /// Sets the outer ring diameter in logical pixels for circular progress (default `36.0`).
    #[must_use]
    pub fn diameter(mut self, px_val: f32) -> Self {
        self.diameter_px = px_val.max(16.0);
        self
    }

    /// Applies an explicit local [`NorelScope`] override.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }

    /// Steps the keyed displayed-value spring, requesting frames only while unsettled.
    fn spring_display_value(&self, spec: SpringSpec, window: &mut Window, cx: &mut App) -> f32 {
        let tag = self
            .label
            .clone()
            .unwrap_or_else(|| SharedString::from("norel-progress"));
        let key = ElementId::NamedChild(Arc::new(self.id.clone()), tag);
        let now = cx.background_executor().now();
        let value = self.value;
        let entity = window.use_keyed_state((key, "progress-value-spring"), cx, |_, _| {
            ProgressSpringState {
                spring: SpringState {
                    position: value * VALUE_SPRING_SCALE,
                    velocity: 0.0,
                },
                target: value,
                updated_at: now,
            }
        });
        let snap = *entity.read(cx);
        let instant = cx.reduce_motion() || !window.is_window_active();
        let elapsed = now.saturating_duration_since(snap.updated_at).as_secs_f32();
        let (next, settled) =
            advance_progress_spring(spec, snap.spring, snap.target, value, elapsed, instant);
        let changed = next.position != snap.spring.position
            || next.velocity != snap.spring.velocity
            || snap.target != value;
        if changed {
            entity.update(cx, |s, _| {
                s.spring = next;
                s.target = value;
                s.updated_at = now;
            });
        }
        if !settled {
            window.request_animation_frame();
        }
        sanitize_progress(next.position / VALUE_SPRING_SCALE)
    }
}

impl Styled for NorelProgress {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn sanitize_progress(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Pure gating rule determining whether [`NorelProgress`] may request indeterminate frames.
#[must_use]
pub(crate) const fn should_animate_progress(
    indeterminate: bool,
    window_active: bool,
    reduce_motion: bool,
) -> bool {
    indeterminate && window_active && !reduce_motion
}

/// Pure critically-damped displayed-value step in permille units. Snaps when `instant`;
/// restarts with `dt = 0` when a settled spring receives a new target (no stale-gap jump).
#[must_use]
pub(crate) fn advance_progress_spring(
    spec: SpringSpec,
    spring: SpringState,
    prev_target: f32,
    target: f32,
    elapsed_secs: f32,
    instant: bool,
) -> (SpringState, bool) {
    let target_pm = sanitize_progress(target) * VALUE_SPRING_SCALE;
    let at_rest = spring.position == target_pm && spring.velocity == 0.0;
    if instant || at_rest || !spring.position.is_finite() {
        let rest = SpringState {
            position: target_pm,
            velocity: 0.0,
        };
        return (rest, true);
    }
    let restarting = prev_target != target && spring.velocity == 0.0;
    let dt = if restarting { 0.0 } else { elapsed_secs };
    step_expand_spring(spec, spring, target_pm, dt, VALUE_SPRING_EPSILON)
}

/// Pure periodic `(start_fraction, width_fraction)` generator strictly bounded inside `[0.0, 1.0]`
/// with `start + width <= 1.0` so linear indeterminate bars require zero rounded overflow clipping.
#[must_use]
pub(crate) fn compute_indeterminate_linear_span(elapsed_secs: f32) -> (f32, f32) {
    if !elapsed_secs.is_finite() {
        return (0.25, 0.35);
    }
    let t = elapsed_secs.rem_euclid(LINEAR_INDETERMINATE_PERIOD_SECS)
        / LINEAR_INDETERMINATE_PERIOD_SECS;
    let width = 0.24 + 0.16 * (t * PI).sin();
    let eased = 0.5 - 0.5 * (t * TAU).cos();
    let max_start = (1.0 - width).max(0.0);
    let start = (eased * max_start).clamp(0.0, max_start);
    (start, width.clamp(0.05, 1.0 - start))
}

/// Quantizes a `0.0..=1.0` sweep fraction to `0.5%` buckets (`<= 200` distinct arc shapes).
#[must_use]
pub(crate) fn quantize_sweep_fraction(fraction: f32) -> f32 {
    (sanitize_progress(fraction) * SWEEP_BUCKETS).round() / SWEEP_BUCKETS
}

/// Plans the circular active arc: SDF-only for empty/full, quantized Bézier stroke otherwise.
/// Indeterminate sweeps rotate through exactly [`INDETERMINATE_PHASES`] discrete shapes.
#[must_use]
pub(crate) fn plan_ring_arc(value: f32, indeterminate: bool, elapsed_secs: Option<f32>) -> RingArc {
    if indeterminate {
        let phase = elapsed_secs.filter(|s| s.is_finite()).map_or(0, |secs| {
            let t = secs.rem_euclid(CIRCULAR_INDETERMINATE_PERIOD_SECS)
                / CIRCULAR_INDETERMINATE_PERIOD_SECS;
            ((t * INDETERMINATE_PHASES as f32) as u32) % INDETERMINATE_PHASES
        });
        let turn = phase as f32 / INDETERMINATE_PHASES as f32;
        let sweep_fraction = 0.22 + 0.10 * (turn * TAU).sin();
        return RingArc::Partial {
            start_rad: -FRAC_PI_2 + turn * TAU,
            sweep_rad: sweep_fraction * TAU,
        };
    }
    let v = sanitize_progress(value);
    if v >= 0.999 {
        return RingArc::Full;
    }
    let q = quantize_sweep_fraction(v);
    if v < 0.001 || q <= 0.0 {
        return RingArc::Empty;
    }
    RingArc::Partial {
        start_rad: -FRAC_PI_2,
        sweep_rad: q.min(0.995) * TAU,
    }
}

/// Formats a progress percentage readout (`"..."` when indeterminate).
#[must_use]
pub(crate) fn format_progress_value(value: f32, indeterminate: bool) -> SharedString {
    if indeterminate {
        SharedString::from("...")
    } else {
        SharedString::from(format!(
            "{}%",
            (sanitize_progress(value) * 100.0).round() as u32
        ))
    }
}

/// Lazily formats the percentage readout and loads the monospace font only when `show_value` is set.
#[must_use]
pub(crate) fn resolve_progress_value_readout(
    show_value: bool,
    value: f32,
    indeterminate: bool,
    load_mono_font: impl FnOnce() -> SharedString,
) -> Option<ProgressValueReadout> {
    show_value.then(|| ProgressValueReadout {
        text: format_progress_value(value, indeterminate),
        mono_font: load_mono_font(),
    })
}

impl RenderOnce for NorelProgress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (theme, spring_control) = with_scoped_preset(self.scope.as_ref(), cx, |resolved| {
            let preset = resolved.preset();
            (
                resolve_progress_theme(&preset.style, self.scope.as_ref(), self.tone),
                preset.motion.spring_control,
            )
        });
        let animating = should_animate_progress(
            self.indeterminate,
            window.is_window_active(),
            cx.reduce_motion(),
        );
        let elapsed_secs = if animating {
            let now = cx.background_executor().now();
            let epoch = *PROGRESS_EPOCH.get_or_init(|| now);
            window.request_animation_frame();
            Some(now.saturating_duration_since(epoch).as_secs_f32())
        } else {
            None
        };
        let value = if self.indeterminate {
            self.value
        } else {
            self.spring_display_value(spring_control, window, cx)
        };
        let value_readout =
            resolve_progress_value_readout(self.show_value, value, self.indeterminate, || {
                norel_mono_font(cx)
            });
        let args = ProgressRenderArgs {
            value,
            indeterminate: self.indeterminate,
            label: self.label,
            thickness_px: self.thickness_px,
            diameter_px: self.diameter_px,
            elapsed_secs,
            value_readout,
            style: self.style,
        };
        match self.kind {
            NorelProgressKind::Linear => render_linear_progress(args, &theme),
            NorelProgressKind::Circular => render_circular_progress(args, &theme),
        }
    }
}

#[cfg(test)]
#[path = "progress_tests.rs"]
mod tests;
