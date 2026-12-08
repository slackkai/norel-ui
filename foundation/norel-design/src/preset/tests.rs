//! 8-dimension preset differentiation, Slice 1B structural profiles,
//! keymap command discovery, and Rust snippet generation tests.

use std::collections::HashSet;

use super::*;
use crate::color::RgbaColor;
use crate::keymap::CommandRegistry;
use crate::pal::BackdropFallbackReason;
use crate::spec::{
    BackdropSurfaceAlpha, ButtonStyle, CardStyle, InputStyle, InteractionSignature, NavStyle,
    ReduceMotionMode, ShadowElevation, ShellLayoutKind, SurfaceLevel, SurfacePolicy, SwitchStyle,
};

pub(super) struct ExpectedProfile {
    pub(super) layout: ShellLayoutKind,
    pub(super) nav: NavStyle,
    pub(super) card: CardStyle,
    pub(super) button: ButtonStyle,
    pub(super) input: InputStyle,
    pub(super) switch: SwitchStyle,
    pub(super) signature: InteractionSignature,
    pub(super) serif_headings: bool,
    pub(super) radii: [f32; 5],   // sm, md, lg, card, button
    pub(super) spacing: [f32; 5], // titlebar, sidebar, rail, row, island_gap
}

pub(super) fn assert_profile(p: &DesignPreset, exp: &ExpectedProfile) {
    let s = &p.style;
    assert_eq!(s.shell_layout, exp.layout);
    assert_eq!(p.interaction.nav_style, exp.nav);
    assert_eq!(s.card_style, exp.card);
    assert_eq!(s.button_style, exp.button);
    assert_eq!(s.input_style, exp.input);
    assert_eq!(s.switch_style, exp.switch);
    assert_eq!(p.feedback.signature, exp.signature);
    assert_eq!(s.use_serif_headings, exp.serif_headings);
    let r = s.radius;
    assert_eq!([r.sm, r.md, r.lg, r.card, r.button], exp.radii);
    let sp = s.spacing;
    assert_eq!(
        [
            sp.titlebar_height,
            sp.sidebar_width,
            sp.nav_rail_width,
            sp.list_row_height,
            sp.island_gap_px,
        ],
        exp.spacing
    );
}

#[test]
fn precision_and_tonal_match_frozen_slice1b_contracts() {
    let precision = DesignPreset::precision(ThemeMode::Dark);
    let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);

    assert_profile(
        &precision,
        &ExpectedProfile {
            layout: ShellLayoutKind::DockedGrid,
            nav: NavStyle::ExpandedSidebar,
            card: CardStyle::HairlineBox,
            button: ButtonStyle::SharpOutlined,
            input: InputStyle::CrispBox,
            switch: SwitchStyle::MechanicalCompact,
            signature: InteractionSignature::MechanicalCrisp,
            serif_headings: false,
            radii: [2.0, 4.0, 6.0, 6.0, 4.0],
            spacing: [32.0, 196.0, 52.0, 28.0, 0.0],
        },
    );
    assert_profile(
        &tonal,
        &ExpectedProfile {
            layout: ShellLayoutKind::TonalBlocks,
            nav: NavStyle::TonalNavRail,
            card: CardStyle::BorderlessTonal,
            button: ButtonStyle::TonalPill,
            input: InputStyle::FilledPill,
            switch: SwitchStyle::MaterialElastic,
            signature: InteractionSignature::ElasticRipple,
            serif_headings: false,
            radii: [8.0, 12.0, 18.0, 20.0, 999.0],
            spacing: [42.0, 224.0, 80.0, 36.0, 0.0],
        },
    );

    assert_eq!(precision.style.surface_policy, SurfacePolicy::Hairline);
    assert_eq!(tonal.style.surface_policy, SurfacePolicy::TonalElevation);
    assert!(precision.style.show_card_border && !tonal.style.show_card_border);
    assert_eq!(precision.style.spacing.control_height, 28.0);
    assert_eq!(tonal.style.spacing.control_height, 34.0);
    assert_eq!(precision.style.specular_rim_alpha, 0.0);
    assert_eq!(tonal.style.specular_rim_alpha, 0.0);
    assert_eq!(precision.feedback.spotlight_alpha, 0.0);
    assert_eq!(tonal.feedback.spotlight_alpha, 0.0);
    assert!(!precision.feedback.ripple_enabled && tonal.feedback.ripple_enabled);
    assert!(tonal.feedback.elastic_switch_thumb);
    assert_ne!(
        tonal.style.colors.surfaces.at(SurfaceLevel::Low),
        tonal.style.colors.surfaces.at(SurfaceLevel::High)
    );

    for (density, expected) in [
        (Density::Standard, [36.0, 206.0, 56.0]),
        (Density::Comfortable, [38.0, 216.0, 60.0]),
    ] {
        let mut cfg = DesignConfig::precision();
        cfg.density = Some(density);
        let sp = DesignPreset::resolve_current(cfg).style.spacing;
        assert_eq!(
            [sp.titlebar_height, sp.sidebar_width, sp.nav_rail_width],
            expected
        );
    }
}

#[test]
fn paper_matches_frozen_slice1b_contract() {
    let paper = DesignPreset::paper(ThemeMode::Light);
    assert_profile(
        &paper,
        &ExpectedProfile {
            layout: ShellLayoutKind::EditorialCanvas,
            nav: NavStyle::EditorialNav,
            card: CardStyle::EditorialRule,
            button: ButtonStyle::InkStamp,
            input: InputStyle::UnderlineRule,
            switch: SwitchStyle::EditorialInk,
            signature: InteractionSignature::InkCrossFade,
            serif_headings: true,
            radii: [2.0, 4.0, 6.0, 2.0, 4.0],
            spacing: [44.0, 212.0, 52.0, 34.0, 0.0],
        },
    );
    assert_eq!(paper.style.spacing.control_height, 36.0);
    assert_eq!(paper.style.card_shadow, ShadowElevation::None);
    assert_eq!(paper.style.specular_rim_alpha, 0.0);
    assert_eq!(paper.style.typography.body_px, 14.5);
    assert_eq!(paper.style.typography.body_line_height, 1.65);
    assert_eq!(paper.style.typography.heading_px, 24.0);
    assert_eq!(
        paper.style.colors.surfaces.surface,
        RgbaColor::from_hex(0xFA_F7_F1)
    );
    assert_eq!(
        paper.style.colors.on_surface,
        RgbaColor::from_hex(0x23_1F_1A)
    );

    for (density, expected) in [
        (Density::Standard, [42.0, 208.0, 34.0, 22.0]),
        (Density::Compact, [40.0, 200.0, 30.0, 20.0]),
    ] {
        let mut cfg = DesignConfig::paper();
        cfg.density = Some(density);
        let p = DesignPreset::resolve_current(cfg);
        let sp = p.style.spacing;
        assert_eq!(
            [
                sp.titlebar_height,
                sp.sidebar_width,
                sp.list_row_height,
                p.style.typography.heading_px
            ],
            expected
        );
    }

    let dark = DesignPreset::paper(ThemeMode::Dark);
    assert_eq!(
        dark.style.colors.surfaces.surface,
        RgbaColor::from_hex(0x18_16_13)
    );
    assert_eq!(
        dark.style.colors.on_surface,
        RgbaColor::from_hex(0xEF_EA_E0)
    );
}

#[test]
fn atmosphere_dark_matches_frozen_slice1b_contract() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let dark = DesignPreset::atmosphere(ThemeMode::Dark, win11);

    assert_profile(
        &dark,
        &ExpectedProfile {
            layout: ShellLayoutKind::FloatingIsland,
            nav: NavStyle::FloatingGlassRail,
            card: CardStyle::SpecularGlass,
            button: ButtonStyle::FrostedGlass,
            input: InputStyle::GlassField,
            switch: SwitchStyle::FrostedGlass,
            signature: InteractionSignature::SpecularSpotlight,
            serif_headings: false,
            radii: [6.0, 10.0, 14.0, 14.0, 10.0],
            spacing: [40.0, 204.0, 56.0, 34.0, 8.0],
        },
    );
    assert_eq!(dark.style.resolved_backdrop, BackdropCapability::Mica);
    assert_eq!(dark.style.backdrop_alpha, BackdropSurfaceAlpha::MICA);
    assert_eq!(
        dark.style.specular_rim_color,
        RgbaColor::from_hex(0xE6_EE_FF)
    );
    assert_eq!(dark.style.specular_rim_alpha, 0.22);
    assert_eq!(dark.feedback.spotlight_radius_px, 136.0);
    assert_eq!(dark.feedback.spotlight_alpha, 0.18);
    assert_eq!(
        dark.style.colors.surfaces.surface,
        RgbaColor::from_hex(0x10_14_1D)
    );
    assert_eq!(
        dark.style.colors.surfaces.surface_container_low,
        RgbaColor::from_hex(0x17_1C_27)
    );
    assert_eq!(
        dark.style.colors.surfaces.surface_container,
        RgbaColor::from_hex(0x1D_23_30)
    );
    assert_eq!(
        dark.style.colors.on_surface,
        RgbaColor::from_hex(0xF0_F3_F8)
    );
    assert_eq!(
        dark.style.colors.on_surface_muted,
        RgbaColor::from_hex(0xB4_BE_CF)
    );
    assert_eq!(
        dark.style.island_bg_for_backdrop(true),
        RgbaColor::rgba(0x17, 0x1C, 0x27, 107)
    );
    assert_eq!(
        dark.style.island_bg_for_backdrop(false),
        RgbaColor::from_hex(0x17_1C_27)
    );
}

#[test]
fn atmosphere_light_oled_opaque_and_density_contracts_hold() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let win10 = PlatformCapabilities::windows_runtime(19_045, false, true);

    let light = DesignPreset::atmosphere(ThemeMode::Light, win11);
    assert_eq!(
        light.style.colors.surfaces.surface,
        RgbaColor::from_hex(0xE7_ED_F5)
    );
    assert_eq!(
        light.style.colors.surfaces.surface_container_low,
        RgbaColor::from_hex(0xF2_F5_FA)
    );
    assert_eq!(
        light.style.colors.on_surface,
        RgbaColor::from_hex(0x14_18_21)
    );
    assert_eq!(
        light.style.specular_rim_color,
        RgbaColor::from_hex(0xFF_FF_FF)
    );
    assert_eq!(light.style.specular_rim_alpha, 0.82);
    assert_eq!(light.feedback.spotlight_alpha, 0.24);

    assert_eq!(
        DesignPreset::atmosphere(ThemeMode::Dark, win10)
            .style
            .specular_rim_alpha,
        0.16
    );
    assert_eq!(
        DesignPreset::atmosphere(ThemeMode::Light, win10)
            .style
            .specular_rim_alpha,
        0.78
    );
    assert_eq!(
        DesignPreset::atmosphere(ThemeMode::Oled, win11)
            .style
            .specular_rim_alpha,
        0.14
    );

    let mut acrylic_cfg = DesignConfig::atmosphere();
    acrylic_cfg.requested_backdrop = BackdropCapability::Acrylic;
    let acrylic = DesignPreset::resolve(acrylic_cfg, win11);
    assert_eq!(
        acrylic.style.island_bg_for_backdrop(true),
        RgbaColor::rgba(0x17, 0x1C, 0x27, 122)
    );

    for (density, expected) in [
        (Density::Compact, [36.0, 196.0, 52.0, 8.0]),
        (Density::Comfortable, [42.0, 216.0, 60.0, 8.0]),
    ] {
        let mut cfg = DesignConfig::atmosphere();
        cfg.density = Some(density);
        let sp = DesignPreset::resolve(cfg, win11).style.spacing;
        assert_eq!(
            [
                sp.titlebar_height,
                sp.sidebar_width,
                sp.nav_rail_width,
                sp.island_gap_px
            ],
            expected
        );
    }
}

#[test]
fn all_eight_presets_have_pairwise_distinct_structural_profiles() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let presets: Vec<DesignPreset> = PresetId::ALL
        .into_iter()
        .map(|id| DesignPreset::resolve(DesignConfig::for_preset(id), win11))
        .collect();

    let layouts: HashSet<_> = presets.iter().map(|p| p.style.shell_layout).collect();
    let navs: HashSet<_> = presets.iter().map(|p| p.interaction.nav_style).collect();
    let cards: HashSet<_> = presets.iter().map(|p| p.style.card_style).collect();
    let buttons: HashSet<_> = presets.iter().map(|p| p.style.button_style).collect();
    let inputs: HashSet<_> = presets.iter().map(|p| p.style.input_style).collect();
    let switches: HashSet<_> = presets.iter().map(|p| p.style.switch_style).collect();
    let sigs: HashSet<_> = presets.iter().map(|p| p.feedback.signature).collect();

    assert_eq!(presets.len(), 8);
    assert_eq!(
        [layouts.len(), navs.len(), cards.len(), buttons.len()],
        [6; 4]
    );
    assert_eq!([inputs.len(), switches.len(), sigs.len()], [6; 3]);
    assert_eq!(
        presets
            .iter()
            .filter(|p| p.style.use_serif_headings)
            .count(),
        1
    );
    assert_eq!(presets.iter().filter(|p| p.style.use_mono_ui).count(), 1);
    let tuples: HashSet<_> = presets
        .iter()
        .map(|p| {
            (
                p.style.shell_layout,
                p.interaction.nav_style,
                p.style.card_style,
                p.style.button_style,
                p.style.card_shadow,
                p.style.use_serif_headings,
                p.style.use_mono_ui,
            )
        })
        .collect();
    assert_eq!(tuples.len(), 8);
}

#[test]
fn design_config_json_round_trip_rust_snippets_and_registry_cover_all_six_presets() {
    for preset in PresetId::ALL {
        assert_eq!(PresetId::parse_str(preset.label()), Some(preset));
        let snippet = DesignConfig::for_preset(preset).to_rust_snippet();
        assert!(snippet.contains(&format!("PresetId::{preset:?}")));
        assert!(snippet.contains("DesignPreset::resolve_current(config)"));
    }

    let custom = DesignConfig {
        preset: PresetId::Atmosphere,
        mode: ThemeMode::Oled,
        seed: SeedColor::Custom(RgbaColor::from_hex(0x3E_7B_FA)),
        density: Some(Density::Comfortable),
        reduce_motion: ReduceMotionMode::Reduce,
        requested_backdrop: BackdropCapability::Mica,
    };

    let encoded = custom.to_json_pretty();
    assert!(encoded.is_ok());
    if let Ok(json) = encoded {
        assert_eq!(DesignConfig::from_json(&json).ok(), Some(custom.clone()));
    }

    let snippet = custom.to_rust_snippet();
    assert!(snippet.contains("PresetId::Atmosphere") && snippet.contains("ThemeMode::Oled"));
    assert!(snippet.contains("0x3E7BFA") && snippet.contains("BackdropCapability::Mica"));

    let mut resettable = custom;
    resettable.reset_to_preset_defaults();
    assert_eq!(resettable, DesignConfig::atmosphere());

    let registry = CommandRegistry::with_standard_commands();
    assert!(registry.get(&"norel.reset_defaults".into()).is_some());
    for keyword in [
        "paper",
        "半透明",
        "tactile",
        "swiss",
        "硬件",
        "工业",
        "瑞士",
        "网格",
        "野兽派",
    ] {
        assert!(
            registry
                .search(keyword)
                .iter()
                .any(|c| c.id.as_str() == "norel.switch_preset"),
            "missing keyword {keyword} on norel.switch_preset"
        );
    }
    assert!(
        !BackdropFallbackReason::AppearancePolarityMismatch
            .description()
            .is_empty()
    );
}
