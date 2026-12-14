//! Behavioral unit tests for [`crate::badge_style`] across all 8 presets and 3 theme modes.

use norel_design::pal::PlatformCapabilities;
use norel_design::preset::{DesignConfig, DesignPreset, PresetId, SeedColor};
use norel_design::spec::{SurfaceLevel, ThemeMode};

use super::*;

#[test]
fn badge_and_chip_paint_morph_across_card_styles() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let precision = DesignPreset::precision(ThemeMode::Dark);
    let tonal = DesignPreset::tonal(ThemeMode::Light, SeedColor::Indigo);
    let paper = DesignPreset::paper(ThemeMode::Light);
    let atmo = DesignPreset::atmosphere(ThemeMode::Dark, win11);
    let tactile = DesignPreset::tactile(ThemeMode::Light);
    let swiss = DesignPreset::swiss(ThemeMode::Light);

    let p_prec = resolve_badge_paint(
        NorelBadgeVariant::Neutral,
        false,
        false,
        &precision.style,
        None,
    );
    let p_tonal = resolve_badge_paint(NorelBadgeVariant::Neutral, false, false, &tonal.style, None);
    let p_paper = resolve_badge_paint(NorelBadgeVariant::Neutral, false, false, &paper.style, None);
    let p_atmo = resolve_badge_paint(NorelBadgeVariant::Primary, false, true, &atmo.style, None);
    let p_tactile = resolve_badge_paint(
        NorelBadgeVariant::Primary,
        false,
        false,
        &tactile.style,
        None,
    );
    let p_swiss_chip =
        resolve_badge_paint(NorelBadgeVariant::Neutral, true, true, &swiss.style, None);
    let p_swiss_badge =
        resolve_badge_paint(NorelBadgeVariant::Neutral, true, false, &swiss.style, None);

    assert!(p_prec.border.is_some() && p_prec.top_rim.is_none());
    assert!(p_tonal.border.is_none() && (p_tonal.radius - tonal.style.radius.pill).abs() < 1e-4);
    assert!((p_paper.radius - 2.0).abs() < 1e-4 && p_paper.border.is_some());
    assert!((p_atmo.radius - 10.0).abs() < 1e-4 && p_atmo.top_rim.is_some());
    assert!(p_tactile.top_rim.is_some() && p_tactile.border.is_some());
    assert!(p_swiss_chip.radius.abs() < 1e-4 && !p_swiss_chip.shadows.is_empty());
    // Badges never carry interactive chip drop shadows.
    assert!(p_swiss_badge.shadows.is_empty());
}

#[test]
fn all_eight_presets_and_three_modes_satisfy_text_and_dot_contrast() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    assert_eq!(PresetId::ALL.len(), 8);

    for pid in PresetId::ALL {
        for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
            let mut cfg = DesignConfig::for_preset(pid);
            cfg.mode = mode;
            let preset = DesignPreset::resolve(cfg, win11);
            let s = &preset.style.colors.surfaces;

            for variant in NorelBadgeVariant::ALL {
                for (selected, is_chip) in [(false, false), (false, true), (true, true)] {
                    let paint =
                        resolve_badge_paint(variant, selected, is_chip, &preset.style, None);
                    let bgs: &[RgbaColor] = match paint.bg_rgba {
                        Some(ref bg) => std::slice::from_ref(bg),
                        None => &[s.surface, s.surface_container, s.surface_container_high],
                    };
                    for &bg in bgs {
                        let text_ratio = paint.fg_rgba.contrast_ratio(bg);
                        assert!(
                            text_ratio >= MIN_TEXT_CONTRAST,
                            "{pid:?}/{mode:?}/{variant:?} sel={selected} text contrast {text_ratio:.2} < 4.5"
                        );
                        if !is_chip {
                            let dot_ratio = paint.dot_rgba().contrast_ratio(bg);
                            assert!(
                                dot_ratio >= MIN_DOT_CONTRAST,
                                "{pid:?}/{mode:?}/{variant:?} dot contrast {dot_ratio:.2} < 3.0"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn atmosphere_translucent_outline_passes_over_worst_case_dwm_backdrops() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let dark_dwm = [
        RgbaColor::from_hex(0x00_00_00),
        RgbaColor::from_hex(0x3A_3A_3A),
    ];
    let light_dwm = [
        RgbaColor::from_hex(0xFF_FF_FF),
        RgbaColor::from_hex(0xC8_CE_D8),
    ];

    for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
        let preset = DesignPreset::atmosphere(mode, win11);
        let paint = resolve_badge_paint(
            NorelBadgeVariant::Outline,
            false,
            false,
            &preset.style,
            None,
        );
        assert!(paint.bg_rgba.is_none());
        let canvas = preset
            .style
            .surface_bg_for_backdrop(SurfaceLevel::Canvas, true);
        let dwms = if mode.is_dark() {
            &dark_dwm
        } else {
            &light_dwm
        };
        for &dwm in dwms {
            let eff = canvas.composite_over(dwm);
            assert!(paint.fg_rgba.contrast_ratio(eff) >= MIN_TEXT_CONTRAST);
            assert!(paint.dot_rgba().contrast_ratio(eff) >= MIN_DOT_CONTRAST);
        }
    }
}

#[test]
fn contrast_guard_preserves_passing_tokens_and_minimally_lifts_failing_ones() {
    // Already-passing presets keep exact design tokens without flattening.
    let swiss = DesignPreset::swiss(ThemeMode::Light);
    let swiss_primary =
        resolve_badge_paint(NorelBadgeVariant::Primary, false, false, &swiss.style, None);
    assert_eq!(
        swiss_primary.fg_rgba,
        swiss.style.colors.on_primary_container
    );
    assert_eq!(swiss_primary.dot_rgba(), swiss.style.colors.primary);

    // Precision Dark Primary/Success/Warning dots originally dipped below 3.0:1 against
    // their dark semantic containers; they are minimally lifted toward fg while keeping hue.
    let prec_dark = DesignPreset::precision(ThemeMode::Dark);
    for (variant, raw_dot) in [
        (NorelBadgeVariant::Primary, prec_dark.style.colors.primary),
        (NorelBadgeVariant::Success, prec_dark.style.colors.success),
        (NorelBadgeVariant::Warning, prec_dark.style.colors.warning),
    ] {
        let paint = resolve_badge_paint(variant, false, false, &prec_dark.style, None);
        let Some(bg) = paint.bg_rgba else {
            panic!("filled variant must resolve a background");
        };
        assert!(raw_dot.contrast_ratio(bg) < MIN_DOT_CONTRAST);
        assert_eq!(paint.raw_dot, raw_dot);
        assert!(paint.dot_rgba().contrast_ratio(bg) >= MIN_DOT_CONTRAST);
        assert_ne!(paint.dot_rgba(), paint.fg_rgba);
    }

    // Scoped low-contrast accent override is also lifted cleanly against container bg.
    let low_accent = NorelScope::new().with_accent(RgbaColor::from_hex(0x0A_18_40));
    let scoped = resolve_badge_paint(
        NorelBadgeVariant::Primary,
        false,
        false,
        &prec_dark.style,
        Some(&low_accent),
    );
    let Some(scoped_bg) = scoped.bg_rgba else {
        panic!("primary variant must resolve a background");
    };
    assert!(scoped.dot_rgba().contrast_ratio(scoped_bg) >= MIN_DOT_CONTRAST);

    // Synthetic low-contrast custom text color is lifted to WCAG AA (>= 4.5:1).
    let mut degraded = prec_dark.style;
    degraded.colors.on_primary_container = degraded.colors.primary_container;
    let recovered = resolve_badge_paint(NorelBadgeVariant::Primary, false, false, &degraded, None);
    let Some(rec_bg) = recovered.bg_rgba else {
        panic!("primary variant must resolve a background");
    };
    assert!(recovered.fg_rgba.contrast_ratio(rec_bg) >= MIN_TEXT_CONTRAST);
}
