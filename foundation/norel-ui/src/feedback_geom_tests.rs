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
