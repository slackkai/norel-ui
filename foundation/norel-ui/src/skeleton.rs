//! Low-power loading placeholder (`NorelSkeleton`) safe for Norel's `0.00%` idle CPU budget.
//!
//! Unlike unbounded repeating animations, `NorelSkeleton` defaults to a static surface block
//! (`animate = false`). When pulse animation is explicitly opted in, frames are scheduled
//! strictly while `window.is_window_active() && !cx.reduce_motion()` and pause immediately
//! on window blur or reduced-motion activation.

use std::f32::consts::TAU;
use std::sync::OnceLock;
use std::time::Instant;

use gpui_kit::{
    App, IntoElement, Pixels, Refineable as _, RenderOnce, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::{NorelScope, SurfaceLevel};

use crate::theme_bridge::{
    active_backdrop_status, active_design_preset, color_with_alpha, rgba_to_hsla,
};

const PULSE_PERIOD_SECS: f32 = 1.8;
const PULSE_MIN_OPACITY: f32 = 0.48;
const PULSE_MAX_OPACITY: f32 = 1.0;

static PULSE_EPOCH: OnceLock<Instant> = OnceLock::new();

#[derive(Clone, Copy, Debug, PartialEq)]
enum SkeletonShape {
    Block,
    Line,
    Circle(Pixels),
    Card(Pixels),
}

/// Static-by-default placeholder primitive with blur- and reduced-motion-safe opt-in pulsing.
#[derive(IntoElement)]
pub struct NorelSkeleton {
    shape: SkeletonShape,
    animate: bool,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelSkeleton {
    /// Creates a generic rectangular placeholder (`w_full().h(px(16.0))`, static default).
    #[must_use]
    pub fn new() -> Self {
        Self {
            shape: SkeletonShape::Block,
            animate: false,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Creates a single text-line placeholder (`w_full().h(px(14.0))`, configurable via `Styled`).
    #[must_use]
    pub fn line() -> Self {
        Self {
            shape: SkeletonShape::Line,
            ..Self::new()
        }
    }

    /// Creates a circular avatar or icon placeholder (`size(diameter)` + `rounded_full()`).
    #[must_use]
    pub fn circle(diameter: Pixels) -> Self {
        Self {
            shape: SkeletonShape::Circle(diameter),
            ..Self::new()
        }
    }

    /// Creates a rectangular card or media placeholder (`w_full().h(height)`).
    #[must_use]
    pub fn card(height: Pixels) -> Self {
        Self {
            shape: SkeletonShape::Card(height),
            ..Self::new()
        }
    }

    /// Toggles smooth opacity pulsing (default `false` for strict `0.00%` idle CPU).
    ///
    /// Even when enabled, animation runs ONLY while `window.is_window_active() && !cx.reduce_motion()`,
    /// stopping immediately when the window blurs or reduced motion is active.
    #[must_use]
    pub fn animate(mut self, animate: bool) -> Self {
        self.animate = animate;
        self
    }

    /// Applies an optional local [`NorelScope`] override for surface rung, radius, border, or accent.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }
}

impl Default for NorelSkeleton {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for NorelSkeleton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Pure gating rule determining whether [`NorelSkeleton`] may schedule pulse animation frames.
#[must_use]
pub(crate) const fn should_animate_skeleton(
    animate: bool,
    window_active: bool,
    reduce_motion: bool,
) -> bool {
    animate && window_active && !reduce_motion
}

/// Pure periodic cosine opacity wave bounded strictly within `[0.48, 1.0]`.
#[must_use]
pub(crate) fn skeleton_pulse_opacity(elapsed_secs: f32) -> f32 {
    if !elapsed_secs.is_finite() {
        return PULSE_MAX_OPACITY;
    }
    let phase = (elapsed_secs.rem_euclid(PULSE_PERIOD_SECS) / PULSE_PERIOD_SECS) * TAU;
    let midpoint = (PULSE_MAX_OPACITY + PULSE_MIN_OPACITY) * 0.5;
    let amplitude = (PULSE_MAX_OPACITY - PULSE_MIN_OPACITY) * 0.5;
    (midpoint + amplitude * phase.cos()).clamp(PULSE_MIN_OPACITY, PULSE_MAX_OPACITY)
}

impl RenderOnce for NorelSkeleton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let style = &preset.style;
        let scope = self.scope.unwrap_or_default();

        let base_surface = match scope.surface_level {
            Some(level) => style.colors.surfaces.at(level),
            None => style
                .colors
                .surfaces
                .at(SurfaceLevel::High)
                .blend(style.colors.on_surface, 0.08),
        };
        let fill = match scope.accent_override {
            Some(accent) => rgba_to_hsla(base_surface.blend(accent, 0.14)),
            None => rgba_to_hsla(base_surface),
        };

        let show_border = scope.show_border.unwrap_or(false);
        let border_alpha = if active_backdrop_status(cx).0.is_translucent() {
            style.backdrop_alpha.border_alpha
        } else {
            1.0
        };
        let border_color = color_with_alpha(style.colors.outline_variant, border_alpha);

        let pulsing =
            should_animate_skeleton(self.animate, window.is_window_active(), cx.reduce_motion());
        let opacity = if pulsing {
            let now = cx.background_executor().now();
            let epoch = *PULSE_EPOCH.get_or_init(|| now);
            let elapsed = now.saturating_duration_since(epoch).as_secs_f32();
            window.request_animation_frame();
            skeleton_pulse_opacity(elapsed)
        } else {
            PULSE_MAX_OPACITY
        };

        let mut el = match self.shape {
            SkeletonShape::Block => div()
                .w_full()
                .min_w(px(0.0))
                .h(px(16.0))
                .rounded(px(scope.radius_override.unwrap_or(style.radius.sm))),
            SkeletonShape::Line => div()
                .w_full()
                .min_w(px(0.0))
                .h(px(14.0))
                .rounded(px(scope.radius_override.unwrap_or(style.radius.sm))),
            SkeletonShape::Circle(diameter) => {
                div().flex_shrink_0().w(diameter).h(diameter).rounded_full()
            }
            SkeletonShape::Card(height) => div()
                .w_full()
                .min_w(px(0.0))
                .h(height)
                .rounded(px(scope.radius_override.unwrap_or(style.radius.card))),
        };

        el = el.bg(fill).opacity(opacity).when(show_border, |this| {
            this.border_1().border_color(border_color)
        });

        el.style().refine(&self.style);
        el
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skeleton_defaults_to_static_zero_cpu_mode() {
        assert!(!NorelSkeleton::new().animate);
        assert!(!NorelSkeleton::default().animate);
        assert!(!NorelSkeleton::line().animate);
        assert!(!NorelSkeleton::circle(px(32.0)).animate);
        assert!(!NorelSkeleton::card(px(96.0)).animate);
        assert!(NorelSkeleton::line().animate(true).animate);
    }

    #[test]
    fn pulse_gate_stops_on_blur_or_reduced_motion() {
        assert!(!should_animate_skeleton(false, true, false));
        assert!(!should_animate_skeleton(true, false, false));
        assert!(!should_animate_skeleton(true, true, true));
        assert!(!should_animate_skeleton(true, false, true));
        assert!(should_animate_skeleton(true, true, false));
    }

    #[test]
    fn pulse_opacity_stays_smoothly_bounded_and_periodic() {
        let at_zero = skeleton_pulse_opacity(0.0);
        let at_half = skeleton_pulse_opacity(PULSE_PERIOD_SECS * 0.5);
        let at_full = skeleton_pulse_opacity(PULSE_PERIOD_SECS);

        assert!((at_zero - PULSE_MAX_OPACITY).abs() < 1e-4);
        assert!((at_half - PULSE_MIN_OPACITY).abs() < 1e-4);
        assert!((at_full - PULSE_MAX_OPACITY).abs() < 1e-4);

        for step in 0..=36 {
            let t = (step as f32) * 0.1;
            let value = skeleton_pulse_opacity(t);
            assert!(
                (PULSE_MIN_OPACITY..=PULSE_MAX_OPACITY).contains(&value),
                "opacity {value} out of bounds at t={t}"
            );
        }
        assert_eq!(skeleton_pulse_opacity(f32::NAN), PULSE_MAX_OPACITY);
    }
}
