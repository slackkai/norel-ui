//! Slice 2 contract verification tests for `Tactile`, `Swiss`, `PresetId::cycle()`,
//! `SeedColor::Signal`, `ShadowElevation::HardOffset`, and legacy JSON compatibility.

use super::tests::{ExpectedProfile, assert_profile};
use super::*;
use crate::color::RgbaColor;
use crate::spec::{
    ButtonStyle, CardStyle, InputStyle, InteractionSignature, NavStyle, ShadowElevation,
    ShellLayoutKind, SurfacePolicy, SwitchStyle,
};

#[test]
fn tactile_matches_frozen_slice2_contract() {
    let light = DesignPreset::tactile(ThemeMode::Light);
    assert_profile(
        &light,
        &ExpectedProfile {
            layout: ShellLayoutKind::HardwareChassis,
            nav: NavStyle::HardwareRail,
            card: CardStyle::BeveledChassis,
            button: ButtonStyle::RaisedKeycap,
            input: InputStyle::RecessedWell,
            switch: SwitchStyle::HardwareRocker,
            signature: InteractionSignature::PhysicalDetent,
            serif_headings: false,
            radii: [3.0, 6.0, 8.0, 8.0, 6.0],
            spacing: [38.0, 208.0, 54.0, 32.0, 6.0],
        },
    );
    assert_eq!(light.style.surface_policy, SurfacePolicy::Hairline);
    assert_eq!(light.style.card_shadow, ShadowElevation::Subtle);
    assert_eq!(light.style.overlay_shadow, ShadowElevation::Medium);
    assert!(light.style.show_card_border);
    assert_eq!(light.style.spacing.control_height, 34.0);
    assert_eq!(light.style.radius.xl, 10.0);
    assert_eq!(light.style.typography.caption_px, 11.5);
    assert_eq!(light.style.typography.body_px, 13.0);
    assert_eq!(light.style.typography.subheading_px, 15.0);
    assert_eq!(light.style.typography.heading_px, 19.0);
    assert_eq!(light.style.typography.mono_px, 12.5);
    assert_eq!(light.style.typography.body_line_height, 1.48);
    assert_eq!(light.style.typography.heading_line_height, 1.24);
    assert_eq!(light.motion.duration_fast_ms, 90);
    assert_eq!(light.motion.duration_normal_ms, 140);
    assert_eq!(light.motion.duration_slow_ms, 210);
    assert_eq!(light.motion.spring_control.response_ms, 110);
    assert_eq!(light.motion.spring_control.damping_ratio, 1.0);
    assert_eq!(light.motion.spring_move.response_ms, 150);
    assert_eq!(light.feedback.hover_opacity, 0.07);
    assert_eq!(light.feedback.pressed_opacity, 0.14);
    assert_eq!(light.feedback.selected_opacity, 0.14);
    assert!(!light.feedback.ripple_enabled && !light.feedback.elastic_switch_thumb);
    assert_eq!(light.feedback.spotlight_alpha, 0.0);
    assert_eq!(
        light.style.specular_rim_color,
        RgbaColor::from_hex(0xFF_FF_FF)
    );
    assert_eq!(light.style.specular_rim_alpha, 0.72);
    assert_eq!(
        light.style.colors.surfaces.surface,
        RgbaColor::from_hex(0xEA_E8_E3)
    );
    assert_eq!(
        light.style.colors.on_surface,
        RgbaColor::from_hex(0x1B_1C_1E)
    );

    for (density, expected) in [
        (Density::Compact, [30.0, 34.0, 198.0, 52.0, 28.0, 4.0]),
        (Density::Comfortable, [38.0, 42.0, 220.0, 58.0, 36.0, 8.0]),
    ] {
        let mut cfg = DesignConfig::tactile();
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

    let dark = DesignPreset::tactile(ThemeMode::Dark);
    assert_eq!(
        dark.style.colors.surfaces.surface,
        RgbaColor::from_hex(0x1C_1D_20)
    );
    assert_eq!(dark.style.specular_rim_alpha, 0.14);

    let oled = DesignPreset::tactile(ThemeMode::Oled);
    let black = RgbaColor::from_hex(0x00_00_00);
    assert_eq!(oled.style.colors.surfaces.surface, black);
    assert_eq!(oled.style.colors.surfaces.surface_container_lowest, black);
    assert_eq!(oled.style.specular_rim_alpha, 0.14);
}

#[test]
fn swiss_matches_frozen_slice2_contract() {
    let light = DesignPreset::swiss(ThemeMode::Light);
    assert_profile(
        &light,
        &ExpectedProfile {
            layout: ShellLayoutKind::SwissGrid,
            nav: NavStyle::GridIndex,
            card: CardStyle::HardOffsetCard,
            button: ButtonStyle::HardOffsetBlock,
            input: InputStyle::BoldGridBox,
            switch: SwitchStyle::BrutalistToggle,
            signature: InteractionSignature::HardOffsetPress,
            serif_headings: false,
            radii: [0.0, 0.0, 2.0, 0.0, 0.0],
            spacing: [40.0, 216.0, 56.0, 34.0, 0.0],
        },
    );
    assert_eq!(light.style.surface_policy, SurfacePolicy::Hairline);
    assert_eq!(light.style.card_shadow, ShadowElevation::HardOffset);
    assert_eq!(light.style.overlay_shadow, ShadowElevation::HardOffset);
    assert!(light.style.card_shadow.is_enabled());
    assert!(light.style.show_card_border);
    assert_eq!(light.style.spacing.control_height, 34.0);
    assert_eq!(light.style.radius.xl, 2.0);
    assert_eq!(light.style.typography.caption_px, 11.5);
    assert_eq!(light.style.typography.body_px, 13.5);
    assert_eq!(light.style.typography.subheading_px, 16.0);
    assert_eq!(light.style.typography.heading_px, 24.0);
    assert_eq!(light.style.typography.mono_px, 12.5);
    assert_eq!(light.style.typography.body_line_height, 1.48);
    assert_eq!(light.style.typography.heading_line_height, 1.15);
    assert_eq!(light.motion.duration_fast_ms, 70);
    assert_eq!(light.motion.duration_normal_ms, 110);
    assert_eq!(light.motion.duration_slow_ms, 170);
    assert_eq!(light.motion.spring_control.response_ms, 90);
    assert_eq!(light.motion.spring_control.damping_ratio, 1.0);
    assert_eq!(light.motion.spring_move.response_ms, 120);
    assert_eq!(light.feedback.hover_opacity, 0.08);
    assert_eq!(light.feedback.pressed_opacity, 0.16);
    assert_eq!(light.feedback.selected_opacity, 0.16);
    assert!(!light.feedback.ripple_enabled && !light.feedback.elastic_switch_thumb);
    assert_eq!(light.feedback.spotlight_alpha, 0.0);
    assert_eq!(light.style.specular_rim_alpha, 0.0);
    assert_eq!(
        light.style.colors.surfaces.surface,
        RgbaColor::from_hex(0xFF_FF_FF)
    );
    assert_eq!(light.style.colors.outline, RgbaColor::from_hex(0x0E_0E_10));

    for (density, expected) in [
        (Density::Compact, [30.0, 36.0, 204.0, 52.0, 30.0, 0.0]),
        (Density::Comfortable, [38.0, 44.0, 228.0, 60.0, 38.0, 0.0]),
    ] {
        let mut cfg = DesignConfig::swiss();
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

    let dark = DesignPreset::swiss(ThemeMode::Dark);
    assert_eq!(
        dark.style.colors.surfaces.surface,
        RgbaColor::from_hex(0x0E_0E_10)
    );
    assert_eq!(dark.style.colors.outline, RgbaColor::from_hex(0xE8_E8_E2));

    let oled = DesignPreset::swiss(ThemeMode::Oled);
    let black = RgbaColor::from_hex(0x00_00_00);
    assert_eq!(oled.style.colors.surfaces.surface, black);
    assert_eq!(oled.style.colors.surfaces.surface_container_lowest, black);
}

#[test]
fn preset_cycle_signal_seed_and_legacy_json_compatibility_hold() {
    let mut cur = PresetId::Precision;
    let mut visited = Vec::with_capacity(8);
    for _ in 0..8 {
        visited.push(cur);
        cur = cur.cycle();
    }
    assert_eq!(visited.as_slice(), &PresetId::ALL);
    assert_eq!(cur, PresetId::Precision);

    assert_eq!(PresetId::Tactile.default_mode(), ThemeMode::Light);
    assert_eq!(PresetId::Tactile.default_seed(), SeedColor::Signal);
    assert_eq!(PresetId::Tactile.default_density(), Density::Standard);
    assert_eq!(
        PresetId::Tactile.default_backdrop(),
        BackdropCapability::Opaque
    );
    assert_eq!(PresetId::Swiss.default_mode(), ThemeMode::Light);
    assert_eq!(PresetId::Swiss.default_seed(), SeedColor::Rose);
    assert_eq!(PresetId::Swiss.default_density(), Density::Standard);
    assert_eq!(
        PresetId::Swiss.default_backdrop(),
        BackdropCapability::Opaque
    );

    assert_eq!(SeedColor::BUILTIN.len(), 8);
    assert_eq!(SeedColor::Signal.color(), RgbaColor::from_hex(0xE8_5D_04));
    assert_eq!(SeedColor::Signal.label(), "Signal");
    assert_eq!(SeedColor::Signal.slug(), "signal");
    assert_eq!(SeedColor::parse_str("Signal"), Some(SeedColor::Signal));
    assert!(
        DesignConfig::tactile()
            .to_rust_snippet()
            .contains("SeedColor::Signal")
    );
    assert!(
        DesignConfig::swiss()
            .to_rust_snippet()
            .contains("PresetId::Swiss")
    );

    assert!(!ShadowElevation::None.is_enabled());
    for (raw, expected) in [
        ("\"none\"", ShadowElevation::None),
        ("\"subtle\"", ShadowElevation::Subtle),
        ("\"medium\"", ShadowElevation::Medium),
        ("\"floating\"", ShadowElevation::Floating),
        ("\"hard_offset\"", ShadowElevation::HardOffset),
        ("\"soft_sculpted\"", ShadowElevation::SoftSculpted),
    ] {
        let decoded: Result<ShadowElevation, _> = serde_json::from_str(raw);
        assert_eq!(decoded.ok(), Some(expected));
        assert_eq!(serde_json::to_string(&expected).ok().as_deref(), Some(raw));
        if expected != ShadowElevation::None {
            assert!(expected.is_enabled());
        }
    }

    let legacy_cfg_json = r#"{
        "preset": "precision",
        "mode": "dark",
        "seed": "cobalt",
        "density": null,
        "reduce_motion": "system",
        "requested_backdrop": "Opaque"
    }"#;
    assert_eq!(
        DesignConfig::from_json(legacy_cfg_json).ok(),
        Some(DesignConfig::precision())
    );

    for cfg in [DesignConfig::tactile(), DesignConfig::swiss()] {
        let encoded = cfg.to_json_pretty();
        assert!(encoded.is_ok());
        if let Ok(json) = encoded {
            assert_eq!(DesignConfig::from_json(&json).ok(), Some(cfg));
        }
    }
}
