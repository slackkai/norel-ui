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

#[test]
fn scoped_mode_and_color_overrides_resolve_dark_and_oled_tracks_and_labels_on_light_host() {
    use norel_design::color::RgbaColor;
    use norel_design::pal::BackdropCapability;
    use norel_design::preset::DesignPreset;
    use norel_design::spec::{CardStyle, SurfacePolicy, ThemeMode};

    use crate::progress_render::resolve_progress_theme;
    use crate::scope::resolve_scoped_design;
    use crate::theme_bridge::rgba_to_hsla;

    let light_host = DesignPreset::precision(ThemeMode::Light);
    let light_theme = resolve_progress_theme(&light_host.style, None, NorelProgressTone::Primary);

    // Absent or geometry/accent-only scopes borrow global DesignPreset without cloning.
    let custom_accent = RgbaColor::from_hex(0x22_C5_5E);
    let accent_radius_scope = NorelScope::new()
        .with_accent(custom_accent)
        .with_radius(4.0);
    for scope in [None, Some(&accent_radius_scope)] {
        let resolved = resolve_scoped_design(&light_host, BackdropCapability::Opaque, scope);
        assert!(resolved.is_borrowed());
    }
    let accent_theme = resolve_progress_theme(
        &light_host.style,
        Some(&accent_radius_scope),
        NorelProgressTone::Primary,
    );
    assert_eq!(accent_theme.fill_color, rgba_to_hsla(custom_accent));
    assert_eq!(accent_theme.radius_override, Some(4.0));

    // Light host + Dark / OLED local scope must resolve dark/OLED tracks, labels, and values.
    for mode in [ThemeMode::Dark, ThemeMode::Oled] {
        let scope = NorelScope::new().with_mode(mode);
        let resolved = resolve_scoped_design(&light_host, BackdropCapability::Opaque, Some(&scope));
        let theme = resolve_progress_theme(
            &resolved.preset().style,
            Some(&scope),
            NorelProgressTone::Primary,
        );
        let expected_preset = DesignPreset::precision(mode);
        let expected =
            resolve_progress_theme(&expected_preset.style, None, NorelProgressTone::Primary);

        assert_eq!(theme, expected);
        assert_ne!(theme.label_color, light_theme.label_color);
        assert_ne!(theme.linear_track_bg, light_theme.linear_track_bg);
        assert_ne!(theme.circular_track_color, light_theme.circular_track_color);
        assert!(
            theme.label_color.l > 0.7,
            "{mode:?} label must stay legible on dark surface, got l={}",
            theme.label_color.l
        );
        assert!(
            theme.linear_track_bg.l < 0.35,
            "{mode:?} track must stay dark instead of white, got l={}",
            theme.linear_track_bg.l
        );
    }

    // Explicit colors + card_style / surface_policy overrides also project cleanly.
    let swiss_dark = DesignPreset::swiss(ThemeMode::Dark);
    let swiss_scope = NorelScope::new()
        .with_colors(swiss_dark.style.colors)
        .with_card_style(CardStyle::HardOffsetCard);
    let swiss_resolved =
        resolve_scoped_design(&light_host, BackdropCapability::Opaque, Some(&swiss_scope));
    let swiss_theme = resolve_progress_theme(
        &swiss_resolved.preset().style,
        Some(&swiss_scope),
        NorelProgressTone::Success,
    );
    assert_eq!(swiss_theme.card_style, CardStyle::HardOffsetCard);
    assert!(swiss_theme.ring_butt_cap);
    assert_eq!(
        swiss_theme.fill_color,
        rgba_to_hsla(swiss_dark.style.colors.success)
    );
    assert_eq!(
        swiss_theme.linear_track_bg,
        rgba_to_hsla(swiss_dark.style.colors.surfaces.surface)
    );
    assert_eq!(
        swiss_theme.linear_track_border,
        Some((2.0, rgba_to_hsla(swiss_dark.style.colors.outline)))
    );

    let tonal_policy = NorelScope::new().with_surface_policy(SurfacePolicy::TonalElevation);
    let tonal_resolved =
        resolve_scoped_design(&light_host, BackdropCapability::Opaque, Some(&tonal_policy));
    let tonal_theme = resolve_progress_theme(
        &tonal_resolved.preset().style,
        Some(&tonal_policy),
        NorelProgressTone::Neutral,
    );
    assert_eq!(tonal_theme.card_style, CardStyle::BorderlessTonal);
    assert_eq!(tonal_theme.linear_track_border, None);
}

#[test]
fn value_readout_and_mono_font_are_lazily_resolved_only_when_shown() {
    let mut font_loads = 0usize;
    let hidden_det = resolve_progress_value_readout(false, 0.64, false, || {
        font_loads += 1;
        SharedString::from("Consolas")
    });
    let hidden_indet = resolve_progress_value_readout(false, 0.0, true, || {
        font_loads += 1;
        SharedString::from("Consolas")
    });
    assert!(hidden_det.is_none());
    assert!(hidden_indet.is_none());
    assert_eq!(
        font_loads, 0,
        "mono font must not be fetched when show_value is false"
    );

    let shown_det = resolve_progress_value_readout(true, 0.644, false, || {
        font_loads += 1;
        SharedString::from("Consolas")
    });
    assert_eq!(font_loads, 1);
    assert_eq!(
        shown_det,
        Some(ProgressValueReadout {
            text: SharedString::from("64%"),
            mono_font: SharedString::from("Consolas"),
        })
    );

    let shown_indet = resolve_progress_value_readout(true, 0.644, true, || {
        font_loads += 1;
        SharedString::from("JetBrains Mono")
    });
    assert_eq!(font_loads, 2);
    assert_eq!(
        shown_indet,
        Some(ProgressValueReadout {
            text: SharedString::from("..."),
            mono_font: SharedString::from("JetBrains Mono"),
        })
    );

    assert_eq!(format_progress_value(0.0, false).as_ref(), "0%");
    assert_eq!(format_progress_value(1.0, false).as_ref(), "100%");
    assert_eq!(format_progress_value(1.5, false).as_ref(), "100%");
    assert_eq!(format_progress_value(f32::NAN, false).as_ref(), "0%");
}

#[test]
fn long_progress_labels_truncate_without_squeezing_value_readout() {
    use gpui_kit::{Length, Overflow, TextOverflow, WhiteSpace, px, relative};
    use norel_design::preset::DesignPreset;
    use norel_design::spec::ThemeMode;

    use crate::progress_render::{
        build_circular_meta_label, build_linear_header_label, resolve_progress_theme,
    };

    let preset = DesignPreset::precision(ThemeMode::Dark);
    let theme = resolve_progress_theme(&preset.style, None, NorelProgressTone::Primary);
    let long = SharedString::from("超长下载任务名称 LongUnbrokenProgressLabelForEllipsisCheck");

    let mut linear_label = build_linear_header_label(Some(long.clone()), &theme);
    let ls = linear_label.style();
    assert_eq!(ls.flex_grow, Some(1.0));
    assert_eq!(ls.flex_shrink, Some(1.0));
    assert_eq!(ls.min_size.width, Some(Length::Definite(px(0.0).into())));
    assert_eq!(ls.overflow.x, Some(Overflow::Hidden));
    assert_eq!(ls.overflow.y, Some(Overflow::Hidden));
    assert_eq!(ls.text.white_space, Some(WhiteSpace::Nowrap));
    assert!(matches!(
        ls.text.text_overflow,
        Some(TextOverflow::Truncate(_))
    ));

    let mut circular_label = build_circular_meta_label(long, &theme);
    let cs = circular_label.style();
    assert_eq!(cs.min_size.width, Some(Length::Definite(px(0.0).into())));
    assert_eq!(cs.max_size.width, Some(Length::Definite(relative(1.0))));
    assert_eq!(cs.flex_grow, None);
    assert_eq!(cs.overflow.x, Some(Overflow::Hidden));
    assert_eq!(cs.overflow.y, Some(Overflow::Hidden));
    assert_eq!(cs.text.white_space, Some(WhiteSpace::Nowrap));
    assert!(matches!(
        cs.text.text_overflow,
        Some(TextOverflow::Truncate(_))
    ));
}
