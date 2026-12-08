//! Unit tests verifying asymmetric `Corners<Pixels>`, 2px corner-click geometry, and true
//! circular vs SDF fallback ripples in [`super`].

use super::*;

fn asymmetric_container_sdf(x: f32, y: f32, w: f32, h: f32, radii: CornerRadii) -> f32 {
    let c = radii.clamped(w, h);
    let half_w = w * 0.5;
    let half_h = h * 0.5;
    let cx = x - half_w;
    let cy = y - half_h;
    let r = if cx < 0.0 {
        if cy < 0.0 { c.top_left } else { c.bottom_left }
    } else if cy < 0.0 {
        c.top_right
    } else {
        c.bottom_right
    };
    let qx = cx.abs() - (half_w - r);
    let qy = cy.abs() - (half_h - r);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

/// Exact CPU port of GPUI's HLSL `quad_sdf` (`shaders.hlsl:263-313`).
fn gpui_quad_sdf(px_x: f32, px_y: f32, q: RippleQuad) -> f32 {
    let half_w = q.width * 0.5;
    let half_h = q.height * 0.5;
    let cx = px_x - (q.x + half_w);
    let cy = px_y - (q.y + half_h);
    let radius = if cx < 0.0 {
        if cy < 0.0 { q.top_left } else { q.bottom_left }
    } else if cy < 0.0 {
        q.top_right
    } else {
        q.bottom_right
    };
    let corner_x = cx.abs() - half_w + radius;
    let corner_y = cy.abs() - half_h + radius;
    if radius == 0.0 {
        corner_x.max(corner_y)
    } else {
        corner_x.max(0.0).hypot(corner_y.max(0.0)) + corner_x.max(corner_y).min(0.0) - radius
    }
}

fn assert_quad_inside_and_continuous(q: RippleQuad, w: f32, h: f32, c: CornerRadii) {
    let mut min_sdf = f32::INFINITY;
    let mut y = 0.0_f32;
    while y <= h {
        let mut x = 0.0_f32;
        while x <= w {
            let qd = gpui_quad_sdf(x, y, q);
            min_sdf = min_sdf.min(qd);
            if qd <= 0.0 {
                let cd = asymmetric_container_sdf(x, y, w, h, c);
                assert!(
                    cd <= 0.05,
                    "({x},{y}) protruded outside ({w}x{h} {c:?}): cd={cd}"
                );
            }
            x += 2.0;
        }
        y += 2.0;
    }
    assert!(min_sdf < 0.0, "ripple quad vanished for ({w}x{h}): {q:?}");

    let (mid_x, mid_y, eps) = (q.x + q.width * 0.5, q.y + q.height * 0.5, 0.01_f32);
    for s in [0.15_f32, 0.35, 0.65, 0.85] {
        let sy = q.y + q.height * s;
        let sx = q.x + q.width * s;
        assert!(
            (gpui_quad_sdf(mid_x - eps, sy, q) - gpui_quad_sdf(mid_x + eps, sy, q)).abs() < 0.05
        );
        assert!(
            (gpui_quad_sdf(sx, mid_y - eps, q) - gpui_quad_sdf(sx, mid_y + eps, q)).abs() < 0.05
        );
    }
}

#[test]
fn fallback_sdf_quad_respects_uniform_asymmetric_and_2px_corner_clicks() {
    let asym_tab = CornerRadii {
        top_left: 16.0,
        top_right: 16.0,
        bottom_right: 2.0,
        bottom_left: 2.0,
    };
    let asym_zero = CornerRadii {
        top_left: 12.0,
        top_right: 12.0,
        bottom_right: 0.0,
        bottom_left: 0.0,
    };
    let cases: [(f32, f32, CornerRadii, f32, f32); 8] = [
        (360.0, 64.0, CornerRadii::uniform(16.0), 2.0, 2.0),
        (320.0, 56.0, CornerRadii::uniform(28.0), 4.0, 28.0),
        (320.0, 56.0, CornerRadii::uniform(12.0), 160.0, 28.0),
        (180.0, 180.0, CornerRadii::uniform(24.0), 90.0, 90.0),
        (200.0, 80.0, CornerRadii::uniform(0.0), 5.0, 5.0),
        (360.0, 64.0, asym_tab, 2.0, 2.0),
        (360.0, 64.0, asym_tab, 358.0, 62.0),
        (240.0, 40.0, asym_zero, 2.0, 2.0),
    ];

    for (w, h, rc, ox, oy) in cases {
        let max_r = max_distance_to_rounded_rect(w, h, rc, ox, oy).max(12.0);
        for step in 0..=10 {
            let t = step as f32 / 10.0;
            let rr = max_r * (0.12 + 0.88 * (1.0 - (1.0 - t).powi(3)));
            let Some(q) = compute_ripple_quad(w, h, rc, ox, oy, rr) else {
                panic!("expected valid ripple quad for ({w}x{h} {rc:?} @ {ox},{oy} t={t})");
            };
            assert_quad_inside_and_continuous(q, w, h, rc);
        }
    }
}

#[test]
fn true_circle_quad_and_asymmetric_full_coverage_are_exact() {
    let asym = CornerRadii {
        top_left: 16.0,
        top_right: 16.0,
        bottom_right: 2.0,
        bottom_left: 2.0,
    };
    let circle = compute_circle_quad(2.0, 2.0, 40.0);
    assert_eq!(
        circle,
        Some(RippleQuad {
            x: -38.0,
            y: -38.0,
            width: 80.0,
            height: 80.0,
            top_left: 40.0,
            top_right: 40.0,
            bottom_right: 40.0,
            bottom_left: 40.0,
        })
    );
    let max_r = max_distance_to_rounded_rect(360.0, 64.0, asym, 2.0, 2.0);
    let dist_to_br_arc = (358.0 - 2.0_f32).hypot(62.0 - 2.0) + 2.0;
    assert!((max_r - dist_to_br_arc).abs() < 0.01);

    let inset = asym.inset(0.5);
    assert_eq!(inset.top_left, 15.5);
    assert_eq!(inset.bottom_right, 1.5);

    let full = compute_ripple_quad(360.0, 64.0, asym, 2.0, 2.0, max_r + 1.0);
    assert_eq!(
        full,
        Some(RippleQuad {
            x: 0.0,
            y: 0.0,
            width: 360.0,
            height: 64.0,
            top_left: 16.0,
            top_right: 16.0,
            bottom_right: 2.0,
            bottom_left: 2.0,
        })
    );
}

#[test]
fn concentric_spotlight_sdf_rings_stay_strictly_inside_rounded_and_pill_containers() {
    use crate::feedback_effects::{SPOTLIGHT_RING_COUNT, compute_spotlight_rings};

    let cases = [
        (240.0_f32, 96.0_f32, CornerRadii::uniform(14.0), 12.0, 10.0),
        (160.0, 34.0, CornerRadii::uniform(999.0), 148.0, 17.0),
        (560.0, 110.0, CornerRadii::uniform(14.0), 280.0, 55.0),
        (
            260.0,
            56.0,
            CornerRadii {
                top_left: 14.0,
                top_right: 14.0,
                bottom_right: 4.0,
                bottom_left: 4.0,
            },
            4.0,
            50.0,
        ),
    ];
    for (w, h, rc, cx, cy) in cases {
        let rings = compute_spotlight_rings(w, h, rc, cx, cy, 136.0, 0.18);
        assert_eq!(rings.len(), SPOTLIGHT_RING_COUNT);
        for ring in &rings {
            assert_quad_inside_and_continuous(ring.quad, w, h, rc);
        }
        for pair in rings.windows(2) {
            let (outer, inner) = (pair[0].quad, pair[1].quad);
            assert!(inner.width <= outer.width + 1e-4 && inner.height <= outer.height + 1e-4);
            assert!(inner.x >= outer.x - 1e-4 && inner.y >= outer.y - 1e-4);
            assert!(inner.x + inner.width <= outer.x + outer.width + 1e-4);
            assert!(inner.y + inner.height <= outer.y + outer.height + 1e-4);
        }
    }
}

#[test]
fn spotlight_rings_and_rim_highlights_stay_contained_and_attenuate_by_edge_distance() {
    use crate::feedback_effects::{
        SPOTLIGHT_RING_COUNT, SpotlightState, compute_rim_highlights, compute_spotlight_rings,
    };
    use gpui_kit::{Bounds, point, px, size};

    let radii = CornerRadii::uniform(14.0);
    for peak in [0.18_f32, 0.20] {
        let rings = compute_spotlight_rings(240.0, 96.0, radii, 32.0, 12.0, 136.0, peak);
        assert_eq!(rings.len(), SPOTLIGHT_RING_COUNT);
        let mut composite = 0.0_f32;
        for ring in &rings {
            assert_quad_inside_and_continuous(ring.quad, 240.0, 96.0, radii);
            assert!(ring.alpha > 0.0 && ring.alpha <= 0.015);
            let next = 1.0 - (1.0 - composite) * (1.0 - ring.alpha);
            assert!(next > composite && next - composite <= 0.015);
            composite = next;
        }
        assert!((composite - peak).abs() < 1e-4);
    }
    let clamped = compute_spotlight_rings(240.0, 96.0, radii, 120.0, 48.0, 136.0, 0.90);
    let clamped_peak = 1.0 - clamped.iter().fold(1.0_f32, |acc, r| acc * (1.0 - r.alpha));
    assert!((clamped_peak - 0.45).abs() < 1e-4);

    let open = compute_spotlight_rings(560.0, 320.0, radii, 280.0, 160.0, 136.0, 0.18);
    let sample_alpha = |dx: f32| -> f32 {
        1.0 - open.iter().fold(1.0_f32, |acc, r| {
            if gpui_quad_sdf(280.0 + dx, 160.0, r.quad) <= 0.0 {
                acc * (1.0 - r.alpha)
            } else {
                acc
            }
        })
    };
    let radial: Vec<f32> = [0.0_f32, 24.0, 56.0, 96.0, 130.0, 145.0]
        .into_iter()
        .map(sample_alpha)
        .collect();
    assert!((radial[0] - 0.18).abs() < 1e-4 && radial[5] == 0.0);
    assert!(radial.windows(2).all(|w| w[0] > w[1]));
    let mid_expected =
        0.18 * ((-2.6_f32 * 0.25).exp() - (-2.6_f32).exp()) / (1.0 - (-2.6_f32).exp());
    assert!((sample_alpha(68.0) - mid_expected).abs() <= 0.18 / SPOTLIGHT_RING_COUNT as f32 + 1e-4);
    assert!(compute_spotlight_rings(f32::NAN, 96.0, radii, 10.0, 10.0, 136.0, 0.2).is_empty());

    let rims = compute_rim_highlights(240.0, 96.0, radii, 48.0, 4.0, 136.0, 0.55);
    assert!(!rims.is_empty());
    let top = rims.iter().find(|r| r.y == 0.0 && r.height == 1.0);
    let bottom = rims
        .iter()
        .find(|r| (r.y - 95.0).abs() < 0.01 && r.height == 1.0);
    assert!(top.is_some());
    if let (Some(t), Some(b)) = (top, bottom) {
        assert!(t.alpha > b.alpha);
    }
    for rim in &rims {
        if rim.height == 1.0 {
            assert!(rim.x >= 14.0 - 1e-4 && rim.x + rim.width <= 226.0 + 1e-4);
        } else {
            assert!(rim.y >= 14.0 - 1e-4 && rim.y + rim.height <= 82.0 + 1e-4);
        }
    }

    let mut st = SpotlightState {
        bounds: Some(Bounds::new(
            point(px(10.0), px(20.0)),
            size(px(200.0), px(80.0)),
        )),
        ..Default::default()
    };
    assert!(st.update_cursor(point(px(50.0), px(50.0))));
    assert!(!st.update_cursor(point(px(50.4), px(50.3))));
    assert!(st.update_cursor(point(px(51.0), px(50.0))));
    assert!(st.set_hovered(false));
    assert!(!st.hovered && st.cursor_local.is_none());
}

#[test]
fn press_spring_and_ink_reveal_settle_cleanly_for_zero_idle_cpu() {
    use std::time::{Duration, Instant};

    use crate::feedback_effects::{InkRevealState, PressSpringStore, compute_ink_underline_quad};
    use norel_design::spec::SpringSpec;

    let t0 = Instant::now();
    let spec = SpringSpec::new(240, 0.80, 0.002);
    let mut press = PressSpringStore::new(t0);
    assert!(press.set_target(1.0, t0));
    let mut now = t0;
    let mut pressed_done = false;
    for _ in 0..120 {
        now += Duration::from_millis(16);
        if press.step(spec, now).1 {
            pressed_done = true;
            break;
        }
    }
    assert!(pressed_done && (press.spring.position - 1.0).abs() < 1e-5);
    assert!(press.set_target(0.0, now));
    let mut released_done = false;
    for _ in 0..120 {
        now += Duration::from_millis(16);
        if press.step(spec, now).1 {
            released_done = true;
            break;
        }
    }
    assert!(released_done && press.spring.position == 0.0 && press.spring.velocity == 0.0);

    let mut ink = InkRevealState::new(t0);
    assert!(ink.set_state(true, false, t0));
    let mut ink_now = t0 + Duration::from_millis(48);
    let (mid, _, done_mid) = ink.step(ink_now, false);
    assert!(mid > 0.0 && mid < 1.0 && !done_mid);
    let mut ink_settled = false;
    let mut end = 0.0;
    for _ in 0..20 {
        ink_now += Duration::from_millis(16);
        let (eased, _, done) = ink.step(ink_now, false);
        end = eased;
        if done {
            ink_settled = true;
            break;
        }
    }
    assert!(ink_settled && (end - 1.0).abs() < 1e-5);
    assert!(ink.set_state(false, false, ink_now));
    let (instant_end, _, instant_done) = ink.step(ink_now, true);
    assert!(instant_done && instant_end == 0.0);
    let q_start = compute_ink_underline_quad(200.0, 40.0, CornerRadii::uniform(4.0), 0.01, false);
    let q_full = compute_ink_underline_quad(200.0, 40.0, CornerRadii::uniform(4.0), 1.0, true);
    if let (Some((qs, _)), Some((qf, af))) = (q_start, q_full) {
        assert!(qf.width > qs.width * 2.5);
        assert!(af > 0.9);
    } else {
        panic!("expected valid ink underline quads");
    }
}

#[test]
fn ripple_store_caps_active_ripples_and_prunes_expired() {
    use std::time::{Duration, Instant};

    let mut store = RippleStore::default();
    let t0 = Instant::now();
    for ix in 0..8 {
        store.push_ripple(
            ix as f32 * 10.0,
            12.0,
            t0 + Duration::from_millis(ix * 20),
            300,
        );
    }
    assert_eq!(store.ripples.len(), MAX_ACTIVE_RIPPLES);
    store.prune_expired(t0 + Duration::from_millis(500));
    assert!(store.ripples.is_empty());
}

#[test]
fn signature_and_ripple_precedence_match_contract() {
    use crate::feedback::{resolve_interaction_signature, resolve_ripple_enabled};
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignPreset, SeedColor};
    use norel_design::spec::{InteractionSignature, NorelScope, ThemeMode};

    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let p_fb = &DesignPreset::precision(ThemeMode::Dark).feedback;
    let t_fb = &DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo).feedback;
    let pa_fb = &DesignPreset::paper(ThemeMode::Light).feedback;
    let a_fb = &DesignPreset::atmosphere(ThemeMode::Dark, win11).feedback;
    let tac_fb = &DesignPreset::tactile(ThemeMode::Light).feedback;
    let sw_fb = &DesignPreset::swiss(ThemeMode::Light).feedback;

    for (fb, want) in [
        (p_fb, InteractionSignature::MechanicalCrisp),
        (t_fb, InteractionSignature::ElasticRipple),
        (pa_fb, InteractionSignature::InkCrossFade),
        (a_fb, InteractionSignature::SpecularSpotlight),
        (tac_fb, InteractionSignature::PhysicalDetent),
        (sw_fb, InteractionSignature::HardOffsetPress),
    ] {
        assert_eq!(resolve_interaction_signature(None, None, None, fb), want);
    }

    let scope_spot =
        NorelScope::new().with_interaction_signature(InteractionSignature::SpecularSpotlight);
    let scope_rip = NorelScope::new().with_ripple(true);
    let scope_no_rip = NorelScope::new().with_ripple(false);
    assert_eq!(
        resolve_interaction_signature(
            Some(InteractionSignature::InkCrossFade),
            Some(true),
            Some(&scope_spot),
            t_fb
        ),
        InteractionSignature::InkCrossFade
    );
    assert_eq!(
        resolve_interaction_signature(None, Some(true), Some(&scope_spot), p_fb),
        InteractionSignature::ElasticRipple
    );
    assert_eq!(
        resolve_interaction_signature(None, Some(false), None, t_fb),
        InteractionSignature::MechanicalCrisp
    );
    assert_eq!(
        resolve_interaction_signature(None, Some(false), None, a_fb),
        InteractionSignature::SpecularSpotlight
    );
    assert_eq!(
        resolve_interaction_signature(None, None, Some(&scope_spot), p_fb),
        InteractionSignature::SpecularSpotlight
    );
    assert_eq!(
        resolve_interaction_signature(None, None, Some(&scope_rip), p_fb),
        InteractionSignature::ElasticRipple
    );
    assert_eq!(
        resolve_interaction_signature(None, None, Some(&scope_no_rip), t_fb),
        InteractionSignature::MechanicalCrisp
    );
    assert_eq!(
        resolve_interaction_signature(None, Some(false), None, tac_fb),
        InteractionSignature::PhysicalDetent
    );
    assert_eq!(
        resolve_interaction_signature(None, Some(false), None, sw_fb),
        InteractionSignature::HardOffsetPress
    );
    assert!(resolve_ripple_enabled(None, Some(&scope_rip), p_fb));
    assert!(!resolve_ripple_enabled(Some(false), Some(&scope_rip), t_fb));
}
