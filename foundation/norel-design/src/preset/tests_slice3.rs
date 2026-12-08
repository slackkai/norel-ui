//! Slice 3 contract verification tests: `BorderStyle`, 108-combo `DataPalette` & `NamedPalette`
//! contrast/hue gates, `DesignPresetBuilder` & `ContrastReport`, and composable `NorelScope`.

use super::*;
use crate::color::RgbaColor;
use crate::spec::behavior::NorelScope as LegacyPathNorelScope;
use crate::spec::{
    BackdropSurfaceAlpha, BorderStyle, ButtonStyle, CardStyle, ColorRoles, DataPalette,
    DensityScale, InputStyle, InteractionSignature, NamedPalette, NavStyle, NorelScope,
    RadiusScale, ShadowElevation, ShellLayoutKind, SurfaceLevel, SwitchStyle,
};

#[test]
fn all_eight_presets_bind_canonical_border_style_and_card_mapping() {
    let expected = [
        (
            PresetId::Precision,
            CardStyle::HairlineBox,
            BorderStyle::Hairline,
        ),
        (
            PresetId::Tonal,
            CardStyle::BorderlessTonal,
            BorderStyle::None,
        ),
        (
            PresetId::Paper,
            CardStyle::EditorialRule,
            BorderStyle::EditorialRule,
        ),
        (
            PresetId::Atmosphere,
            CardStyle::SpecularGlass,
            BorderStyle::Hairline,
        ),
        (
            PresetId::Tactile,
            CardStyle::BeveledChassis,
            BorderStyle::BeveledChassis,
        ),
        (
            PresetId::Swiss,
            CardStyle::HardOffsetCard,
            BorderStyle::BoldInk,
        ),
        (
            PresetId::Terminal,
            CardStyle::HairlineBox,
            BorderStyle::Hairline,
        ),
        (
            PresetId::Ceramic,
            CardStyle::BorderlessTonal,
            BorderStyle::Hairline,
        ),
    ];
    for (id, card, border) in expected {
        let p = DesignPreset::resolve_current(DesignConfig::for_preset(id));
        assert_eq!(p.style.card_style, card);
        assert_eq!(p.style.border_style, border);
        if id != PresetId::Ceramic {
            assert_eq!(BorderStyle::for_card_style(p.style.card_style), border);
        }
        assert!(!p.is_custom() && p.display_name() == id.label());
        assert_eq!(p.slug(), id.slug());
    }
}

#[test]
fn all_192_combos_satisfy_data_and_named_palette_contrast_and_hue_gates() {
    let caps = PlatformCapabilities::windows_runtime(26_100, false, true);
    let mut combos = 0usize;
    for preset_id in PresetId::ALL {
        for seed in SeedColor::BUILTIN {
            for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
                let mut cfg = DesignConfig::for_preset(preset_id);
                cfg.mode = mode;
                cfg.seed = seed;
                assert_palette_gates(preset_id, seed, mode, &DesignPreset::resolve(cfg, caps));
                combos += 1;
            }
        }
    }
    assert_eq!(combos, 192);
    let def_data = DataPalette::default();
    assert_eq!(def_data.series_at(0), def_data.series_at(8));
    assert_eq!(def_data.series_at(3), def_data.series_at(11));
    assert_eq!(
        NamedPalette::default(),
        NamedPalette::for_mode(ThemeMode::Dark)
    );
}

fn assert_palette_gates(id: PresetId, seed: SeedColor, mode: ThemeMode, resolved: &DesignPreset) {
    let (c, s) = (&resolved.style.colors, resolved.style.colors.surfaces);
    let report = resolved.validate_contrast();
    assert!(
        report.is_all_pass(),
        "{id:?}/{seed:?}/{mode:?}: {:?}",
        report.issues
    );
    assert!(
        c.data.min_adjacent_hue_diff_deg() >= 90.0 && report.min_series_adjacent_hue_deg >= 90.0
    );
    for (idx, &fg) in c.data.series.iter().enumerate() {
        assert!(
            fg.contrast_ratio(s.surface) >= 3.0,
            "series[{idx}] vs surface"
        );
        assert!(
            fg.contrast_ratio(s.surface_container) >= 3.0,
            "series[{idx}] vs ctr"
        );
    }
    for fg in [c.data.bullish, c.data.bearish] {
        assert!(
            fg.contrast_ratio(s.surface) >= 3.0 && fg.contrast_ratio(s.surface_container) >= 3.0
        );
    }
    for (name, fg) in c.named.base_colors() {
        assert!(
            fg.contrast_ratio(s.surface) >= 3.0,
            "{id:?}/{seed:?}/{mode:?} named.{name}"
        );
    }
}

#[test]
fn preset_builder_custom_seventh_style_order_independence_and_contrast_report() {
    let caps = PlatformCapabilities::windows_runtime(26_100, false, true);
    let custom_radii: RadiusScale = DesignPreset::tactile(ThemeMode::Dark).style.radius;
    let density: DensityScale = Density::Comfortable;
    let tac = DesignConfig::tactile();

    assert!(
        DesignPreset::custom("Bad")
            .try_custom_seed_hex("bad")
            .is_err()
    );
    assert!(
        DesignPresetBuilder::from_preset(PresetId::Tactile, tac, caps)
            .try_custom_seed_hex("#C67A1E")
            .is_ok()
    );

    let builder = DesignPreset::custom("Studio Amber")
        .custom_seed_hex("#C67A1E")
        .custom_seed_hex("invalid-ignored")
        .mode(ThemeMode::Dark)
        .density(density)
        .shell_layout(ShellLayoutKind::HardwareChassis)
        .nav_style(NavStyle::HardwareRail)
        .card_style(CardStyle::BeveledChassis)
        .button_style(ButtonStyle::HardOffsetBlock)
        .input_style(InputStyle::BoldGridBox)
        .switch_style(SwitchStyle::HardwareRocker)
        .interaction_signature(InteractionSignature::SpecularSpotlight)
        .border_style(BorderStyle::BoldInk)
        .card_shadow(ShadowElevation::HardOffset)
        .overlay_shadow(ShadowElevation::Floating)
        .radii(custom_radii)
        .typography_serif(true)
        .colors_override(|r| r.overlay_scrim = RgbaColor::from_hex_alpha(0x00_00_00_AA));

    let preview = builder.validate_contrast();
    assert!(preview.is_all_pass() && preview.summary_badge().contains("WCAG AAA"));

    let built = builder.build();
    assert!(
        built.is_custom()
            && built.display_name() == "Studio Amber"
            && built.slug() == "studio-amber"
    );
    assert_eq!(built.style.card_style, CardStyle::BeveledChassis);
    assert_eq!(built.style.button_style, ButtonStyle::HardOffsetBlock);
    assert_eq!(built.style.border_style, BorderStyle::BoldInk);
    assert!(built.style.use_serif_headings && (built.feedback.spotlight_alpha - 0.18).abs() < 1e-6);
    assert_eq!(
        built.feedback.signature,
        InteractionSignature::SpecularSpotlight
    );
    assert_eq!(
        built.style.colors.overlay_scrim,
        RgbaColor::from_hex_alpha(0x00_00_00_AA)
    );

    let pre = DesignConfig::precision();
    let scrim = RgbaColor::from_hex_alpha(0x11_22_33_44);
    let order_a = DesignPresetBuilder::from_preset(PresetId::Precision, pre.clone(), caps)
        .card_style(CardStyle::BorderlessTonal)
        .mode(ThemeMode::Light)
        .seed(SeedColor::Terracotta)
        .interaction_signature(InteractionSignature::ElasticRipple)
        .colors_override(move |c| c.overlay_scrim = scrim)
        .build();
    let order_b = DesignPresetBuilder::from_preset(PresetId::Precision, pre, caps)
        .colors_override(move |c| c.overlay_scrim = scrim)
        .interaction_signature(InteractionSignature::ElasticRipple)
        .seed(SeedColor::Terracotta)
        .mode(ThemeMode::Light)
        .card_style(CardStyle::BorderlessTonal)
        .build();
    assert_eq!(order_a, order_b);
    assert_eq!(order_a.style.border_style, BorderStyle::None);
    assert!(!order_a.style.show_card_border && order_a.feedback.ripple_enabled);

    let broken = DesignPreset::builder(PresetId::Swiss)
        .name("Broken Contrast")
        .slug("broken-test")
        .colors_override(|c| {
            c.on_surface = c.surfaces.surface.blend(c.on_surface, 0.12);
            c.data.series[0] = c.surfaces.surface;
        });
    let fail = broken.validate_contrast();
    let has = |p: &str| fail.issues.iter().any(|i| i.pair_name == p);
    assert!(!fail.is_all_pass() && !fail.passes_wcag_aaa_text && !fail.passes_wcag_aa);
    assert!(!fail.passes_data_graphical && fail.summary_badge().contains("Fail"));
    assert!(has("on_surface / surface") && has("data.series[0] / surface"));
    assert_eq!(broken.build().slug(), "broken-test");
}

#[test]
fn norel_scope_from_preset_merge_cross_mode_apply_and_legacy_json() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let paper_light = DesignPreset::paper(ThemeMode::Light);
    let tactile_dark = DesignPreset::tactile(ThemeMode::Dark);
    let atmosphere_mica = DesignPreset::atmosphere(ThemeMode::Dark, win11);

    let tac_scope: LegacyPathNorelScope = NorelScope::from_preset(&tactile_dark);
    assert!(!tac_scope.is_empty() && tac_scope.radius_override.is_none());
    assert!(tac_scope.surface_level.is_none() && tac_scope.accent_override.is_none());
    assert_eq!(tac_scope.mode_override, Some(ThemeMode::Dark));
    assert_eq!(tac_scope.border_style, Some(BorderStyle::BeveledChassis));

    let merged = NorelScope::new()
        .with_border_style(BorderStyle::BoldInk)
        .with_serif_headings(true)
        .with_card_shadow(ShadowElevation::HardOffset)
        .merge(&tac_scope);
    assert_eq!(merged.border_style, Some(BorderStyle::BoldInk));
    assert_eq!(merged.use_serif_headings, Some(true));
    assert_eq!(merged.card_shadow, Some(ShadowElevation::HardOffset));
    assert_eq!(merged.button_style, Some(ButtonStyle::RaisedKeycap));
    assert_eq!(merged.colors, Some(tactile_dark.style.colors));

    let nested = tac_scope.apply_to_preset(&paper_light);
    assert_eq!(nested.style.mode, ThemeMode::Dark);
    assert_eq!(nested.style.colors, tactile_dark.style.colors);
    assert_eq!(nested.style.card_style, CardStyle::BeveledChassis);
    assert_eq!(nested.style.button_style, ButtonStyle::RaisedKeycap);
    assert_eq!(nested.style.input_style, InputStyle::RecessedWell);
    assert_eq!(nested.style.switch_style, SwitchStyle::HardwareRocker);
    assert_eq!(nested.style.border_style, BorderStyle::BeveledChassis);
    assert_eq!(nested.interaction.nav_style, NavStyle::HardwareRail);
    assert!(
        !nested.style.use_serif_headings && (nested.style.specular_rim_alpha - 0.14).abs() < 1e-6
    );
    assert_eq!(nested.style.backdrop_alpha, BackdropSurfaceAlpha::OPAQUE);

    let over_mica = NorelScope::from_preset(&paper_light).apply_to_preset(&atmosphere_mica);
    assert_eq!(over_mica.style.mode, ThemeMode::Light);
    assert_eq!(
        over_mica.style.resolved_backdrop,
        BackdropCapability::Opaque
    );
    assert_eq!(over_mica.style.backdrop_alpha, BackdropSurfaceAlpha::OPAQUE);
    assert!(over_mica.style.specular_rim_alpha.abs() < 1e-6);

    let mode_only = NorelScope::new()
        .with_mode(ThemeMode::Dark)
        .with_surface_level(SurfaceLevel::High)
        .with_button_style(ButtonStyle::TonalPill)
        .with_input_style(InputStyle::FilledPill)
        .with_nav_style(NavStyle::TonalNavRail)
        .with_overlay_shadow(ShadowElevation::Floating)
        .apply_to_preset(&paper_light);
    assert!(mode_only.style.mode == ThemeMode::Dark && mode_only.validate_contrast().is_all_pass());
    assert_eq!(mode_only.style.button_style, ButtonStyle::TonalPill);
    assert_eq!(mode_only.style.input_style, InputStyle::FilledPill);
    assert_eq!(mode_only.interaction.nav_style, NavStyle::TonalNavRail);
    assert_eq!(mode_only.style.overlay_shadow, ShadowElevation::Floating);

    let legacy_scope =
        r#"{"show_border":true,"card_style":"editorial_rule","ripple_enabled":false}"#;
    let expected_scope = NorelScope::new()
        .with_border(true)
        .with_card_style(CardStyle::EditorialRule)
        .with_ripple(false);
    assert_eq!(
        serde_json::from_str::<NorelScope>(legacy_scope).ok(),
        Some(expected_scope)
    );

    if let Ok(mut value) = serde_json::to_value(paper_light.style.colors) {
        if let Some(obj) = value.as_object_mut() {
            obj.remove("data");
            obj.remove("named");
        }
        let decoded: Result<ColorRoles, _> = serde_json::from_value(value);
        assert!(decoded.is_ok());
        if let Ok(roles) = decoded {
            assert_eq!(roles.data, DataPalette::default());
            assert_eq!(roles.named, NamedPalette::default());
        }
    }
}
