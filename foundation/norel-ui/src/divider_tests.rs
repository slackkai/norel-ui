//! Unit tests for [`crate::divider`] dash tiling, sanitization, and scoped visual resolution.

use norel_design::pal::PlatformCapabilities;
use norel_design::preset::DesignPreset;
use norel_design::spec::ThemeMode;

use super::*;

#[test]
fn dash_segments_tile_cleanly_and_clip_tail_without_overflow() {
    assert!(compute_dash_segments(0.0, DASH_LENGTH_PX, DASH_GAP_PX).is_empty());
    assert!(compute_dash_segments(f32::NAN, DASH_LENGTH_PX, DASH_GAP_PX).is_empty());

    let segs = compute_dash_segments(24.0, 6.0, 4.0);
    assert_eq!(segs, vec![(0.0, 6.0), (10.0, 6.0), (20.0, 4.0)]);
    for &(offset, len) in &segs {
        assert!(offset >= 0.0 && offset + len <= 24.0 + 1e-4);
    }
}

#[test]
fn divider_defaults_and_builders_match_contract() {
    assert_eq!(default_divider_thickness(CardStyle::HairlineBox), 1.0);
    assert_eq!(default_divider_thickness(CardStyle::BeveledChassis), 1.0);
    assert_eq!(default_divider_thickness(CardStyle::HardOffsetCard), 2.0);

    let d = NorelDivider::horizontal()
        .dashed()
        .label("Section")
        .thickness(2.0);
    assert_eq!(d.orientation, DividerOrientation::Horizontal);
    assert_eq!(d.divider_style, DividerStyle::Dashed);
    assert_eq!(d.label.as_deref(), Some("Section"));
    assert_eq!(d.thickness_px, Some(2.0));

    let v = NorelDivider::vertical().dashed();
    assert_eq!(v.orientation, DividerOrientation::Vertical);
    assert_eq!(v.divider_style, DividerStyle::Dashed);
}

#[test]
fn divider_sanitizes_blank_labels_and_invalid_thickness() {
    assert!(effective_divider_label(None).is_none());
    assert!(effective_divider_label(Some(SharedString::from(""))).is_none());
    assert!(effective_divider_label(Some(SharedString::from("   \t\n "))).is_none());
    assert_eq!(
        effective_divider_label(Some(SharedString::from("Section"))).as_deref(),
        Some("Section")
    );

    assert_eq!(sanitize_thickness(0.25), Some(1.0));
    assert_eq!(sanitize_thickness(-4.0), Some(1.0));
    assert_eq!(sanitize_thickness(3.5), Some(3.5));
    assert_eq!(sanitize_thickness(f32::NAN), None);
    assert_eq!(sanitize_thickness(f32::INFINITY), None);
    assert_eq!(
        NorelDivider::horizontal()
            .thickness(f32::INFINITY)
            .thickness_px,
        None
    );
}

#[test]
fn divider_visual_resolves_presets_and_scoped_divergence() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let atmo = DesignPreset::atmosphere(ThemeMode::Dark, win11);
    let swiss = DesignPreset::swiss(ThemeMode::Light);
    let paper = DesignPreset::paper(ThemeMode::Light);

    let swiss_vis = resolve_divider_visual(&swiss.style, None, None, BackdropCapability::Opaque);
    assert_eq!(swiss_vis.thickness, 2.0);
    assert!(swiss_vis.label_bold);
    assert_eq!(
        swiss_vis.line_color,
        rgba_to_hsla(swiss.style.colors.outline)
    );
    assert_eq!(
        swiss_vis.label_color,
        rgba_to_hsla(swiss.style.colors.on_surface)
    );

    let paper_vis = resolve_divider_visual(&paper.style, None, None, BackdropCapability::Opaque);
    assert!(paper_vis.use_serif_headings);
    assert!(!paper_vis.label_bold);
    assert_eq!(paper_vis.thickness, 1.0);

    let atmo_vis = resolve_divider_visual(&atmo.style, None, None, BackdropCapability::Mica);
    assert!(atmo_vis.line_color.a < 1.0);

    let scoped_paper = NorelScope::from_preset(&paper);
    let resolved =
        crate::scope::resolve_scoped_design(&atmo, BackdropCapability::Mica, Some(&scoped_paper));
    let scoped_vis = resolve_divider_visual(
        &resolved.preset().style,
        Some(&scoped_paper),
        None,
        resolved.backdrop(),
    );
    assert!(scoped_vis.use_serif_headings);
    assert_eq!(
        scoped_vis.line_color,
        color_with_alpha(paper.style.colors.outline_variant, 1.0)
    );
    assert_eq!(
        scoped_vis.label_color,
        rgba_to_hsla(paper.style.colors.on_surface_muted)
    );
}
