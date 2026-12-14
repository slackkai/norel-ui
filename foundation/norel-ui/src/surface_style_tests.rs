use gpui_kit::{point, px};
use norel_design::pal::PlatformCapabilities;
use norel_design::preset::{DesignConfig, DesignPreset, PresetId, SeedColor};
use norel_design::spec::ThemeMode;

use super::*;

fn sample(preset: &DesignPreset, backdrop: BackdropCapability, rim: Option<bool>) -> SurfaceVisual {
    resolve_surface_visual(
        &preset.style,
        &preset.feedback,
        SurfaceRequest {
            level: SurfaceLevel::Default,
            is_card: true,
            card_style_override: None,
            specular_rim_override: rim,
            scope: NorelScope::new(),
            backdrop,
        },
    )
}

#[test]
fn card_style_precedence_and_all_eight_presets_match_contract() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let prec = DesignPreset::precision(ThemeMode::Dark);
    let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);
    let paper = DesignPreset::paper(ThemeMode::Light);
    let atmo = DesignPreset::atmosphere(ThemeMode::Dark, win11);
    let tactile = DesignPreset::tactile(ThemeMode::Light);
    let swiss = DesignPreset::swiss(ThemeMode::Light);
    let terminal = DesignPreset::terminal(ThemeMode::Dark);
    let ceramic = DesignPreset::ceramic(ThemeMode::Light);

    let policy_sc = NorelScope::new().with_surface_policy(SurfacePolicy::TonalElevation);
    let card_sc = policy_sc.with_card_style(CardStyle::EditorialRule);
    for (inst, sc, want) in [
        (None, NorelScope::new(), CardStyle::HairlineBox),
        (None, policy_sc, CardStyle::BorderlessTonal),
        (None, card_sc, CardStyle::EditorialRule),
        (
            Some(CardStyle::HardOffsetCard),
            card_sc,
            CardStyle::HardOffsetCard,
        ),
    ] {
        assert_eq!(resolve_card_style(inst, &sc, &prec.style), want);
    }

    assert_eq!(PresetId::ALL.len(), 8);
    for (preset, border, rad, shadow_len, has_rim, has_bevel) in [
        (&prec, BorderKind::Full1, 6.0_f32, 0usize, false, false),
        (&tonal, BorderKind::None, 20.0, 1, false, false),
        (&paper, BorderKind::TopBottomOnly, 2.0, 0, false, false),
        (&atmo, BorderKind::Full1, 14.0, 1, true, false),
        (&tactile, BorderKind::Full1, 8.0, 1, true, true),
        (&swiss, BorderKind::Full2, 0.0, 1, false, false),
        (&terminal, BorderKind::Full1, 2.0, 0, false, false),
        (&ceramic, BorderKind::Full1, 16.0, 3, false, false),
    ] {
        let v = sample(preset, BackdropCapability::Opaque, None);
        assert_eq!(
            (
                v.border_kind,
                v.shadows.len(),
                v.specular_rim_color.is_some(),
                v.bottom_bevel_color.is_some(),
            ),
            (border, shadow_len, has_rim, has_bevel)
        );
        assert!((v.radius - rad).abs() < 1e-4 && v.bg.a == 255);
    }

    let vs = sample(&swiss, BackdropCapability::Opaque, None);
    assert_eq!(vs.shadows[0].offset, point(px(3.0), px(3.0)));
    assert_eq!(vs.shadows[0].blur_radius, px(0.0));

    let va_mica = sample(&atmo, BackdropCapability::Mica, None);
    assert!(va_mica.bg.a < 255 && va_mica.specular_rim_color.is_some());
    assert!(
        sample(&atmo, BackdropCapability::Mica, Some(false))
            .specular_rim_color
            .is_none()
    );
    let hard_mica = resolve_surface_visual(
        &atmo.style,
        &atmo.feedback,
        SurfaceRequest {
            level: SurfaceLevel::Default,
            is_card: true,
            card_style_override: Some(CardStyle::HardOffsetCard),
            specular_rim_override: None,
            scope: NorelScope::new(),
            backdrop: BackdropCapability::Mica,
        },
    );
    assert!(hard_mica.bg.a == 255 && hard_mica.hover_bg.a == 255 && !hard_mica.shadows.is_empty());
}

#[test]
fn soft_sculpted_cards_project_three_layers_across_modes_and_hairline_override() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    for pid in PresetId::ALL {
        let preset = DesignPreset::resolve(DesignConfig::for_preset(pid), win11);
        let v = sample(&preset, BackdropCapability::Opaque, None);
        assert_eq!(v.bg.a, 255);
    }

    for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
        let ceramic = DesignPreset::ceramic(mode);
        let v = sample(&ceramic, BackdropCapability::Opaque, None);
        assert_eq!(
            v.shadows,
            shadow_box_shadows(ShadowElevation::SoftSculpted, mode.is_dark())
        );
        assert_eq!(v.shadows.len(), 3);
        assert!(v.shadows[2].inset);
    }

    let hairline_sculpted = DesignPreset::builder(PresetId::Precision)
        .mode(ThemeMode::Light)
        .card_shadow(ShadowElevation::SoftSculpted)
        .build();
    let v = sample(&hairline_sculpted, BackdropCapability::Opaque, None);
    assert_eq!(v.border_kind, BorderKind::Full1);
    assert_eq!(
        v.shadows,
        shadow_box_shadows(ShadowElevation::SoftSculpted, false)
    );
}

#[test]
fn scoped_card_style_obeys_instance_card_style_policy_and_preset_precedence() {
    let swiss = DesignPreset::swiss(ThemeMode::Light);
    let paper = DesignPreset::paper(ThemeMode::Light);
    let prec = DesignPreset::precision(ThemeMode::Dark);
    let empty = NorelScope::new();

    // Absent or empty scope falls back to `style.card_style`.
    for (preset, expected) in [
        (&swiss, CardStyle::HardOffsetCard),
        (&paper, CardStyle::EditorialRule),
        (&prec, CardStyle::HairlineBox),
    ] {
        assert_eq!(resolve_scoped_card_style(None, &preset.style), expected);
        assert_eq!(
            resolve_scoped_card_style(Some(&empty), &preset.style),
            expected
        );
        assert_eq!(resolve_card_style(None, &empty, &preset.style), expected);
    }

    // All three `SurfacePolicy` mappings override `style.card_style` on a distinct base preset.
    for (policy, expected) in [
        (SurfacePolicy::Hairline, CardStyle::HairlineBox),
        (SurfacePolicy::TonalElevation, CardStyle::BorderlessTonal),
        (SurfacePolicy::TranslucentBackdrop, CardStyle::SpecularGlass),
    ] {
        let sc = NorelScope::new().with_surface_policy(policy);
        assert_eq!(resolve_scoped_card_style(Some(&sc), &swiss.style), expected);
        assert_eq!(resolve_card_style(None, &sc, &swiss.style), expected);

        // `scope.card_style` beats `scope.surface_policy` and `style.card_style`.
        let with_card = sc.with_card_style(CardStyle::BeveledChassis);
        assert_eq!(
            resolve_scoped_card_style(Some(&with_card), &swiss.style),
            CardStyle::BeveledChassis
        );
        assert_eq!(
            resolve_card_style(None, &with_card, &swiss.style),
            CardStyle::BeveledChassis
        );

        // `instance` override beats `scope.card_style`, `scope.surface_policy`, and preset.
        assert_eq!(
            resolve_card_style(Some(CardStyle::EditorialRule), &with_card, &swiss.style),
            CardStyle::EditorialRule
        );
    }
}
