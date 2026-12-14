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

#[test]
fn feedback_theme_snapshot_copies_exact_tokens_for_all_presets_and_modes() {
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignConfig, DesignPreset, PresetId};
    use norel_design::spec::ThemeMode;

    fn assert_copy<T: Copy>(_: T) {}

    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    for pid in PresetId::ALL {
        for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
            let mut cfg = DesignConfig::for_preset(pid);
            cfg.mode = mode;
            let preset = DesignPreset::resolve(cfg, win11);
            let snap = FeedbackThemeSnapshot::from_preset(&preset);
            assert_copy(snap);
            assert_eq!(snap.feedback, preset.feedback);
            assert_eq!(snap.primary, preset.style.colors.primary);
            assert_eq!(snap.outline, preset.style.colors.outline);
            assert_eq!(snap.on_surface, preset.style.colors.on_surface);
            assert_eq!(snap.specular_rim_color, preset.style.specular_rim_color);
            assert_eq!(snap.is_dark, preset.style.mode.is_dark());
            assert_eq!(snap.spring_control, preset.motion.spring_control);
        }
    }
}

#[test]
fn feedback_theme_snapshot_resolves_local_palette_polarity_and_rim_without_mutating_global_feedback()
 {
    use norel_design::pal::{BackdropCapability, PlatformCapabilities};
    use norel_design::preset::DesignPreset;
    use norel_design::spec::ThemeMode;

    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let light_host = DesignPreset::precision(ThemeMode::Light);
    let prec_dark = DesignPreset::precision(ThemeMode::Dark);
    let atmo_dark = DesignPreset::atmosphere(ThemeMode::Dark, win11);

    // Absent / non-mutating scopes borrow without cloning.
    let radius_only = NorelScope::new().with_radius(10.0);
    assert!(resolve_scoped_design(&light_host, BackdropCapability::Opaque, None).is_borrowed());
    assert!(
        resolve_scoped_design(&light_host, BackdropCapability::Opaque, Some(&radius_only))
            .is_borrowed()
    );

    // Light host + Dark mode scope resolves dark palette, polarity, rim, and detent/spotlight tints.
    let dark_scope = NorelScope::new().with_mode(ThemeMode::Dark);
    let expected_dark_scoped = dark_scope.apply_to_preset(&light_host);
    let dark_snap =
        FeedbackThemeSnapshot::resolve(&light_host, BackdropCapability::Opaque, Some(&dark_scope));
    assert!(dark_snap.is_dark);
    assert_eq!(dark_snap.primary, prec_dark.style.colors.primary);
    assert_eq!(dark_snap.outline, prec_dark.style.colors.outline);
    assert_eq!(dark_snap.on_surface, prec_dark.style.colors.on_surface);
    assert_eq!(
        dark_snap.specular_rim_color,
        expected_dark_scoped.style.specular_rim_color
    );
    assert_eq!(dark_snap.feedback, light_host.feedback);

    let light_snap = FeedbackThemeSnapshot::from_preset(&light_host);
    let light_colors = resolve_press_colors(&light_snap, None, None, None);
    let dark_colors = resolve_press_colors(&dark_snap, Some(&dark_scope), None, None);
    assert!((light_colors.detent_shadow.a - 0.22).abs() < 1e-4);
    assert!((dark_colors.detent_shadow.a - 0.45).abs() < 1e-4);
    assert_eq!(
        dark_colors.outline,
        rgba_to_hsla(prec_dark.style.colors.outline)
    );
    assert_ne!(dark_colors.outline, light_colors.outline);
    assert_eq!(
        dark_colors.spotlight_glow,
        rgba_to_hsla(
            prec_dark
                .style
                .colors
                .primary
                .blend(expected_dark_scoped.style.specular_rim_color, 0.72)
        )
    );

    // Full cross-preset scope updates local palette/rim while keeping raw global feedback intact.
    let atmo_scope = NorelScope::from_preset(&atmo_dark);
    let expected_atmo = atmo_scope.apply_to_preset(&light_host);
    let atmo_snap =
        FeedbackThemeSnapshot::resolve(&light_host, BackdropCapability::Mica, Some(&atmo_scope));
    assert!(atmo_snap.is_dark);
    assert_eq!(atmo_snap.primary, atmo_dark.style.colors.primary);
    assert_eq!(atmo_snap.outline, atmo_dark.style.colors.outline);
    assert_eq!(atmo_snap.on_surface, atmo_dark.style.colors.on_surface);
    assert_eq!(
        atmo_snap.specular_rim_color,
        expected_atmo.style.specular_rim_color
    );
    assert_eq!(atmo_snap.feedback, light_host.feedback);

    // Instance accent/ripple/spotlight overrides still win over local scope tokens.
    let custom_accent = RgbaColor::from_hex(0x00F9_7316);
    let accented_scope = dark_scope.with_accent(custom_accent);
    let custom_ripple = rgba_to_hsla(RgbaColor::from_hex(0x06_B6_D4));
    let custom_spot = rgba_to_hsla(RgbaColor::from_hex(0xEC_48_99));
    let override_colors = resolve_press_colors(
        &dark_snap,
        Some(&accented_scope),
        Some(custom_ripple),
        Some(custom_spot),
    );
    assert_eq!(override_colors.effect_tint, custom_ripple);
    assert_eq!(override_colors.spotlight_glow, custom_spot);
}

#[test]
fn signature_and_ripple_precedence_uses_raw_global_feedback_under_scoped_overrides() {
    use InteractionSignature as S;
    use norel_design::pal::BackdropCapability;
    use norel_design::preset::{DesignPreset, SeedColor};
    use norel_design::spec::ThemeMode;

    let paper_light = DesignPreset::paper(ThemeMode::Light);
    let scope_ripple = NorelScope::new()
        .with_mode(ThemeMode::Dark)
        .with_interaction_signature(S::ElasticRipple);
    let snap = FeedbackThemeSnapshot::resolve(
        &paper_light,
        BackdropCapability::Opaque,
        Some(&scope_ripple),
    );

    // Raw global feedback must be preserved (Paper = InkCrossFade, ripple_enabled = false).
    assert_eq!(snap.feedback, paper_light.feedback);
    assert!(snap.is_dark);

    // Scope overrides preset, instance.ripple(false) falls back to RAW Paper InkCrossFade
    // (not MechanicalCrisp!), and instance.signature beats everything.
    assert_eq!(
        resolve_interaction_signature(None, None, Some(&scope_ripple), &snap.feedback),
        S::ElasticRipple
    );
    assert_eq!(
        resolve_interaction_signature(None, Some(false), Some(&scope_ripple), &snap.feedback),
        S::InkCrossFade
    );
    assert_eq!(
        resolve_interaction_signature(
            Some(S::PhysicalDetent),
            Some(false),
            Some(&scope_ripple),
            &snap.feedback,
        ),
        S::PhysicalDetent
    );

    // Ripple enablement obeys instance > scope > raw preset.
    let scope_enable_rip = NorelScope::new().with_ripple(true);
    assert!(!resolve_ripple_enabled(None, None, &snap.feedback));
    assert!(resolve_ripple_enabled(
        None,
        Some(&scope_enable_rip),
        &snap.feedback
    ));
    assert!(!resolve_ripple_enabled(
        Some(false),
        Some(&scope_enable_rip),
        &snap.feedback
    ));

    let tonal_light = DesignPreset::tonal(ThemeMode::Light, SeedColor::Indigo);
    let scope_disable_rip = NorelScope::new()
        .with_mode(ThemeMode::Oled)
        .with_ripple(false);
    let tonal_snap = FeedbackThemeSnapshot::resolve(
        &tonal_light,
        BackdropCapability::Opaque,
        Some(&scope_disable_rip),
    );
    assert_eq!(tonal_snap.feedback, tonal_light.feedback);
    assert!(!resolve_ripple_enabled(
        None,
        Some(&scope_disable_rip),
        &tonal_snap.feedback
    ));
    assert!(resolve_ripple_enabled(
        Some(true),
        Some(&scope_disable_rip),
        &tonal_snap.feedback
    ));
    assert_eq!(
        resolve_interaction_signature(None, None, Some(&scope_disable_rip), &tonal_snap.feedback),
        S::MechanicalCrisp
    );
    assert_eq!(
        resolve_interaction_signature(
            None,
            Some(true),
            Some(&scope_disable_rip),
            &tonal_snap.feedback
        ),
        S::ElasticRipple
    );
}

#[test]
fn disabled_press_feedback_skips_group_name_and_theme_resolution_while_keeping_layer_props() {
    let mut theme_loads = 0usize;
    let id = ElementId::from("static-card");
    let skipped = prepare_press_feedback(false, &id, || {
        theme_loads += 1;
        123_u8
    });
    assert!(skipped.is_none());
    assert_eq!(
        theme_loads, 0,
        "disabled press_feedback must not resolve theme or build a group name"
    );

    let active = prepare_press_feedback(true, &id, || {
        theme_loads += 1;
        123_u8
    });
    assert_eq!(theme_loads, 1);
    let Some((grp, val)) = active else {
        panic!("enabled press_feedback must produce group name and theme");
    };
    assert_eq!(val, 123);
    assert!(grp.starts_with("norel-fb-"));

    // Preserves callbacks, a11y, and Styled refinement when press_feedback is disabled.
    let layer = NorelFeedbackLayer::new("disabled-action")
        .press_feedback(false)
        .a11y_disabled(true)
        .on_click(|_, _, _| {})
        .on_key_down(|_, _, _| {})
        .rounded(px(8.0));
    assert!(!layer.press_feedback);
    assert!(layer.p.a11y_disabled);
    assert!(layer.p.on_click.is_some());
    assert!(layer.p.on_key_down.is_some());
    assert!(layer.p.style.corner_radii.top_left.is_some());
}
