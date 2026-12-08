//! Slice 4 contract verification tests for `Terminal`, `Ceramic`, `SeedColor::{Phosphor, Celadon}`,
//! `ShadowElevation::SoftSculpted`, `FocusRingKind`/`FocusRingSpec`, `use_mono_ui`,
//! `ButtonStyle::canonical_radius_px`, and the full 192-combo WCAG + focus-ring matrix.

use super::tests::{ExpectedProfile, assert_profile};
use super::*;
use crate::color::RgbaColor;
use crate::spec::{
    BorderStyle, ButtonStyle, CardStyle, FocusRingKind, FocusRingSpec, InputStyle,
    InteractionSignature, NavStyle, NorelScope, RadiusTokens, ShadowElevation, ShellLayoutKind,
    SurfacePolicy, SwitchStyle,
};

#[test]
fn terminal_matches_frozen_slice4_contract() {
    let dark = DesignPreset::terminal(ThemeMode::Dark);
    assert_profile(
        &dark,
        &ExpectedProfile {
            layout: ShellLayoutKind::DockedGrid,
            nav: NavStyle::GridIndex,
            card: CardStyle::HairlineBox,
            button: ButtonStyle::SharpOutlined,
            input: InputStyle::CrispBox,
            switch: SwitchStyle::MechanicalCompact,
            signature: InteractionSignature::MechanicalCrisp,
            serif_headings: false,
            radii: [0.0, 2.0, 2.0, 2.0, 2.0],
            spacing: [32.0, 212.0, 48.0, 24.0, 0.0],
        },
    );
    assert!(dark.style.use_mono_ui);
    assert_eq!(dark.style.radius.pill, 2.0);
    assert_eq!(dark.style.radius.xl, 4.0);
    assert_eq!(dark.style.surface_policy, SurfacePolicy::Hairline);
    assert_eq!(dark.style.border_style, BorderStyle::Hairline);
    assert_eq!(dark.style.card_shadow, ShadowElevation::None);
    assert_eq!(dark.style.overlay_shadow, ShadowElevation::Medium);
    assert!(dark.style.show_card_border && dark.style.show_focus_ring);
    assert_eq!(dark.style.specular_rim_alpha, 0.0);
    assert_eq!(dark.style.spacing.control_height, 28.0);
    assert_eq!(dark.style.typography.caption_px, 11.0);
    assert_eq!(dark.style.typography.body_px, 12.5);
    assert_eq!(dark.style.typography.subheading_px, 13.5);
    assert_eq!(dark.style.typography.heading_px, 18.0);
    assert_eq!(dark.style.typography.mono_px, 12.5);
    assert_eq!(dark.style.typography.body_line_height, 1.50);
    assert_eq!(dark.style.typography.heading_line_height, 1.25);
    assert_eq!(dark.motion.duration_fast_ms, 50);
    assert_eq!(dark.motion.duration_normal_ms, 80);
    assert_eq!(dark.motion.duration_slow_ms, 120);
    assert_eq!(dark.motion.spring_control.response_ms, 80);
    assert_eq!(dark.motion.spring_control.damping_ratio, 1.0);
    assert_eq!(dark.motion.spring_move.response_ms, 110);
    assert_eq!(dark.feedback.hover_opacity, 0.10);
    assert_eq!(dark.feedback.pressed_opacity, 0.18);
    assert_eq!(dark.feedback.selected_opacity, 0.16);
    assert_eq!(dark.feedback.focus_ring_width_px, 2.0);
    assert!(!dark.feedback.ripple_enabled && !dark.feedback.elastic_switch_thumb);

    for (density, expected) in [
        (Density::Standard, [30.0, 34.0, 224.0, 52.0, 28.0, 0.0]),
        (Density::Comfortable, [34.0, 38.0, 236.0, 56.0, 32.0, 0.0]),
    ] {
        let mut cfg = DesignConfig::terminal();
        cfg.density = Some(density);
        let sp = DesignPreset::resolve_current(cfg).style.spacing;
        assert_eq!(
            [
                sp.control_height,
                sp.titlebar_height,
                sp.sidebar_width,
                sp.nav_rail_width,
                sp.list_row_height,
                sp.island_gap_px,
            ],
            expected
        );
    }

    let light = DesignPreset::terminal(ThemeMode::Light);
    assert_eq!(
        light.style.colors.surfaces.surface_container_lowest,
        RgbaColor::from_hex(0xFF_FF_FF)
    );
    assert_eq!(
        light.style.colors.on_primary,
        RgbaColor::from_hex(0xFF_FF_FF)
    );

    let oled = DesignPreset::terminal(ThemeMode::Oled);
    let black = RgbaColor::from_hex(0x00_00_00);
    assert_eq!(oled.style.colors.surfaces.surface, black);
    assert_eq!(oled.style.colors.surfaces.surface_container_lowest, black);

    // Neutral slate tracks seed hue (Phosphor green vs Cobalt blue).
    let mut cobalt_cfg = DesignConfig::terminal();
    cobalt_cfg.seed = SeedColor::Cobalt;
    let cobalt_term = DesignPreset::resolve_current(cobalt_cfg);
    assert_ne!(
        dark.style.colors.surfaces.surface,
        cobalt_term.style.colors.surfaces.surface
    );
}

#[test]
fn ceramic_matches_frozen_slice4_contract() {
    let light = DesignPreset::ceramic(ThemeMode::Light);
    assert_profile(
        &light,
        &ExpectedProfile {
            layout: ShellLayoutKind::FloatingIsland,
            nav: NavStyle::TonalNavRail,
            card: CardStyle::BorderlessTonal,
            button: ButtonStyle::RaisedKeycap,
            input: InputStyle::RecessedWell,
            switch: SwitchStyle::MaterialElastic,
            signature: InteractionSignature::PhysicalDetent,
            serif_headings: false,
            radii: [6.0, 10.0, 16.0, 16.0, 12.0],
            spacing: [46.0, 236.0, 84.0, 40.0, 12.0],
        },
    );
    assert!(!light.style.use_mono_ui);
    assert_eq!(light.style.resolved_backdrop, BackdropCapability::Opaque);
    assert_eq!(light.style.surface_policy, SurfacePolicy::TonalElevation);
    assert_eq!(light.style.border_style, BorderStyle::Hairline);
    assert_eq!(light.style.card_shadow, ShadowElevation::SoftSculpted);
    assert_eq!(light.style.overlay_shadow, ShadowElevation::SoftSculpted);
    assert!(light.style.show_card_border && light.style.show_focus_ring);
    assert_eq!(light.style.radius.xl, 22.0);
    assert_eq!(light.style.radius.pill, 999.0);
    assert_eq!(light.style.spacing.control_height, 40.0);
    assert_eq!(light.style.spacing.sidebar_collapse_breakpoint, 840.0);
    assert_eq!(light.style.typography.caption_px, 12.0);
    assert_eq!(light.style.typography.body_px, 14.0);
    assert_eq!(light.style.typography.subheading_px, 17.0);
    assert_eq!(light.style.typography.heading_px, 26.0);
    assert_eq!(light.style.typography.mono_px, 13.0);
    assert_eq!(light.style.typography.body_line_height, 1.60);
    assert_eq!(light.style.typography.heading_line_height, 1.24);
    assert_eq!(
        light.style.specular_rim_color,
        RgbaColor::from_hex(0xFF_FD_F8)
    );
    assert_eq!(light.style.specular_rim_alpha, 0.70);
    assert_eq!(
        light.style.colors.surfaces.surface,
        RgbaColor::from_hex(0xEC_E7_E0)
    );
    assert_eq!(
        light.style.colors.on_surface,
        RgbaColor::from_hex(0x2A_25_21)
    );
    assert_eq!(light.style.colors.outline, RgbaColor::from_hex(0x85_7A_6F));
    assert_eq!(light.motion.spring_control.response_ms, 260);
    assert_eq!(light.motion.spring_control.damping_ratio, 0.86);
    assert_eq!(light.motion.spring_move.response_ms, 300);
    assert_eq!(light.motion.spring_move.damping_ratio, 0.88);
    assert_eq!(light.feedback.pressed_scale, 0.985);
    assert!(!light.feedback.ripple_enabled && light.feedback.elastic_switch_thumb);
    assert_eq!(light.feedback.spotlight_radius_px, 160.0);

    for (density, expected) in [
        (Density::Compact, [32.0, 38.0, 212.0, 72.0, 32.0, 8.0]),
        (Density::Standard, [36.0, 42.0, 224.0, 80.0, 36.0, 10.0]),
    ] {
        let mut cfg = DesignConfig::ceramic();
        cfg.density = Some(density);
        let sp = DesignPreset::resolve_current(cfg).style.spacing;
        assert_eq!(
            [
                sp.control_height,
                sp.titlebar_height,
                sp.sidebar_width,
                sp.nav_rail_width,
                sp.list_row_height,
                sp.island_gap_px,
            ],
            expected
        );
    }

    let dark = DesignPreset::ceramic(ThemeMode::Dark);
    assert_eq!(
        dark.style.colors.surfaces.surface,
        RgbaColor::from_hex(0x1A_19_18)
    );
    assert_eq!(dark.style.specular_rim_alpha, 0.10);

    let oled = DesignPreset::ceramic(ThemeMode::Oled);
    let black = RgbaColor::from_hex(0x00_00_00);
    assert_eq!(oled.style.colors.surfaces.surface, black);
    assert_eq!(oled.style.colors.surfaces.surface_container_lowest, black);
    assert_eq!(oled.style.specular_rim_alpha, 0.10);
}

#[test]
fn all_192_combos_pass_wcag_oled_and_focus_ring_contrast_gates() {
    let caps = PlatformCapabilities::windows_runtime(26_100, false, true);
    let mut combos = 0usize;
    let mut focus_failures = Vec::new();

    for preset_id in PresetId::ALL {
        for seed in SeedColor::BUILTIN {
            for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
                let mut cfg = DesignConfig::for_preset(preset_id);
                cfg.mode = mode;
                cfg.seed = seed;
                let preset = DesignPreset::resolve(cfg, caps);
                let report = preset.validate_contrast();
                assert!(
                    report.is_all_pass(),
                    "WCAG failed for {preset_id:?}/{seed:?}/{mode:?}: {:?}",
                    report.issues
                );
                if mode == ThemeMode::Oled {
                    let black = RgbaColor::from_hex(0x00_00_00);
                    assert_eq!(preset.style.colors.surfaces.surface, black);
                    assert_eq!(preset.style.colors.surfaces.surface_container_lowest, black);
                }

                let ring = FocusRingSpec::resolve(&preset.style, &preset.feedback);
                assert!(ring.width_px >= 2.0);
                let gap_bg = ring
                    .gap_color
                    .unwrap_or(preset.style.colors.surfaces.surface);
                let ctr_bg = preset.style.colors.surfaces.surface_container;
                let r_gap = ring.contrast_against(gap_bg);
                let r_ctr = ring.contrast_against(ctr_bg);
                if r_gap < 3.0 {
                    focus_failures.push(format!(
                        "{preset_id:?}/{seed:?}/{mode:?} ({:?}) ring {} vs gap_or_surface {} = {r_gap:.3}",
                        ring.kind, ring.color, gap_bg
                    ));
                }
                if r_ctr < 3.0 {
                    focus_failures.push(format!(
                        "{preset_id:?}/{seed:?}/{mode:?} ({:?}) ring {} vs surface_container {} = {r_ctr:.3}",
                        ring.kind, ring.color, ctr_bg
                    ));
                }
                combos += 1;
            }
        }
    }

    assert_eq!(combos, 192);
    assert!(
        focus_failures.is_empty(),
        "FocusRingSpec contrast < 3.0:1 failures ({}):\n{}",
        focus_failures.len(),
        focus_failures.join("\n")
    );
}

#[test]
fn crisp_perimeter_gap_separates_ring_from_primary_fill() {
    let caps = PlatformCapabilities::windows_runtime(26_100, false, true);
    let mut combos = 0usize;
    let mut crisp = 0usize;
    for preset_id in PresetId::ALL {
        for seed in SeedColor::BUILTIN {
            for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
                let mut cfg = DesignConfig::for_preset(preset_id);
                cfg.mode = mode;
                cfg.seed = seed;
                let preset = DesignPreset::resolve(cfg, caps);
                let ring = FocusRingSpec::resolve(&preset.style, &preset.feedback);
                combos += 1;
                if ring.kind != FocusRingKind::CrispPerimeter {
                    continue;
                }
                crisp += 1;
                let colors = &preset.style.colors;
                assert_eq!(ring.offset_px, 1.0, "{preset_id:?}/{seed:?}/{mode:?}");
                assert_eq!(ring.gap_color, Some(colors.surfaces.surface));
                let Some(gap) = ring.gap_color else {
                    panic!("{preset_id:?}/{seed:?}/{mode:?}: CrispPerimeter gap missing");
                };
                let ratio = gap.contrast_ratio(colors.primary);
                assert!(
                    ratio >= 3.0,
                    "{preset_id:?}/{seed:?}/{mode:?}: gap {gap} vs primary {} = {ratio:.3}",
                    colors.primary
                );
            }
        }
    }
    assert_eq!(combos, 192);
    // Precision + Terminal × 8 seeds × 3 modes.
    assert_eq!(crisp, 48);
}

#[test]
fn slice4_exclusivity_focus_ring_kinds_and_zero_regression_invariants_hold() {
    let caps = PlatformCapabilities::windows_runtime(26_100, false, true);
    let expected_rings = [
        (PresetId::Precision, FocusRingKind::CrispPerimeter),
        (PresetId::Tonal, FocusRingKind::SoftOffset),
        (PresetId::Paper, FocusRingKind::EditorialInk),
        (PresetId::Atmosphere, FocusRingKind::LuminousHalo),
        (PresetId::Tactile, FocusRingKind::HardwareLock),
        (PresetId::Swiss, FocusRingKind::InkDouble),
        (PresetId::Terminal, FocusRingKind::CrispPerimeter),
        (PresetId::Ceramic, FocusRingKind::SoftOffset),
    ];

    for (id, expected_kind) in expected_rings {
        let p = DesignPreset::resolve(DesignConfig::for_preset(id), caps);
        assert_eq!(p.style.use_mono_ui, id == PresetId::Terminal);
        assert_eq!(
            p.style.card_shadow == ShadowElevation::SoftSculpted,
            id == PresetId::Ceramic
        );
        assert_eq!(
            p.style.overlay_shadow == ShadowElevation::SoftSculpted,
            id == PresetId::Ceramic
        );
        let ring = FocusRingSpec::resolve(&p.style, &p.feedback);
        assert_eq!(ring.kind, expected_kind, "{id:?}");
        if expected_kind == FocusRingKind::LuminousHalo {
            assert!(ring.halo_color.is_some());
            assert_eq!(ring.halo_blur_px, 4.0);
            assert_eq!(ring.halo_spread_px, 2.0);
        } else {
            assert!(ring.halo_color.is_none());
        }
    }

    // Zero-regression: 6 pre-Slice-4 presets match ButtonStyle::canonical_radius_px().
    for id in [
        PresetId::Precision,
        PresetId::Tonal,
        PresetId::Paper,
        PresetId::Atmosphere,
        PresetId::Tactile,
        PresetId::Swiss,
    ] {
        let p = DesignPreset::resolve(DesignConfig::for_preset(id), caps);
        assert_eq!(
            p.style.radius.button,
            p.style.button_style.canonical_radius_px(),
            "{id:?} button radius must equal canonical_radius_px"
        );
    }

    // Builder button_style syncs radius.button unless explicit .radii(..) is provided.
    let synced = DesignPreset::builder(PresetId::Ceramic)
        .button_style(ButtonStyle::TonalPill)
        .build();
    assert_eq!(synced.style.radius.button, 999.0);

    let custom_r = RadiusTokens {
        none: 0.0,
        sm: 1.0,
        md: 3.0,
        lg: 5.0,
        xl: 7.0,
        card: 9.0,
        button: 11.0,
        pill: 999.0,
    };
    let explicit_radii = DesignPreset::builder(PresetId::Precision)
        .button_style(ButtonStyle::TonalPill)
        .radii(custom_r)
        .build();
    assert_eq!(explicit_radii.style.radius.button, 11.0);

    let mono_on_ceramic = DesignPreset::builder(PresetId::Ceramic)
        .mono_ui(true)
        .build();
    assert!(mono_on_ceramic.style.use_mono_ui);
}

#[test]
fn eight_step_cycle_slugs_seeds_shadows_and_scope_mono_ui_round_trip() {
    let mut cur = PresetId::Precision;
    let mut visited = Vec::with_capacity(8);
    for _ in 0..8 {
        visited.push(cur);
        cur = cur.cycle();
    }
    assert_eq!(visited.as_slice(), &PresetId::ALL);
    assert_eq!(cur, PresetId::Precision);

    for id in PresetId::ALL {
        assert_eq!(PresetId::parse_str(id.slug()), Some(id));
        assert_eq!(
            serde_json::to_string(&id).ok().as_deref(),
            Some(format!("\"{}\"", id.slug()).as_str())
        );
    }

    assert_eq!(SeedColor::ALL, SeedColor::BUILTIN);
    assert_eq!(SeedColor::ALL.len(), 8);
    assert_eq!(SeedColor::Phosphor.color(), RgbaColor::from_hex(0x16_A3_4A));
    assert_eq!(SeedColor::Celadon.color(), RgbaColor::from_hex(0x2E_8B_7A));
    for seed in SeedColor::ALL {
        assert_eq!(SeedColor::parse_str(seed.slug()), Some(seed));
        assert!(!seed.label().is_empty());
    }

    assert_eq!(ShadowElevation::ALL.len(), 6);
    for elev in ShadowElevation::ALL {
        assert!(!elev.label().is_empty());
        assert_eq!(elev.is_enabled(), elev != ShadowElevation::None);
    }
    assert_eq!(
        serde_json::to_string(&ShadowElevation::SoftSculpted)
            .ok()
            .as_deref(),
        Some("\"soft_sculpted\"")
    );

    assert_eq!(FocusRingKind::ALL.len(), 6);
    for kind in FocusRingKind::ALL {
        assert!(!kind.label().is_empty());
        let rt = serde_json::to_string(&kind)
            .ok()
            .and_then(|j| serde_json::from_str::<FocusRingKind>(&j).ok());
        assert_eq!(rt, Some(kind));
    }

    // Legacy NorelScope JSON without `use_mono_ui` deserializes safely to None.
    let legacy_scope: Result<NorelScope, _> =
        serde_json::from_str(r#"{"use_serif_headings":true}"#);
    assert_eq!(
        legacy_scope.ok(),
        Some(NorelScope::new().with_serif_headings(true))
    );

    let term = DesignPreset::terminal(ThemeMode::Dark);
    let ceramic = DesignPreset::ceramic(ThemeMode::Light);
    let term_scope = NorelScope::from_preset(&term);
    assert_eq!(term_scope.use_mono_ui, Some(true));
    assert!(term_scope.apply_to_preset(&ceramic).style.use_mono_ui);

    let unmono = NorelScope::new().with_mono_ui(false).apply_to_preset(&term);
    assert!(!unmono.style.use_mono_ui);
}
