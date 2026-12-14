//! Deterministic cache and equivalence tests for diverging mode-only [`NorelScope`] palettes.

use norel_design::color::RgbaColor;
use norel_design::pal::{BackdropCapability, PlatformCapabilities, PlatformKind};
use norel_design::preset::{DesignConfig, DesignPreset, DesignPresetBuilder, PresetId, SeedColor};
use norel_design::spec::{
    CardStyle, Density, InteractionSignature, NorelScope, ReduceMotionMode, ThemeMode,
};

use super::{palette_resolve_count_for_test, reset_palette_cache_for_test};
use crate::scope::{control_scope, resolve_scoped_design};

fn win11_caps() -> PlatformCapabilities {
    PlatformCapabilities::windows_runtime(26_100, false, true)
}

fn preset_with_seed(id: PresetId, mode: ThemeMode, seed: SeedColor) -> DesignPreset {
    let mut config = DesignConfig::for_preset(id);
    config.mode = mode;
    config.seed = seed;
    DesignPreset::resolve(config, win11_caps())
}

#[test]
fn dark_and_oled_alternating_hit_fixed_slots_without_re_resolving() {
    reset_palette_cache_for_test();
    let caps = win11_caps();
    let light_host = DesignPreset::atmosphere(ThemeMode::Light, caps);
    let dark_scope = NorelScope::new().with_mode(ThemeMode::Dark);
    let oled_scope = NorelScope::new().with_mode(ThemeMode::Oled);
    let expected_dark = dark_scope.apply_to_preset(&light_host);
    let expected_oled = oled_scope.apply_to_preset(&light_host);
    assert_ne!(expected_dark.style.colors, expected_oled.style.colors);

    let first_dark =
        resolve_scoped_design(&light_host, BackdropCapability::Mica, Some(&dark_scope));
    assert_eq!(first_dark.preset(), &expected_dark);
    assert_eq!(first_dark.backdrop(), BackdropCapability::Opaque);
    assert_eq!(palette_resolve_count_for_test(), 1);

    let first_oled =
        resolve_scoped_design(&light_host, BackdropCapability::Mica, Some(&oled_scope));
    assert_eq!(first_oled.preset(), &expected_oled);
    assert_eq!(first_oled.backdrop(), BackdropCapability::Opaque);
    assert_eq!(palette_resolve_count_for_test(), 2);

    for _ in 0..6 {
        let dark = resolve_scoped_design(&light_host, BackdropCapability::Mica, Some(&dark_scope));
        let oled = resolve_scoped_design(&light_host, BackdropCapability::Mica, Some(&oled_scope));
        assert_eq!(dark.preset(), &expected_dark);
        assert_eq!(oled.preset(), &expected_oled);
        assert_ne!(dark.preset().style.colors, oled.preset().style.colors);
    }
    assert_eq!(palette_resolve_count_for_test(), 2);

    let dark_host = DesignPreset::atmosphere(ThemeMode::Dark, caps);
    let light_scope = NorelScope::new().with_mode(ThemeMode::Light);
    let expected_light = light_scope.apply_to_preset(&dark_host);
    let light_first =
        resolve_scoped_design(&dark_host, BackdropCapability::Mica, Some(&light_scope));
    let light_second =
        resolve_scoped_design(&dark_host, BackdropCapability::Mica, Some(&light_scope));
    assert_eq!(light_first.preset(), &expected_light);
    assert_eq!(light_second.preset(), &expected_light);
    assert_eq!(palette_resolve_count_for_test(), 3);
}

#[test]
fn changing_seed_preset_capabilities_or_config_misses_without_cross_contamination() {
    reset_palette_cache_for_test();
    let dark_scope = NorelScope::new().with_mode(ThemeMode::Dark);

    let tonal_indigo = preset_with_seed(PresetId::Tonal, ThemeMode::Light, SeedColor::Indigo);
    let tonal_rose = preset_with_seed(PresetId::Tonal, ThemeMode::Light, SeedColor::Rose);
    let tonal_custom = preset_with_seed(
        PresetId::Tonal,
        ThemeMode::Light,
        SeedColor::Custom(RgbaColor::from_hex(0x00_AA_88)),
    );
    let res_indigo =
        resolve_scoped_design(&tonal_indigo, BackdropCapability::Opaque, Some(&dark_scope));
    let res_rose =
        resolve_scoped_design(&tonal_rose, BackdropCapability::Opaque, Some(&dark_scope));
    let res_custom =
        resolve_scoped_design(&tonal_custom, BackdropCapability::Opaque, Some(&dark_scope));
    assert_eq!(
        res_indigo.preset(),
        &dark_scope.apply_to_preset(&tonal_indigo)
    );
    assert_eq!(res_rose.preset(), &dark_scope.apply_to_preset(&tonal_rose));
    assert_eq!(
        res_custom.preset(),
        &dark_scope.apply_to_preset(&tonal_custom)
    );
    assert_ne!(
        res_indigo.preset().style.colors.primary,
        res_rose.preset().style.colors.primary
    );
    assert_ne!(
        res_rose.preset().style.colors.primary,
        res_custom.preset().style.colors.primary
    );
    assert_eq!(palette_resolve_count_for_test(), 3);

    let prec_indigo = preset_with_seed(PresetId::Precision, ThemeMode::Light, SeedColor::Indigo);
    let paper_indigo = preset_with_seed(PresetId::Paper, ThemeMode::Light, SeedColor::Indigo);
    let res_prec =
        resolve_scoped_design(&prec_indigo, BackdropCapability::Opaque, Some(&dark_scope));
    let res_paper =
        resolve_scoped_design(&paper_indigo, BackdropCapability::Opaque, Some(&dark_scope));
    assert_eq!(res_prec.preset(), &dark_scope.apply_to_preset(&prec_indigo));
    assert_eq!(
        res_paper.preset(),
        &dark_scope.apply_to_preset(&paper_indigo)
    );
    assert_ne!(
        res_prec.preset().style.colors,
        res_paper.preset().style.colors
    );
    assert_eq!(palette_resolve_count_for_test(), 5);

    let mut atmo_cfg = DesignConfig::atmosphere();
    atmo_cfg.mode = ThemeMode::Light;
    let caps_win11 = win11_caps();
    let caps_hc = PlatformCapabilities::windows_runtime(26_100, true, true);
    let caps_win10 = PlatformCapabilities::windows_runtime(19_045, false, true);
    let caps_mac = PlatformCapabilities::for_platform(PlatformKind::MacOs);
    let atmo_win11 = DesignPreset::resolve(atmo_cfg.clone(), caps_win11);
    let atmo_hc = DesignPreset::resolve(atmo_cfg.clone(), caps_hc);
    let atmo_win10 = DesignPreset::resolve(atmo_cfg.clone(), caps_win10);
    let atmo_mac = DesignPreset::resolve(atmo_cfg.clone(), caps_mac);

    let r1 = resolve_scoped_design(&atmo_win11, BackdropCapability::Mica, Some(&dark_scope));
    let r1_hit = resolve_scoped_design(&atmo_win11, BackdropCapability::Mica, Some(&dark_scope));
    assert_eq!(r1.preset(), &dark_scope.apply_to_preset(&atmo_win11));
    assert_eq!(r1_hit.preset(), r1.preset());
    assert_eq!(palette_resolve_count_for_test(), 6);

    for (host, expected_count) in [(atmo_hc, 7), (atmo_win10, 8), (atmo_mac, 9)] {
        let resolved = resolve_scoped_design(&host, BackdropCapability::Opaque, Some(&dark_scope));
        assert_eq!(resolved.preset(), &dark_scope.apply_to_preset(&host));
        assert_eq!(palette_resolve_count_for_test(), expected_count);
    }

    let mut reduced_cfg = atmo_cfg;
    reduced_cfg.reduce_motion = ReduceMotionMode::Reduce;
    let atmo_reduced = DesignPreset::resolve(reduced_cfg, caps_mac);
    let res_reduced =
        resolve_scoped_design(&atmo_reduced, BackdropCapability::Opaque, Some(&dark_scope));
    assert_eq!(
        res_reduced.preset(),
        &dark_scope.apply_to_preset(&atmo_reduced)
    );
    assert_eq!(palette_resolve_count_for_test(), 10);
}

#[test]
fn explicit_colors_same_mode_and_unscoped_bypass_cache_without_cross_contamination() {
    reset_palette_cache_for_test();
    let caps = win11_caps();
    let light_host = DesignPreset::atmosphere(ThemeMode::Light, caps);
    let tac_dark = DesignPreset::tactile(ThemeMode::Dark);
    let swiss_dark = DesignPreset::swiss(ThemeMode::Dark);

    let none_resolved = resolve_scoped_design(&light_host, BackdropCapability::Mica, None);
    assert!(none_resolved.is_borrowed());
    assert_eq!(none_resolved.backdrop(), BackdropCapability::Mica);
    let radius_only = NorelScope::new().with_radius(8.0);
    let non_mut = resolve_scoped_design(&light_host, BackdropCapability::Mica, Some(&radius_only));
    assert!(non_mut.is_borrowed());

    let same_mode = NorelScope::new().with_mode(ThemeMode::Light);
    let same_resolved =
        resolve_scoped_design(&light_host, BackdropCapability::Mica, Some(&same_mode));
    assert_eq!(
        same_resolved.preset(),
        &same_mode.apply_to_preset(&light_host)
    );
    assert_eq!(same_resolved.backdrop(), BackdropCapability::Mica);

    let explicit_colors = NorelScope::new().with_colors(tac_dark.style.colors);
    let explicit_res = resolve_scoped_design(
        &light_host,
        BackdropCapability::Mica,
        Some(&explicit_colors),
    );
    assert_eq!(
        explicit_res.preset(),
        &explicit_colors.apply_to_preset(&light_host)
    );
    assert_eq!(explicit_res.preset().style.colors, tac_dark.style.colors);
    assert_eq!(explicit_res.backdrop(), BackdropCapability::Opaque);

    let mode_and_colors = NorelScope::new()
        .with_mode(ThemeMode::Dark)
        .with_colors(tac_dark.style.colors);
    let both_res = resolve_scoped_design(
        &light_host,
        BackdropCapability::Mica,
        Some(&mode_and_colors),
    );
    assert_eq!(
        both_res.preset(),
        &mode_and_colors.apply_to_preset(&light_host)
    );
    assert_eq!(both_res.preset().style.colors, tac_dark.style.colors);
    assert_eq!(palette_resolve_count_for_test(), 0);

    let mode_only_dark = NorelScope::new().with_mode(ThemeMode::Dark);
    let expected_dark = mode_only_dark.apply_to_preset(&light_host);
    let warmed =
        resolve_scoped_design(&light_host, BackdropCapability::Mica, Some(&mode_only_dark));
    assert_eq!(warmed.preset(), &expected_dark);
    assert_eq!(palette_resolve_count_for_test(), 1);

    let explicit_swiss = NorelScope::new()
        .with_mode(ThemeMode::Dark)
        .with_colors(swiss_dark.style.colors);
    let swiss_res =
        resolve_scoped_design(&light_host, BackdropCapability::Mica, Some(&explicit_swiss));
    assert_eq!(swiss_res.preset().style.colors, swiss_dark.style.colors);
    assert_ne!(swiss_res.preset().style.colors, expected_dark.style.colors);
    assert_eq!(palette_resolve_count_for_test(), 1);

    let cached_again =
        resolve_scoped_design(&light_host, BackdropCapability::Mica, Some(&mode_only_dark));
    assert_eq!(cached_again.preset(), &expected_dark);
    assert_eq!(palette_resolve_count_for_test(), 1);
}

#[test]
fn cached_resolution_matches_apply_to_preset_with_custom_overrides_merge_and_control_scope() {
    reset_palette_cache_for_test();
    let caps = win11_caps();
    let custom_primary = RgbaColor::from_hex(0x11_22_33);
    let mut cfg = DesignConfig::atmosphere();
    cfg.requested_backdrop = BackdropCapability::Mica;
    let custom_host = DesignPresetBuilder::from_preset(PresetId::Atmosphere, cfg, caps)
        .name("Custom Glass")
        .mode(ThemeMode::Light)
        .seed(SeedColor::Cobalt)
        .backdrop(BackdropCapability::Mica)
        .typography_serif(true)
        .colors_override(move |colors| {
            colors.primary = custom_primary;
        })
        .build();

    let same_mode = NorelScope::new()
        .with_mode(ThemeMode::Light)
        .with_density(Density::Compact);
    let same_res = resolve_scoped_design(&custom_host, BackdropCapability::Mica, Some(&same_mode));
    assert_eq!(same_res.preset(), &same_mode.apply_to_preset(&custom_host));
    assert_eq!(same_res.preset().style.colors.primary, custom_primary);
    assert_eq!(same_res.backdrop(), BackdropCapability::Mica);
    assert_eq!(palette_resolve_count_for_test(), 0);

    let rich_scope = NorelScope::new()
        .with_mode(ThemeMode::Dark)
        .with_density(Density::Compact)
        .with_card_style(CardStyle::BeveledChassis)
        .with_border(true)
        .with_mono_ui(true)
        .with_interaction_signature(InteractionSignature::SpecularSpotlight);
    let expected_rich = rich_scope.apply_to_preset(&custom_host);

    let first = resolve_scoped_design(&custom_host, BackdropCapability::Mica, Some(&rich_scope));
    let second = resolve_scoped_design(&custom_host, BackdropCapability::Mica, Some(&rich_scope));
    assert_eq!(first.preset(), &expected_rich);
    assert_eq!(second.preset(), &expected_rich);
    assert_eq!(first.preset().custom_name.as_deref(), Some("Custom Glass"));
    assert!(first.preset().style.use_serif_headings);
    assert_eq!(first.backdrop(), BackdropCapability::Opaque);
    assert_eq!(palette_resolve_count_for_test(), 1);

    let parent = NorelScope::new().with_mode(ThemeMode::Dark);
    let child = NorelScope::new()
        .with_density(Density::Comfortable)
        .with_border(false);
    let merged = child.merge(&parent);
    let merged_res = resolve_scoped_design(&custom_host, BackdropCapability::Mica, Some(&merged));
    assert_eq!(merged_res.preset(), &merged.apply_to_preset(&custom_host));
    assert_eq!(merged_res.backdrop(), BackdropCapability::Opaque);
    assert_eq!(palette_resolve_count_for_test(), 1);

    let ctrl_mode_only = control_scope(Some(rich_scope));
    assert_eq!(ctrl_mode_only.and_then(|s| s.show_border), Some(true));
    let ctrl_res = resolve_scoped_design(
        &custom_host,
        BackdropCapability::Mica,
        ctrl_mode_only.as_ref(),
    );
    assert_eq!(ctrl_res.preset(), &expected_rich);
    assert_eq!(palette_resolve_count_for_test(), 1);

    let full = NorelScope::from_preset(&DesignPreset::precision(ThemeMode::Dark));
    let ctrl_full = control_scope(Some(full));
    assert_eq!(ctrl_full.and_then(|s| s.show_border), None);
    let ctrl_full_res =
        resolve_scoped_design(&custom_host, BackdropCapability::Mica, ctrl_full.as_ref());
    assert_eq!(
        ctrl_full_res.preset(),
        &ctrl_full.map_or_else(|| custom_host.clone(), |s| s.apply_to_preset(&custom_host))
    );
    assert_eq!(palette_resolve_count_for_test(), 1);
}
