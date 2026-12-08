use std::collections::HashSet;

use super::*;

const SPEC: SpringSpec = SpringSpec::new(240, 0.80, 0.002);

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
fn track_caller_ids_are_distinct_per_call_site_and_overridable() {
    let a = NorelProgress::circular(0.2);
    let b = NorelProgress::circular(0.2);
    assert_ne!(a.id, b.id, "distinct call sites must key distinct springs");
    assert!(matches!(a.id, ElementId::CodeLocation(_)));
    let named = NorelProgress::linear(0.4).id("sync-bar");
    assert_eq!(named.id, ElementId::from("sync-bar"));
}

#[test]
fn ring_arc_plan_uses_sdf_for_empty_and_full_and_quantizes_partials() {
    assert_eq!(plan_ring_arc(0.0, false, None), RingArc::Empty);
    assert_eq!(plan_ring_arc(0.0004, false, None), RingArc::Empty);
    assert_eq!(plan_ring_arc(1.0, false, None), RingArc::Full);
    assert_eq!(plan_ring_arc(0.9995, false, None), RingArc::Full);
    assert_eq!(plan_ring_arc(f32::NAN, false, None), RingArc::Empty);

    let mut shapes = HashSet::new();
    for i in 0..=20_000 {
        let v = i as f32 / 20_000.0;
        if let RingArc::Partial {
            start_rad,
            sweep_rad,
        } = plan_ring_arc(v, false, None)
        {
            assert!((start_rad + FRAC_PI_2).abs() < 1e-6);
            assert!(
                sweep_rad > 0.0 && sweep_rad < TAU,
                "sweep {sweep_rad} must stay open"
            );
            shapes.insert(sweep_rad.to_bits());
        }
    }
    assert!(
        shapes.len() <= SWEEP_BUCKETS as usize,
        "{} shapes",
        shapes.len()
    );
    assert!((quantize_sweep_fraction(0.6812) - 0.68).abs() < 1e-6);
}

#[test]
fn ring_geometry_snaps_to_device_pixels_and_arc_path_builds_on_midline() {
    use crate::progress_render::{RingGeometry, build_ring_arc_path};
    use gpui_kit::{LineCap, point, px};

    let geom = RingGeometry::snapped(point(px(10.3), px(20.7)), 34.0, 4.0, 1.25);
    for v in [geom.origin_x, geom.origin_y, geom.diameter] {
        assert!(
            ((v * 1.25) - (v * 1.25).round()).abs() < 1e-4,
            "{v} not device-aligned"
        );
    }
    let (top_x, top_y) = geom.midline_point(-FRAC_PI_2);
    assert!((top_x - (geom.origin_x + geom.diameter * 0.5)).abs() < 1e-4);
    assert!((top_y - (geom.origin_y + geom.thickness * 0.5)).abs() < 1e-4);

    for sweep in [0.01 * TAU, 0.49 * TAU, 0.5 * TAU, 0.995 * TAU] {
        for cap in [LineCap::Round, LineCap::Butt] {
            assert!(build_ring_arc_path(geom, -FRAC_PI_2, sweep, cap).is_some());
        }
    }
    assert!(build_ring_arc_path(geom, -FRAC_PI_2, 0.0, LineCap::Round).is_none());
    assert!(build_ring_arc_path(geom, f32::NAN, PI, LineCap::Round).is_none());
}

#[test]
fn indeterminate_arc_cycles_through_bounded_discrete_phases() {
    let mut shapes = HashSet::new();
    for frame in 0..2_000 {
        let secs = frame as f32 / 144.0;
        match plan_ring_arc(0.0, true, Some(secs)) {
            RingArc::Partial {
                start_rad,
                sweep_rad,
            } => {
                assert!(sweep_rad > 0.1 * TAU && sweep_rad < 0.35 * TAU);
                shapes.insert((start_rad.to_bits(), sweep_rad.to_bits()));
            }
            other => panic!("indeterminate must plan a partial arc, got {other:?}"),
        }
    }
    assert_eq!(shapes.len(), INDETERMINATE_PHASES as usize);
    assert_eq!(
        plan_ring_arc(0.0, true, None),
        plan_ring_arc(0.0, true, Some(0.0))
    );
}

#[test]
fn value_spring_snaps_when_instant_and_glides_to_rest_otherwise() {
    let rest = SpringState {
        position: 350.0,
        velocity: 0.0,
    };
    let (snapped, settled) = advance_progress_spring(SPEC, rest, 0.35, 0.68, 0.016, true);
    assert!(settled && (snapped.position - 680.0).abs() < 1e-3);

    let (idle, idle_settled) = advance_progress_spring(SPEC, rest, 0.35, 0.35, 5.0, false);
    assert!(
        idle_settled && idle == rest,
        "at-rest spring must request zero frames"
    );

    let (first, first_settled) = advance_progress_spring(SPEC, rest, 0.35, 0.68, 30.0, false);
    assert!(
        !first_settled && (first.position - 350.0).abs() < 1e-3,
        "restart uses dt = 0"
    );

    let mut state = first;
    let mut prev = state.position;
    let mut frames = 0;
    loop {
        let (next, done) = advance_progress_spring(SPEC, state, 0.68, 0.68, 1.0 / 60.0, false);
        assert!(
            next.position + 1e-3 >= prev,
            "critically damped: monotone, no overshoot"
        );
        assert!(next.position <= 680.0 + 1e-3);
        prev = next.position;
        state = next;
        frames += 1;
        if done {
            break;
        }
        assert!(frames < 240, "spring failed to settle");
    }
    assert!((state.position - 680.0).abs() < 1e-3 && state.velocity == 0.0);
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
