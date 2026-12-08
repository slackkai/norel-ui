//! Engine-safe linear and circular progress indicators ([`NorelProgress`]) using zero path
//! allocation (GPU-SDF quads only) and strict `0.00%` idle CPU by default.
//!
//! Determinate mode is the default (`indeterminate = false`) and requests zero animation frames.
//! Opt-in `indeterminate(true)` is strictly gated on `window.is_window_active() && !cx.reduce_motion()`
//! and freezes immediately on window blur or reduced-motion activation.

use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;
use std::time::Instant;

use gpui_kit::{App, IntoElement, RenderOnce, SharedString, StyleRefinement, Styled, Window};
use norel_design::spec::NorelScope;

use crate::progress_render::{
    ProgressRenderArgs, render_circular_progress, render_linear_progress,
};
use crate::theme_bridge::{active_design_preset, norel_mono_font};

const LINEAR_INDETERMINATE_PERIOD_SECS: f32 = 1.4;
const MAX_ARC_STEP_PX: f32 = 1.05;
const MAX_ARC_STEPS: usize = 512;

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
    /// Circular ring indicator rendered via zero-cache GPU SDF quads.
    Circular,
}

/// Top-left element-local quad coordinate for a single circular progress arc stamp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RingArcPoint {
    pub x: f32,
    pub y: f32,
}

/// Determinate or opt-in indeterminate progress indicator supporting both linear bars and
/// GPU-SDF circular rings across all six `CardStyle` paradigms.
#[derive(IntoElement)]
pub struct NorelProgress {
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
    pub fn linear(value: f32) -> Self {
        Self {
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

    /// Determinate circular ring indicator (`value` clamped to `0.0..=1.0`, rendered via GPU SDF quads).
    #[must_use]
    pub fn circular(value: f32) -> Self {
        Self {
            kind: NorelProgressKind::Circular,
            ..Self::linear(value)
        }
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

/// Pure gating rule determining whether [`NorelProgress`] may request animation frames.
#[must_use]
pub(crate) const fn should_animate_progress(
    indeterminate: bool,
    window_active: bool,
    reduce_motion: bool,
) -> bool {
    indeterminate && window_active && !reduce_motion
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

/// Computes densely overlapping `thickness × thickness` GPU SDF stamp origins along the midline
/// circle `R = (diameter - thickness) / 2` with arc spacing `<= 1.05px` (zero vector path cache).
#[must_use]
pub(crate) fn compute_ring_arc_points(
    diameter: f32,
    thickness: f32,
    start_angle_rad: f32,
    sweep_rad: f32,
) -> Vec<RingArcPoint> {
    if ![diameter, thickness, start_angle_rad, sweep_rad]
        .into_iter()
        .all(f32::is_finite)
        || diameter <= 2.0
        || thickness <= 0.5
        || sweep_rad <= 1e-4
    {
        return Vec::new();
    }
    let t = thickness.clamp(1.0, diameter * 0.45);
    let radius = (diameter - t) * 0.5;
    if radius <= 0.5 {
        return Vec::new();
    }
    let sweep = sweep_rad.clamp(0.0, TAU);
    let arc_len = radius * sweep;
    let steps = ((arc_len / MAX_ARC_STEP_PX).ceil() as usize).clamp(1, MAX_ARC_STEPS);
    let center = diameter * 0.5;
    let half_t = t * 0.5;
    let max_origin = (diameter - t).max(0.0);
    let mut points = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let angle = start_angle_rad + sweep * (i as f32 / steps as f32);
        let x = (center + radius * angle.cos() - half_t).clamp(0.0, max_origin);
        let y = (center + radius * angle.sin() - half_t).clamp(0.0, max_origin);
        points.push(RingArcPoint { x, y });
    }
    points
}

impl RenderOnce for NorelProgress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let mono_font = norel_mono_font(cx);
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
        let value_text = if self.indeterminate {
            SharedString::from("...")
        } else {
            SharedString::from(format!("{}%", (self.value * 100.0).round() as u32))
        };
        let args = ProgressRenderArgs {
            value: self.value,
            indeterminate: self.indeterminate,
            tone: self.tone,
            label: self.label,
            show_value: self.show_value,
            thickness_px: self.thickness_px,
            diameter_px: self.diameter_px,
            scope: self.scope,
            elapsed_secs,
            value_text,
            mono_font,
            style: self.style,
        };
        match self.kind {
            NorelProgressKind::Linear => render_linear_progress(args, &preset.style),
            NorelProgressKind::Circular => render_circular_progress(args, &preset.style),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use super::*;

    #[test]
    fn progress_defaults_to_static_and_gates_animation_strictly() {
        assert!(!NorelProgress::linear(0.5).indeterminate);
        assert!(!NorelProgress::circular(0.75).indeterminate);
        assert!((NorelProgress::linear(1.5).value - 1.0).abs() < 1e-6);
        assert!(NorelProgress::linear(f32::NAN).value.abs() < 1e-6);

        assert!(!should_animate_progress(false, true, false));
        assert!(!should_animate_progress(true, false, false));
        assert!(!should_animate_progress(true, true, true));
        assert!(!should_animate_progress(true, false, true));
        assert!(should_animate_progress(true, true, false));
    }

    #[test]
    fn ring_arc_points_stay_dense_and_bounded_inside_diameter() {
        assert!(compute_ring_arc_points(36.0, 4.0, -FRAC_PI_2, 0.0).is_empty());
        assert!(compute_ring_arc_points(f32::NAN, 4.0, 0.0, PI).is_empty());
        assert!(compute_ring_arc_points(2.0, 4.0, 0.0, PI).is_empty());

        let diameter = 44.0;
        let thickness = 4.0;
        let pts = compute_ring_arc_points(diameter, thickness, -FRAC_PI_2, TAU);
        assert!(pts.len() >= 100);
        assert!((pts[0].x - (diameter - thickness) * 0.5).abs() < 1e-3);
        assert!(pts[0].y.abs() < 1e-3);
        for pt in &pts {
            assert!(pt.x >= 0.0 && pt.x <= diameter - thickness + 1e-3);
            assert!(pt.y >= 0.0 && pt.y <= diameter - thickness + 1e-3);
        }
        for pair in pts.windows(2) {
            let dist = (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y);
            assert!(dist <= 1.15, "arc step {dist} exceeded 1.15px");
        }
    }

    #[test]
    fn indeterminate_linear_span_remains_smoothly_bounded_and_periodic() {
        for step in 0..=40 {
            let t = step as f32 * 0.07;
            let (start, width) = compute_indeterminate_linear_span(t);
            assert!((0.0..=1.0).contains(&start));
            assert!((0.05..=1.0).contains(&width));
            assert!(
                start + width <= 1.0 + 1e-5,
                "span overflow at t={t}: start={start}, width={width}"
            );
        }
        let (s0, w0) = compute_indeterminate_linear_span(0.0);
        let (sp, wp) = compute_indeterminate_linear_span(LINEAR_INDETERMINATE_PERIOD_SECS);
        assert!((s0 - sp).abs() < 1e-4 && (w0 - wp).abs() < 1e-4);
        assert_eq!(compute_indeterminate_linear_span(f32::NAN), (0.25, 0.35));
    }
}
