//! Pure spring physics, velocity-coupled thumb geometry clamping, and preset/scope precedence
//! helpers for [`crate::switch::NorelSwitch`].

use gpui_kit::{SpringConfig, SpringState};
use norel_design::spec::{FeedbackSpec, NorelScope, SpringSpec};

pub(crate) const TONAL_TRACK_W: f32 = 52.0;
pub(crate) const TONAL_TRACK_H: f32 = 30.0;
pub(crate) const TONAL_BORDER: f32 = 2.0;
pub(crate) const TONAL_INNER_PAD: f32 = 1.5;
pub(crate) const TONAL_THUMB_MIN: f32 = 16.0;
pub(crate) const TONAL_THUMB_MAX: f32 = 23.0;
pub(crate) const TONAL_MAX_STRETCH: f32 = 6.0;

pub(crate) const PRECISION_TRACK_W: f32 = 36.0;
pub(crate) const PRECISION_TRACK_H: f32 = 20.0;
pub(crate) const PRECISION_BORDER: f32 = 1.0;
pub(crate) const PRECISION_INNER_PAD: f32 = 2.0;
pub(crate) const PRECISION_THUMB: f32 = 14.0;

pub(crate) const SWITCH_POS_EPSILON: f32 = 0.002;
pub(crate) const SWITCH_VEL_EPSILON: f32 = 0.02;

/// Computed thumb geometry inside the track's inner content box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitchThumbMetrics {
    /// Horizontal offset from the leading edge of the track's inner content box.
    pub left_px: f32,
    /// Horizontal width of the thumb (includes velocity-coupled stretch in `Tonal` mode).
    pub width_px: f32,
    /// Vertical diameter of the thumb.
    pub height_px: f32,
    /// Normalized checkmark opacity (`0.0..=1.0`).
    pub check_opacity: f32,
}

/// Converts a pure-Rust [`SpringSpec`] into GPUI's analytic [`SpringConfig`].
#[must_use]
pub fn spring_config_from_spec(spec: SpringSpec) -> SpringConfig {
    let response_s = (spec.response_ms.max(1) as f32) / 1000.0;
    let omega = std::f32::consts::TAU / response_s;
    let damping_ratio = spec.damping_ratio.max(0.05);
    SpringConfig::new(omega * omega, 2.0 * damping_ratio * omega, 1.0)
}

/// Resolves effective elastic thumb behavior (`instance -> NorelScope -> Preset.feedback`).
#[must_use]
pub const fn resolve_elastic_switch(
    instance_override: Option<bool>,
    scope: Option<&NorelScope>,
    feedback: &FeedbackSpec,
) -> bool {
    if let Some(elastic) = instance_override {
        return elastic;
    }
    if let Some(scope) = scope
        && let Some(elastic) = scope.elastic_switch_thumb
    {
        return elastic;
    }
    feedback.elastic_switch_thumb
}

/// Computes strictly clamped thumb position, diameter, horizontal stretch, and checkmark opacity.
#[must_use]
pub fn compute_thumb_metrics(state: SpringState, elastic: bool) -> SwitchThumbMetrics {
    let pos = if state.position.is_finite() {
        state.position
    } else {
        0.0
    };
    let vel = if state.velocity.is_finite() {
        state.velocity
    } else {
        0.0
    };
    let t = pos.clamp(0.0, 1.0);

    if elastic {
        let inner_w = TONAL_TRACK_W - TONAL_BORDER * 2.0;
        let usable_min = TONAL_INNER_PAD;
        let usable_max = inner_w - TONAL_INNER_PAD;
        let max_w = (usable_max - usable_min).max(TONAL_THUMB_MIN);

        let height = TONAL_THUMB_MIN + (TONAL_THUMB_MAX - TONAL_THUMB_MIN) * t;
        let stretch = (vel.abs() * 0.95).clamp(0.0, TONAL_MAX_STRETCH);
        let width = (height + stretch).clamp(TONAL_THUMB_MIN, max_w);

        let rest_left_center = 5.0 + TONAL_THUMB_MIN * 0.5;
        let rest_right_center = usable_max - TONAL_THUMB_MAX * 0.5;
        let center = rest_left_center + (rest_right_center - rest_left_center) * pos;
        let left = (center - width * 0.5).clamp(usable_min, usable_max - width);
        let check_opacity = ((t - 0.52) / 0.48).clamp(0.0, 1.0);

        SwitchThumbMetrics {
            left_px: left,
            width_px: width,
            height_px: height,
            check_opacity,
        }
    } else {
        let inner_w = PRECISION_TRACK_W - PRECISION_BORDER * 2.0;
        let usable_min = PRECISION_INNER_PAD;
        let usable_max = inner_w - PRECISION_INNER_PAD;
        let travel = (usable_max - usable_min - PRECISION_THUMB).max(0.0);
        let left = (usable_min + travel * t).clamp(usable_min, usable_max - PRECISION_THUMB);

        SwitchThumbMetrics {
            left_px: left,
            width_px: PRECISION_THUMB,
            height_px: PRECISION_THUMB,
            check_opacity: 0.0,
        }
    }
}

/// Advances a switch spring by `dt_secs`, settling cleanly to `(target, 0.0)` within epsilon.
#[must_use]
pub fn step_switch_spring(
    config: SpringConfig,
    state: SpringState,
    target: f32,
    dt_secs: f32,
) -> (SpringState, bool) {
    let dt = dt_secs.clamp(0.0, 0.05);
    let next = config.step(state, target, dt);
    if !next.position.is_finite() || !next.velocity.is_finite() {
        return (
            SpringState {
                position: target,
                velocity: 0.0,
            },
            true,
        );
    }
    let settled = (next.position - target).abs() <= SWITCH_POS_EPSILON
        && next.velocity.abs() <= SWITCH_VEL_EPSILON;
    if settled {
        (
            SpringState {
                position: target,
                velocity: 0.0,
            },
            true,
        )
    } else {
        (next, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use norel_design::preset::{DesignPreset, SeedColor};
    use norel_design::spec::ThemeMode;

    #[test]
    fn rapid_interruption_preserves_spring_velocity_continuity() {
        let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);
        let cfg = spring_config_from_spec(tonal.motion.spring_move);

        let mut state = SpringState {
            position: 0.0,
            velocity: 0.0,
        };
        for _ in 0..4 {
            let (next, settled) = step_switch_spring(cfg, state, 1.0, 0.015);
            assert!(!settled);
            state = next;
        }
        assert!(state.position > 0.1 && state.position < 0.95);
        assert!(state.velocity > 0.5);

        let pos_before = state.position;
        let (retargeted, _) = step_switch_spring(cfg, state, 0.0, 0.004);
        assert!((retargeted.position - pos_before).abs() < 0.15);
        assert!(retargeted.velocity.is_finite());

        let mut cur = retargeted;
        let mut settled = false;
        for _ in 0..200 {
            let (next, done) = step_switch_spring(cfg, cur, 0.0, 0.016);
            cur = next;
            if done {
                settled = true;
                break;
            }
        }
        assert!(settled);
        assert_eq!(cur.position, 0.0);
        assert_eq!(cur.velocity, 0.0);
    }

    #[test]
    fn elastic_thumb_stretch_clamps_strictly_inside_track_with_zero_nan() {
        let inner_w = TONAL_TRACK_W - TONAL_BORDER * 2.0;
        let extreme_states = [
            SpringState {
                position: -0.4,
                velocity: -50.0,
            },
            SpringState {
                position: 0.0,
                velocity: 0.0,
            },
            SpringState {
                position: 0.5,
                velocity: 12.0,
            },
            SpringState {
                position: 1.0,
                velocity: 0.0,
            },
            SpringState {
                position: 1.35,
                velocity: 60.0,
            },
            SpringState {
                position: f32::NAN,
                velocity: f32::INFINITY,
            },
        ];
        for st in extreme_states {
            let m = compute_thumb_metrics(st, true);
            assert!(m.left_px.is_finite());
            assert!(m.width_px.is_finite());
            assert!(m.height_px.is_finite());
            assert!(m.check_opacity.is_finite());
            assert!(m.left_px >= TONAL_INNER_PAD - 1e-4);
            assert!(m.left_px + m.width_px <= inner_w - TONAL_INNER_PAD + 1e-4);
            assert!(m.width_px <= m.height_px + TONAL_MAX_STRETCH + 1e-4);
        }

        let pm = compute_thumb_metrics(
            SpringState {
                position: 0.5,
                velocity: 20.0,
            },
            false,
        );
        assert!((pm.width_px - PRECISION_THUMB).abs() < 1e-4);
        assert_eq!(pm.check_opacity, 0.0);
    }

    #[test]
    fn elastic_precedence_follows_instance_then_scope_then_preset() {
        let precision = DesignPreset::precision(ThemeMode::Dark);
        let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);

        assert!(!resolve_elastic_switch(None, None, &precision.feedback));
        assert!(resolve_elastic_switch(None, None, &tonal.feedback));

        let on = NorelScope::new().with_elastic_switch(true);
        let off = NorelScope::new().with_elastic_switch(false);
        assert!(resolve_elastic_switch(None, Some(&on), &precision.feedback));
        assert!(!resolve_elastic_switch(None, Some(&off), &tonal.feedback));
        assert!(!resolve_elastic_switch(
            Some(false),
            Some(&on),
            &tonal.feedback
        ));
        assert!(resolve_elastic_switch(
            Some(true),
            Some(&off),
            &precision.feedback
        ));
    }
}
