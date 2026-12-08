use gpui_kit::point;
use norel_design::preset::{DesignConfig, PresetId, SeedColor};
use norel_design::spec::ShadowElevation;

use super::*;

#[test]
fn motion_tokens_project_all_presets_accurately() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let presets = [
        (
            DesignPreset::precision(ThemeMode::Dark),
            PresetId::Precision,
        ),
        (
            DesignPreset::tonal(ThemeMode::Light, SeedColor::Indigo),
            PresetId::Tonal,
        ),
        (DesignPreset::paper(ThemeMode::Light), PresetId::Paper),
        (
            DesignPreset::atmosphere(ThemeMode::Dark, win11),
            PresetId::Atmosphere,
        ),
        (DesignPreset::tactile(ThemeMode::Light), PresetId::Tactile),
        (DesignPreset::swiss(ThemeMode::Light), PresetId::Swiss),
        (DesignPreset::terminal(ThemeMode::Dark), PresetId::Terminal),
        (DesignPreset::ceramic(ThemeMode::Light), PresetId::Ceramic),
    ];
    for (preset, expected_id) in &presets {
        let tokens = build_motion_tokens(&preset.motion);
        assert_eq!(preset.id, *expected_id);
        assert_eq!(
            tokens.duration_fast,
            Duration::from_millis(u64::from(preset.motion.duration_fast_ms))
        );
        assert_eq!(
            tokens.duration_normal,
            Duration::from_millis(u64::from(preset.motion.duration_normal_ms))
        );
        assert_eq!(
            tokens.duration_slow,
            Duration::from_millis(u64::from(preset.motion.duration_slow_ms))
        );
        assert!(tokens.spring_control.epsilon() < 0.01);
        assert!((tokens.spring_move.epsilon() - preset.motion.spring_move.epsilon).abs() < 1e-5);
    }
    assert!(
        build_motion_tokens(&presets[1].0.motion).duration_normal
            > build_motion_tokens(&presets[0].0.motion).duration_normal
    );
}

#[test]
fn resolve_surface_and_island_bg_preserve_backdrop_invariants() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let atmosphere = DesignPreset::atmosphere(ThemeMode::Dark, win11);
    assert!(
        resolve_surface_bg(
            &atmosphere.style,
            SurfaceLevel::Canvas,
            BackdropCapability::Mica
        )
        .a < 255
    );
    assert_eq!(
        resolve_surface_bg(
            &atmosphere.style,
            SurfaceLevel::Canvas,
            BackdropCapability::Opaque
        )
        .a,
        255
    );

    let mica_island = resolve_island_bg(&atmosphere.style, BackdropCapability::Mica);
    let opaque_island = resolve_island_bg(&atmosphere.style, BackdropCapability::Opaque);
    assert!(mica_island.a < 255);
    assert_eq!(opaque_island.a, 255);
    assert_eq!(
        opaque_island,
        atmosphere
            .style
            .colors
            .surfaces
            .at(SurfaceLevel::Low)
            .with_alpha(255)
    );

    assert_eq!(
        map_reduce_motion(ReduceMotionMode::System),
        ReduceMotionPreference::System
    );
    assert_eq!(
        map_reduce_motion(ReduceMotionMode::Reduce),
        ReduceMotionPreference::Reduce
    );
    assert_eq!(
        map_reduce_motion(ReduceMotionMode::Allow),
        ReduceMotionPreference::Allow
    );

    let hsla = rgba_to_hsla(RgbaColor::rgba(0x38, 0x6A, 0xE0, 0x80));
    assert!((hsla.a - (128.0 / 255.0)).abs() < 0.01);
}

#[test]
fn soft_sculpted_card_overlay_and_island_shadows_match_contract() {
    let light = shadow_box_shadows(ShadowElevation::SoftSculpted, false);
    assert_eq!(light.len(), 3);
    assert_eq!(light[0].offset, point(px(0.0), px(1.0)));
    assert_eq!(light[0].blur_radius, px(2.0));
    assert_eq!(light[0].spread_radius, px(0.0));
    assert!(!light[0].inset && (light[0].color.a - 0.10).abs() < 1e-3);
    assert_eq!(light[1].offset, point(px(0.0), px(6.0)));
    assert_eq!(light[1].blur_radius, px(18.0));
    assert_eq!(light[1].spread_radius, px(-2.0));
    assert!(!light[1].inset && (light[1].color.a - 0.08).abs() < 1e-3);
    assert_eq!(light[2].offset, point(px(0.0), px(1.0)));
    assert_eq!(light[2].blur_radius, px(0.0));
    assert!(light[2].inset && (light[2].color.a - 0.70).abs() < 1e-3);

    let dark = shadow_box_shadows(ShadowElevation::SoftSculpted, true);
    assert_eq!(dark.len(), 3);
    assert!(!dark[0].inset && (dark[0].color.a - 0.40).abs() < 1e-3);
    assert_eq!(dark[1].offset, point(px(0.0), px(8.0)));
    assert_eq!(dark[1].blur_radius, px(22.0));
    assert_eq!(dark[1].spread_radius, px(-2.0));
    assert!(!dark[1].inset && (dark[1].color.a - 0.32).abs() < 1e-3);
    assert!(dark[2].inset && (dark[2].color.a - 0.07).abs() < 1e-3);

    let ov_light = soft_sculpted_overlay_shadows(false);
    let ov_dark = soft_sculpted_overlay_shadows(true);
    assert_eq!((ov_light.len(), ov_dark.len()), (4, 4));
    assert_eq!(&ov_light[..3], &light[..]);
    assert_eq!(&ov_dark[..3], &dark[..]);
    assert_eq!(ov_light[3].offset, point(px(0.0), px(18.0)));
    assert_eq!(ov_light[3].blur_radius, px(44.0));
    assert_eq!(ov_light[3].spread_radius, px(-6.0));
    assert!(!ov_light[3].inset && (ov_light[3].color.a - 0.10).abs() < 1e-3);
    assert!(!ov_dark[3].inset && (ov_dark[3].color.a - 0.45).abs() < 1e-3);

    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let ceramic = DesignPreset::ceramic(ThemeMode::Light);
    let ceramic_dark = DesignPreset::ceramic(ThemeMode::Dark);
    let atmo = DesignPreset::atmosphere(ThemeMode::Dark, win11);
    assert_eq!(island_box_shadows(&ceramic.style), light);
    assert_eq!(island_box_shadows(&ceramic_dark.style), dark);
    assert_eq!(
        island_box_shadows(&atmo.style),
        shadow_box_shadows(ShadowElevation::Subtle, true)
    );
}

#[test]
fn font_projection_covers_all_eight_presets_and_hard_offset_shadow() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let sans = SharedString::from(".SystemUIFont");
    let mono = SharedString::from("Consolas");
    let serif = SharedString::from("Georgia");

    assert_eq!(PresetId::ALL.len(), 8);
    for pid in PresetId::ALL {
        let preset = DesignPreset::resolve(DesignConfig::for_preset(pid), win11);
        assert_eq!(preset.style.use_serif_headings, pid == PresetId::Paper);
        assert_eq!(preset.style.use_mono_ui, pid == PresetId::Terminal);

        let ui = select_ui_font(preset.style.use_mono_ui, &sans, &mono);
        let heading = select_heading_font(&preset.style, &sans, &mono, &serif);
        match pid {
            PresetId::Terminal => assert!(ui == mono && heading == mono),
            PresetId::Paper => assert!(ui == sans && heading == serif),
            _ => assert!(ui == sans && heading == sans),
        }
    }

    let both = DesignPreset::builder(PresetId::Terminal)
        .typography_serif(true)
        .build();
    assert_eq!(select_ui_font(both.style.use_mono_ui, &sans, &mono), mono);
    assert_eq!(
        select_heading_font(&both.style, &sans, &mono, &serif),
        serif
    );

    let light = shadow_box_shadows(ShadowElevation::HardOffset, false);
    let dark = shadow_box_shadows(ShadowElevation::HardOffset, true);
    assert_eq!((light.len(), dark.len()), (1, 1));
    assert_eq!(light[0].offset, point(px(3.0), px(3.0)));
    assert_eq!(light[0].blur_radius, px(0.0));
    assert!((light[0].color.a - 1.0).abs() < 1e-4);
    assert!((dark[0].color.a - 0.88).abs() < 0.02);
}
