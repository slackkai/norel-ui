use std::time::Duration;

use super::*;

#[test]
fn wheel_spring_converges_clamps_bounds_and_syncs_external_offsets() {
    let t0 = Instant::now();
    let at = |ms| t0 + Duration::from_millis(ms);
    let mut s = SmoothScrollState::at(0.0, t0);
    assert!(!s.accumulate_wheel(0.0, 500.0, 60.0, t0));
    assert!(s.accumulate_wheel(0.0, 500.0, -180.0, t0));
    assert!(s.accumulate_wheel(0.0, 500.0, -450.0, t0) && s.target_depth == 500.0);
    assert!(!s.accumulate_wheel(0.0, 500.0, -60.0, t0));

    let mut y = 0.0_f32;
    let mut min_y = 0.0_f32;
    assert!((1..=120).any(|i| {
        let Some((ny, anim)) = s.step(y, 500.0, 180, true, at(i * 16)) else {
            return false;
        };
        (y, min_y) = (ny, min_y.min(ny));
        !anim
    }));
    assert!((y + 500.0).abs() < 1e-4 && min_y >= -500.0 - 1e-4);
    assert!(s.step(y, 500.0, 180, true, at(3000)).is_none());
    assert!(s.accumulate_wheel(0.0, 800.0, -240.0, at(4000)));
    assert!(s.step(0.0, 800.0, 180, true, at(4032)).is_some_and(|x| x.1));
    assert!(s.step(-600.0, 800.0, 180, true, at(4048)).is_none());
    assert!(!s.active && s.depth.position == 600.0 && s.target_depth == 600.0);
    assert!(s.accumulate_wheel(-600.0, 800.0, 120.0, at(4064)));
    assert_eq!(
        s.step(-600.0, 800.0, 180, false, at(4080)),
        Some((-480.0, false))
    );
    assert_eq!(resolve_response_ms(None, 90), 140);
    assert_eq!(resolve_response_ms(None, 320), 220);
    assert_eq!(resolve_response_ms(Some(160.0), 320), 160);
}

#[test]
fn slim_scrollbar_policy_maps_modes_and_preserves_bool_api() {
    assert_eq!(ScrollbarVisibility::default(), ScrollbarVisibility::Auto);
    assert_eq!(
        ScrollbarVisibility::Auto.mode(),
        Some(ScrollbarMode::Scrolling)
    );
    assert_eq!(
        ScrollbarVisibility::Hover.mode(),
        Some(ScrollbarMode::Hover)
    );
    assert_eq!(
        ScrollbarVisibility::Always.mode(),
        Some(ScrollbarMode::Always)
    );
    assert_eq!(ScrollbarVisibility::Hidden.mode(), None);
    assert_eq!(
        ScrollbarVisibility::for_rail_width(80.0),
        ScrollbarVisibility::Hidden
    );
    assert_eq!(
        ScrollbarVisibility::for_rail_width(216.0),
        ScrollbarVisibility::Scrolling
    );
    let hidden = NorelSmoothScroll::new("s").scrollbar(false);
    assert_eq!(hidden.visibility, ScrollbarVisibility::Hidden);
    assert_eq!(hidden.scrollbar(true).visibility, ScrollbarVisibility::Auto);

    let mut style = norel_design::preset::DesignPreset::resolve_current(
        norel_design::preset::DesignConfig::default(),
    )
    .style;
    style.border_style = BorderStyle::Hairline;
    let m = slim_scrollbar_metrics(&style);
    assert!(m.thumb_width < m.thumb_hover_width);
    assert!(m.inset + m.thumb_hover_width <= m.track_width);
    assert!(m.radius >= 999.0);
    style.border_style = BorderStyle::BoldInk;
    assert!(slim_scrollbar_metrics(&style).radius.abs() < f32::EPSILON);
}

#[test]
fn editor_wheel_reversal_drops_queued_distance_and_yields_to_dragging() {
    let t = Instant::now();
    let at = |ms| t + Duration::from_millis(ms);
    let mut wheel = SmoothScrollState::at(-200., t);
    assert!(wheel.editor_wheel(-200., 900., -480., t));
    let Some((y, true)) = wheel.step(-200., 900., 150, true, at(16)) else {
        panic!("wheel should have started moving");
    };
    assert!(y < -200. && y > -680.);
    assert!(wheel.editor_wheel(y, 900., 60., at(16)));
    let Some((back, true)) = wheel.step(y, 900., 150, true, at(32)) else {
        panic!("direction change must start a fresh glide");
    };
    assert!(back > y && back < y + 60.);
    assert!(wheel.step(-750., 900., 150, true, at(48)).is_none());
    assert!(!wheel.active);
}

#[test]
fn editor_wheel_is_time_based_and_stops_at_the_edge() {
    for tick in [4, 8, 16, 32] {
        let t = Instant::now();
        let mut s = SmoothScrollState::at(0., t);
        assert!(s.editor_wheel(0., 300., -900., t));
        assert!(s.editor_wheel(0., 300., -20., t));
        let mut y = 0.;
        for frame in 1..=100 {
            let now = t + Duration::from_millis(frame * tick);
            let Some((next, more)) = s.step(y, 300., 150, true, now) else {
                break;
            };
            assert!(next <= y && next >= -300.);
            y = next;
            if !more {
                break;
            }
        }
        assert!(!s.active);
        assert_eq!(y, -300.);
        assert!(!s.editor_wheel(y, 300., -50., t));
    }
}

#[test]
fn smooth_wheel_filter_passes_horizontal_and_modifier_gestures_through() {
    let plain = Modifiers::default();
    assert!(should_smooth_wheel(0., -3., plain, false, true));
    assert!(!should_smooth_wheel(0., -3., plain, true, true));
    assert!(!should_smooth_wheel(0., -3., plain, false, false));
    assert!(!should_smooth_wheel(-3., 1., plain, false, true));
    assert!(!should_smooth_wheel(0., 0., plain, false, true));
    for m in [
        Modifiers {
            shift: true,
            ..plain
        },
        Modifiers {
            control: true,
            ..plain
        },
        Modifiers {
            platform: true,
            ..plain
        },
        Modifiers { alt: true, ..plain },
    ] {
        assert!(!should_smooth_wheel(0., -3., m, false, true));
    }
}
