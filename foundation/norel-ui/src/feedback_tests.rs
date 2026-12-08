//! Unit tests for [`crate::feedback`] geometry and interaction resolution.

use super::*;

#[test]
fn style_corner_radii_fallback_and_border_inset_math_match_contract() {
    let (rem, st) = (px(16.0), StyleRefinement::default);
    let all = |r: f32| Some(Corners::all(px(r)));
    let res = |e, s, sc| resolve_feedback_geometry(e, &s, sc, rem);
    assert!(extract_style_corner_radii(&st(), rem).is_none());

    let g = res(None, st().rounded(px(10.0)).border_2(), None);
    assert!(g.outer_corners == all(10.0) && g.inner_corners == all(8.0));
    assert!(g.inner_radii == CornerRadii::uniform(8.0) && g.has_resting_border);

    let asym = st()
        .rounded_tl(px(12.0))
        .rounded_tr(px(12.0))
        .rounded_br(px(1.0))
        .border_b_1();
    let ag = res(None, asym, None);
    assert!(ag.has_resting_border);
    assert_eq!(
        ag.inner_radii,
        CornerRadii {
            top_left: 12.0,
            top_right: 12.0,
            bottom_right: 0.0,
            bottom_left: 0.0
        }
    );

    let sc20 = NorelScope::new().with_radius(20.0);
    let exp = res(all(6.0), st().rounded(px(14.0)).border_0(), Some(&sc20));
    assert!(exp.outer_corners == all(6.0) && exp.inner_corners == all(6.0));
    assert!(!exp.has_resting_border);

    let sc4 = NorelScope::new().with_radius(4.0);
    let sc = res(None, st().border_1(), Some(&sc4));
    assert!(sc.outer_corners == all(4.0) && sc.inner_corners == all(3.0));
    assert!(sc.has_resting_border);
}
