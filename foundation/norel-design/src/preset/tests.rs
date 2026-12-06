//! WCAG contrast, 8-dimension preset differentiation, and config round-trip tests.

use super::*;
use crate::spec::{NavStyle, NorelScope, SurfaceLevel, SurfacePolicy};

#[test]
fn all_presets_seeds_and_modes_satisfy_wcag_contrast_gates() {
    let caps = PlatformCapabilities::detect_baseline();
    let modes = [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled];

    for preset_id in PresetId::ALL {
        for seed in SeedColor::BUILTIN {
            for mode in modes {
                let mut config = DesignConfig::for_preset(preset_id);
                config.mode = mode;
                config.seed = seed;
                let resolved = DesignPreset::resolve(config, caps);
                assert_wcag_for_preset(preset_id, seed, mode, &resolved);
            }
        }
    }
}

fn assert_wcag_for_preset(
    preset_id: PresetId,
    seed: SeedColor,
    mode: ThemeMode,
    resolved: &DesignPreset,
) {
    let c = resolved.style.colors;

    let primary_text = c.on_surface.contrast_ratio(c.surfaces.surface);
    assert!(
        primary_text >= 7.0,
        "{preset_id:?}/{seed:?}/{mode:?} on_surface contrast too low: {primary_text:.2}"
    );

    let muted_text = c.on_surface_muted.contrast_ratio(c.surfaces.surface);
    assert!(
        muted_text >= 4.5,
        "{preset_id:?}/{seed:?}/{mode:?} on_surface_muted vs surface too low: {muted_text:.2}"
    );

    let muted_low = c
        .on_surface_muted
        .contrast_ratio(c.surfaces.surface_container_low);
    assert!(
        muted_low >= 4.5,
        "{preset_id:?}/{seed:?}/{mode:?} on_surface_muted vs low container too low: {muted_low:.2}"
    );

    for (role_name, fg, bg, min_ratio) in [
        ("primary", c.on_primary, c.primary, 4.5),
        (
            "primary_container",
            c.on_primary_container,
            c.primary_container,
            4.5,
        ),
        (
            "secondary_container",
            c.on_secondary_container,
            c.secondary_container,
            4.5,
        ),
        (
            "tertiary_container",
            c.on_tertiary_container,
            c.tertiary_container,
            4.5,
        ),
        ("danger", c.on_danger, c.danger, 4.5),
        (
            "danger_container",
            c.on_danger_container,
            c.danger_container,
            4.5,
        ),
        ("success", c.on_success, c.success, 4.5),
        (
            "success_container",
            c.on_success_container,
            c.success_container,
            4.5,
        ),
        ("warning", c.on_warning, c.warning, 4.5),
        (
            "warning_container",
            c.on_warning_container,
            c.warning_container,
            4.5,
        ),
        (
            "inverse_surface",
            c.inverse_on_surface,
            c.inverse_surface,
            7.0,
        ),
    ] {
        let ratio = fg.contrast_ratio(bg);
        assert!(
            ratio >= min_ratio,
            "{preset_id:?}/{seed:?}/{mode:?} {role_name} contrast {ratio:.2} < {min_ratio}"
        );
    }

    let accent_on_surface = c.primary.contrast_ratio(c.surfaces.surface);
    assert!(
        accent_on_surface >= 3.0,
        "{preset_id:?}/{seed:?}/{mode:?} primary vs surface too low: {accent_on_surface:.2}"
    );

    if mode == ThemeMode::Oled {
        assert_eq!(c.surfaces.surface, RgbaColor::from_hex(0x00_00_00));
        assert_eq!(
            c.surfaces.surface_container_lowest,
            RgbaColor::from_hex(0x00_00_00)
        );
    }
}

#[test]
fn precision_and_tonal_differ_across_all_eight_design_dimensions() {
    let precision = DesignPreset::precision(ThemeMode::Dark);
    let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);

    assert_eq!(precision.style.surface_policy, SurfacePolicy::Hairline);
    assert_eq!(tonal.style.surface_policy, SurfacePolicy::TonalElevation);
    assert!(precision.style.show_card_border);
    assert!(!tonal.style.show_card_border);
    assert_eq!(precision.style.density, Density::Compact);
    assert_eq!(tonal.style.density, Density::Standard);
    assert_eq!(precision.style.spacing.control_height, 28.0);
    assert_eq!(precision.style.spacing.titlebar_height, 36.0);
    assert_eq!(tonal.style.spacing.control_height, 34.0);
    assert_eq!(tonal.style.spacing.titlebar_height, 42.0);
    assert_eq!(precision.style.radius.card, 8.0);
    assert_eq!(tonal.style.radius.card, 20.0);
    assert_eq!(precision.style.radius.button, 6.0);
    assert_eq!(tonal.style.radius.button, 999.0);
    assert_eq!(precision.motion.spring_control.response_ms, 150);
    assert_eq!(precision.motion.spring_control.damping_ratio, 1.0);
    assert_eq!(tonal.motion.spring_control.response_ms, 240);
    assert_eq!(tonal.motion.spring_control.damping_ratio, 0.80);
    assert_eq!(precision.interaction.nav_style, NavStyle::ExpandedSidebar);
    assert_eq!(tonal.interaction.nav_style, NavStyle::TonalNavRail);
    assert!(!precision.feedback.ripple_enabled);
    assert!(!precision.feedback.elastic_switch_thumb);
    assert!(tonal.feedback.ripple_enabled);
    assert!(tonal.feedback.elastic_switch_thumb);
    assert_eq!(tonal.feedback.ripple_duration_ms, 380);
    assert_ne!(
        tonal.style.colors.surfaces.at(SurfaceLevel::Low),
        tonal.style.colors.surfaces.at(SurfaceLevel::High)
    );

    let scope = NorelScope::new()
        .with_ripple(true)
        .with_elastic_switch(false);
    assert!(!scope.is_empty());
    assert_eq!(scope.ripple_enabled, Some(true));
    assert_eq!(scope.elastic_switch_thumb, Some(false));
}

#[test]
fn feedback_spec_and_scope_deserialize_legacy_phase1_json() {
    let legacy_feedback = r#"{
        "hover_opacity": 0.06,
        "pressed_opacity": 0.11,
        "selected_opacity": 0.12,
        "pressed_scale": 1.0,
        "focus_ring_width_px": 1.5,
        "use_state_layer_tint": false,
        "ripple_enabled": false
    }"#;
    let decoded: Result<FeedbackSpec, _> = serde_json::from_str(legacy_feedback);
    assert!(decoded.is_ok());
    if let Ok(spec) = decoded {
        assert!(!spec.ripple_enabled);
        assert!(!spec.elastic_switch_thumb);
        assert_eq!(spec.ripple_duration_ms, 380);
        assert!((spec.ripple_alpha - 0.16).abs() < 1e-6);
    }

    let legacy_scope = r#"{"show_border": true}"#;
    let decoded_scope: Result<NorelScope, _> = serde_json::from_str(legacy_scope);
    assert_eq!(
        decoded_scope.ok(),
        Some(NorelScope::new().with_border(true))
    );
}

#[test]
fn design_config_json_round_trip_and_rust_snippet_work() {
    let custom = DesignConfig {
        preset: PresetId::Tonal,
        mode: ThemeMode::Oled,
        seed: SeedColor::Custom(RgbaColor::from_hex(0x3E_7B_FA)),
        density: Some(Density::Comfortable),
        reduce_motion: ReduceMotionMode::Reduce,
        requested_backdrop: BackdropCapability::Mica,
    };

    let encoded = custom.to_json_pretty();
    assert!(encoded.is_ok());
    if let Ok(json) = encoded {
        let decoded = DesignConfig::from_json(&json);
        assert_eq!(decoded.ok(), Some(custom.clone()));
    }

    let snippet = custom.to_rust_snippet();
    assert!(snippet.contains("PresetId::Tonal"));
    assert!(snippet.contains("ThemeMode::Oled"));
    assert!(snippet.contains("0x3E7BFA"));
    assert!(snippet.contains("DesignPreset::resolve_current(config)"));

    let mut resettable = custom;
    resettable.reset_to_preset_defaults();
    assert_eq!(resettable, DesignConfig::tonal());
}
