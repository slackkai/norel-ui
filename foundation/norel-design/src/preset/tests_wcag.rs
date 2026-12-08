//! Automated WCAG 2.1 contrast proofs across:
//! - 192 built-in Preset (8) x Seed (8) x Mode (3) combinations,
//! - 120 custom-seed edge Preset (8) x CustomHex (5) x Mode (3) combinations,
//! - Recalibrated translucent Atmosphere Mica/MicaAlt/Acrylic/Vibrancy `composite_over` proofs,
//! - Atmosphere Opaque fallback floating-island luminance-step & contrast proofs,
//! - Multi-OS / accessibility backdrop degradation matrix.

use super::*;
use crate::color::RgbaColor;
use crate::pal::{BackdropFallbackReason, PlatformKind};
use crate::spec::{BackdropSurfaceAlpha, SurfaceLevel, SurfacePolicy};

const CUSTOM_EDGE_SEEDS: [(&str, u32); 5] = [
    ("bright_yellow", 0xEA_B3_08),
    ("teal", 0x0D_94_88),
    ("deep_purple", 0x4C_1D_95),
    ("pure_red", 0xDC_26_26),
    ("low_sat_slate", 0x64_74_8B),
];

#[test]
fn all_192_builtin_presets_seeds_and_modes_satisfy_wcag_contrast_gates() {
    let caps = PlatformCapabilities::windows_runtime(26_100, false, true);
    let mut combo_count = 0usize;

    for preset_id in PresetId::ALL {
        for seed in SeedColor::BUILTIN {
            for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
                let mut config = DesignConfig::for_preset(preset_id);
                config.mode = mode;
                config.seed = seed;
                config.requested_backdrop = BackdropCapability::Mica;
                let resolved = DesignPreset::resolve(config, caps);
                assert_wcag_for_preset(preset_id, seed, mode, &resolved);
                combo_count += 1;
            }
        }
    }

    assert_eq!(combo_count, 192);
}

#[test]
fn all_120_custom_edge_seeds_satisfy_wcag_contrast_gates() {
    let caps = PlatformCapabilities::windows_runtime(26_100, false, true);
    let mut combo_count = 0usize;

    for preset_id in PresetId::ALL {
        for (_name, hex) in CUSTOM_EDGE_SEEDS {
            let seed = SeedColor::Custom(RgbaColor::from_hex(hex));
            for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
                let mut config = DesignConfig::for_preset(preset_id);
                config.mode = mode;
                config.seed = seed;
                let resolved = DesignPreset::resolve(config, caps);
                assert_wcag_for_preset(preset_id, seed, mode, &resolved);
                combo_count += 1;
            }
        }
    }

    assert_eq!(combo_count, 120);
}

fn assert_wcag_for_preset(
    preset_id: PresetId,
    seed: SeedColor,
    mode: ThemeMode,
    resolved: &DesignPreset,
) {
    let c = resolved.style.colors;
    let s = c.surfaces;
    assert!(c.on_surface.contrast_ratio(s.surface) >= 7.0);
    assert!(c.on_surface_muted.contrast_ratio(s.surface) >= 4.5);
    assert!(c.on_surface_muted.contrast_ratio(s.surface_container_low) >= 4.5);
    assert!(c.primary.contrast_ratio(s.surface) >= 3.0);
    assert_semantic_pairs_wcag(preset_id, seed, mode, &c);

    if mode == ThemeMode::Oled {
        let black = RgbaColor::from_hex(0x00_00_00);
        assert_eq!(s.surface, black);
        assert_eq!(s.surface_container_lowest, black);
        assert_eq!(resolved.style.resolved_backdrop, BackdropCapability::Opaque);
        assert_eq!(resolved.style.backdrop_alpha, BackdropSurfaceAlpha::OPAQUE);
    }
}

fn assert_semantic_pairs_wcag(
    preset_id: PresetId,
    seed: SeedColor,
    mode: ThemeMode,
    c: &crate::spec::ColorRoles,
) {
    let pairs = [
        ("primary", c.on_primary, c.primary, 4.5),
        (
            "primary_ctr",
            c.on_primary_container,
            c.primary_container,
            4.5,
        ),
        (
            "secondary_ctr",
            c.on_secondary_container,
            c.secondary_container,
            4.5,
        ),
        (
            "tertiary_ctr",
            c.on_tertiary_container,
            c.tertiary_container,
            4.5,
        ),
        ("danger", c.on_danger, c.danger, 4.5),
        ("danger_ctr", c.on_danger_container, c.danger_container, 4.5),
        ("success", c.on_success, c.success, 4.5),
        (
            "success_ctr",
            c.on_success_container,
            c.success_container,
            4.5,
        ),
        ("warning", c.on_warning, c.warning, 4.5),
        (
            "warning_ctr",
            c.on_warning_container,
            c.warning_container,
            4.5,
        ),
        ("inverse", c.inverse_on_surface, c.inverse_surface, 7.0),
    ];
    for (role, fg, bg, min_ratio) in pairs {
        let ratio = fg.contrast_ratio(bg);
        assert!(
            ratio >= min_ratio,
            "{preset_id:?}/{seed:?}/{mode:?} {role} {ratio:.2}"
        );
    }
}

#[test]
fn atmosphere_translucent_surfaces_pass_wcag_over_mica_and_worst_case_dwm_colors() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let macos = PlatformCapabilities::for_platform(PlatformKind::MacOs);
    let dark_dwm = [
        RgbaColor::from_hex(0x00_00_00),
        RgbaColor::from_hex(0x16_19_22),
        RgbaColor::from_hex(0x38_3E_4A),
        RgbaColor::from_hex(0x3A_3A_3A),
    ];
    let light_dwm = [
        RgbaColor::from_hex(0xC8_C8_C8),
        RgbaColor::from_hex(0xD6_DC_E6),
        RgbaColor::from_hex(0xF6_F8_FB),
        RgbaColor::from_hex(0xFF_FF_FF),
    ];

    for (material, caps) in [
        (BackdropCapability::Mica, win11),
        (BackdropCapability::MicaAlt, win11),
        (BackdropCapability::Acrylic, win11),
        (BackdropCapability::Vibrancy, macos),
    ] {
        for (mode, samples, min_fg, min_muted) in [
            (ThemeMode::Dark, &dark_dwm, 10.4, 6.15),
            (ThemeMode::Light, &light_dwm, 11.4, 5.60),
        ] {
            let mut config = DesignConfig::atmosphere();
            config.mode = mode;
            config.requested_backdrop = material;
            let resolved = DesignPreset::resolve(config, caps);
            assert_eq!(resolved.style.resolved_backdrop, material);
            assert_eq!(
                resolved.style.surface_policy,
                SurfacePolicy::TranslucentBackdrop
            );
            assert_translucent_tiers_wcag(material, mode, &resolved, samples, min_fg, min_muted);
        }
    }
}

fn assert_translucent_tiers_wcag(
    material: BackdropCapability,
    mode: ThemeMode,
    resolved: &DesignPreset,
    dwm_samples: &[RgbaColor],
    min_fg: f64,
    min_muted: f64,
) {
    let st = &resolved.style;
    let tiers = [
        (
            "chrome",
            st.surface_bg_for_backdrop(SurfaceLevel::Low, true),
            st.surface_bg_for_backdrop(SurfaceLevel::Low, false),
        ),
        (
            "canvas",
            st.surface_bg_for_backdrop(SurfaceLevel::Canvas, true),
            st.surface_bg_for_backdrop(SurfaceLevel::Canvas, false),
        ),
        (
            "island",
            st.island_bg_for_backdrop(true),
            st.island_bg_for_backdrop(false),
        ),
        (
            "card",
            st.surface_bg_for_backdrop(SurfaceLevel::Default, true),
            st.surface_bg_for_backdrop(SurfaceLevel::Default, false),
        ),
        (
            "elevated",
            st.surface_bg_for_backdrop(SurfaceLevel::High, true),
            st.surface_bg_for_backdrop(SurfaceLevel::High, false),
        ),
    ];

    for (tier, translucent_bg, opaque_bg) in tiers {
        assert_eq!(opaque_bg.a, 255);
        assert!(
            translucent_bg.a < 255,
            "{material:?}/{tier} must stay translucent"
        );
        for &dwm_bg in dwm_samples {
            let composited = translucent_bg.composite_over(dwm_bg);
            let fg_ratio = st.colors.on_surface.contrast_ratio(composited);
            assert!(
                fg_ratio >= min_fg && fg_ratio >= 7.0,
                "{material:?}/{mode:?}/{tier} fg {fg_ratio:.2}"
            );
            let muted_ratio = st.colors.on_surface_muted.contrast_ratio(composited);
            assert!(
                muted_ratio >= min_muted && muted_ratio >= 4.5,
                "{material:?}/{mode:?}/{tier} muted {muted_ratio:.2}"
            );
        }
    }
}

#[test]
fn atmosphere_opaque_fallback_preserves_floating_island_hierarchy_and_wcag() {
    let win10 = PlatformCapabilities::windows_runtime(19_045, false, true);

    for (mode, expected_rim) in [
        (ThemeMode::Dark, 0.16),
        (ThemeMode::Oled, 0.14),
        (ThemeMode::Light, 0.78),
    ] {
        let resolved = DesignPreset::atmosphere(mode, win10);
        assert_eq!(resolved.style.resolved_backdrop, BackdropCapability::Opaque);
        assert_eq!(resolved.style.backdrop_alpha, BackdropSurfaceAlpha::OPAQUE);
        assert_eq!(resolved.style.specular_rim_alpha, expected_rim);

        let s = resolved.style.colors.surfaces;
        let l_bed = s.surface.relative_luminance();
        let l_island = s.surface_container_low.relative_luminance();
        let l_card = s.surface_container.relative_luminance();
        assert!(l_bed < l_island && l_island < l_card);
        assert_eq!(
            resolved.style.island_bg_for_backdrop(false),
            s.surface_container_low
        );
        assert_eq!(
            resolved.style.island_bg_for_backdrop(true),
            s.surface_container_low
        );

        let c = resolved.style.colors;
        for (name, bg, min_fg) in [
            ("surface", s.surface, 15.0),
            ("island_low", s.surface_container_low, 15.0),
            ("card_default", s.surface_container, 14.0),
        ] {
            let fg = c.on_surface.contrast_ratio(bg);
            let muted = c.on_surface_muted.contrast_ratio(bg);
            assert!(fg >= min_fg, "Opaque {mode:?}/{name} fg {fg:.2}");
            assert!(muted >= 7.4, "Opaque {mode:?}/{name} muted {muted:.2}");
        }
    }
}

#[test]
fn backdrop_fallback_matrix_handles_windows_builds_oled_and_accessibility() {
    let win11 = PlatformCapabilities::windows_runtime(22_621, false, true);
    let ok = BackdropFallbackReason::None;
    assert_eq!(
        win11.explain_backdrop(BackdropCapability::Mica, ThemeMode::Dark),
        (BackdropCapability::Mica, ok)
    );
    assert_eq!(
        win11.explain_backdrop(BackdropCapability::MicaAlt, ThemeMode::Light),
        (BackdropCapability::MicaAlt, ok)
    );
    assert_eq!(
        win11.explain_backdrop(BackdropCapability::Acrylic, ThemeMode::Dark),
        (BackdropCapability::Acrylic, ok)
    );
    assert_eq!(
        win11.explain_backdrop(BackdropCapability::Vibrancy, ThemeMode::Dark),
        (
            BackdropCapability::Opaque,
            BackdropFallbackReason::UnsupportedPlatformMaterial
        )
    );
    assert_eq!(
        win11.explain_backdrop(BackdropCapability::Opaque, ThemeMode::Dark),
        (
            BackdropCapability::Opaque,
            BackdropFallbackReason::ExplicitOpaque
        )
    );
    assert_eq!(
        win11.explain_backdrop(BackdropCapability::Mica, ThemeMode::Oled),
        (
            BackdropCapability::Opaque,
            BackdropFallbackReason::OledRequiresOpaque
        )
    );

    let win10 = PlatformCapabilities::windows_runtime(19_045, false, true);
    assert_eq!(
        win10.explain_backdrop(BackdropCapability::Mica, ThemeMode::Dark),
        (
            BackdropCapability::Opaque,
            BackdropFallbackReason::UnsupportedOsVersion
        )
    );
    let win10_atmo = DesignPreset::atmosphere(ThemeMode::Dark, win10);
    assert_eq!(
        win10_atmo.style.resolved_backdrop,
        BackdropCapability::Opaque
    );
    assert_eq!(
        win10_atmo.style.surface_policy,
        SurfacePolicy::TonalElevation
    );
    assert_eq!(
        win10_atmo.style.backdrop_alpha,
        BackdropSurfaceAlpha::OPAQUE
    );

    let win11_hc = PlatformCapabilities::windows_runtime(26_100, true, true);
    assert_eq!(
        win11_hc.explain_backdrop(BackdropCapability::Mica, ThemeMode::Dark),
        (
            BackdropCapability::Opaque,
            BackdropFallbackReason::HighContrastActive
        )
    );

    let win11_no_trans = PlatformCapabilities::windows_runtime(26_100, false, false);
    assert_eq!(
        win11_no_trans.explain_backdrop(BackdropCapability::Acrylic, ThemeMode::Dark),
        (
            BackdropCapability::Opaque,
            BackdropFallbackReason::TransparencyDisabledByOs
        )
    );
}

#[test]
fn backdrop_fallback_matrix_handles_macos_and_linux_platforms() {
    let macos = PlatformCapabilities::for_platform(PlatformKind::MacOs);
    assert_eq!(
        macos.explain_backdrop(BackdropCapability::Vibrancy, ThemeMode::Dark),
        (BackdropCapability::Vibrancy, BackdropFallbackReason::None)
    );
    assert_eq!(
        macos.explain_backdrop(BackdropCapability::Mica, ThemeMode::Dark),
        (
            BackdropCapability::Opaque,
            BackdropFallbackReason::UnsupportedPlatformMaterial
        )
    );
    let macos_atmo = DesignPreset::atmosphere(ThemeMode::Dark, macos);
    assert_eq!(
        macos_atmo.style.resolved_backdrop,
        BackdropCapability::Vibrancy
    );
    assert_eq!(
        macos_atmo.style.backdrop_alpha,
        BackdropSurfaceAlpha::ACRYLIC
    );

    let linux = PlatformCapabilities::for_platform(PlatformKind::Linux);
    assert_eq!(
        linux.explain_backdrop(BackdropCapability::Mica, ThemeMode::Dark),
        (
            BackdropCapability::Opaque,
            BackdropFallbackReason::UnsupportedPlatformMaterial
        )
    );
    let linux_atmo = DesignPreset::atmosphere(ThemeMode::Dark, linux);
    assert_eq!(
        linux_atmo.style.resolved_backdrop,
        BackdropCapability::Opaque
    );
    assert_eq!(
        linux_atmo.style.surface_policy,
        SurfacePolicy::TonalElevation
    );
}
