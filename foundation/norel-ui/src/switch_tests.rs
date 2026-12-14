//! Targeted behavioral unit tests for [`crate::switch::NorelSwitch`] unified scoped rendering.

use norel_design::color::RgbaColor;
use norel_design::pal::{BackdropCapability, PlatformCapabilities};
use norel_design::preset::DesignPreset;
use norel_design::spec::{NorelScope, SurfaceLevel, SwitchStyle, ThemeMode};

use super::*;
use crate::scope::resolve_scoped_design;

fn win11_caps() -> PlatformCapabilities {
    PlatformCapabilities::windows_runtime(26_100, false, true)
}

#[test]
fn unscoped_and_non_mutating_switch_borrows_preset_and_tracks_mica_to_opaque() {
    let atmo_dark = DesignPreset::atmosphere(ThemeMode::Dark, win11_caps());
    let accent = RgbaColor::from_hex(0x38_BD_F8);
    let accent_scope = NorelScope::new().with_accent(accent);

    let mica_none = resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, None);
    assert!(mica_none.is_borrowed());
    let mica_off = resolve_switch_tokens(false, false, false, None, None, None, &mica_none);
    let mica_on = resolve_switch_tokens(true, false, true, None, None, None, &mica_none);
    assert_eq!(mica_off.resolved_style, SwitchStyle::FrostedGlass);
    assert!(mica_off.visuals.track_bg.a < 1.0);
    assert_eq!(
        mica_off.visuals.track_bg,
        rgba_to_hsla(mica_none.surface_bg(SurfaceLevel::High))
    );
    assert!((mica_off.visuals.track_border.a - 0.55).abs() < 1e-4);
    assert!((mica_on.visuals.track_bg.a - 0.80).abs() < 1e-4);
    assert!(mica_off.focus_ring_shadows.is_empty());
    assert!(!mica_on.focus_ring_shadows.is_empty());

    let mica_accent =
        resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&accent_scope));
    assert!(mica_accent.is_borrowed());
    let accented = resolve_switch_tokens(
        true,
        false,
        true,
        None,
        None,
        Some(&accent_scope),
        &mica_accent,
    );
    assert_eq!(accented.accent, accent);
    assert_eq!(accented.visuals.track_bg, color_with_alpha(accent, 0.80));
    assert_eq!(accented.focus_ring_color, color_with_alpha(accent, 0.55));

    let opaque_none = resolve_scoped_design(&atmo_dark, BackdropCapability::Opaque, None);
    assert!(opaque_none.is_borrowed());
    let op_off = resolve_switch_tokens(false, false, false, None, None, None, &opaque_none);
    let op_on = resolve_switch_tokens(true, false, false, None, None, None, &opaque_none);
    assert!((op_off.visuals.track_bg.a - 1.0).abs() < 1e-4);
    assert_eq!(
        op_off.visuals.track_bg,
        rgba_to_hsla(
            atmo_dark
                .style
                .colors
                .surfaces
                .at(SurfaceLevel::High)
                .with_alpha(255)
        )
    );
    assert!((op_off.visuals.track_border.a - 0.90).abs() < 1e-4);
    assert!((op_on.visuals.track_bg.a - 0.94).abs() < 1e-4);
}

#[test]
fn mode_only_dark_to_light_scope_switches_frosted_glass_focus_and_text_with_opaque_fallback() {
    let caps = win11_caps();
    let atmo_dark = DesignPreset::atmosphere(ThemeMode::Dark, caps);
    let atmo_light = DesignPreset::atmosphere(ThemeMode::Light, caps);

    let light_scope = NorelScope::new().with_mode(ThemeMode::Light);
    let dark_to_light =
        resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&light_scope));
    assert_eq!(dark_to_light.backdrop(), BackdropCapability::Opaque);

    let off = resolve_switch_tokens(
        false,
        false,
        true,
        None,
        None,
        Some(&light_scope),
        &dark_to_light,
    );
    let on = resolve_switch_tokens(
        true,
        false,
        true,
        None,
        None,
        Some(&light_scope),
        &dark_to_light,
    );
    let disabled = resolve_switch_tokens(
        false,
        true,
        true,
        None,
        None,
        Some(&light_scope),
        &dark_to_light,
    );

    let light_high = atmo_light
        .style
        .colors
        .surfaces
        .at(SurfaceLevel::High)
        .with_alpha(255);
    assert_eq!(off.visuals.track_bg, rgba_to_hsla(light_high));
    assert!((off.visuals.track_bg.a - 1.0).abs() < 1e-4);
    assert_eq!(
        off.visuals.track_border,
        color_with_alpha(atmo_light.style.colors.outline, 0.90)
    );
    assert_eq!(
        off.visuals.thumb_bg,
        rgba_to_hsla(RgbaColor::from_hex(0xFF_FF_FF))
    );
    assert_eq!(
        on.visuals.track_bg,
        color_with_alpha(atmo_light.style.colors.primary, 0.94)
    );
    assert_eq!(
        off.label_fg,
        rgba_to_hsla(atmo_light.style.colors.on_surface)
    );
    assert_eq!(
        disabled.label_fg,
        rgba_to_hsla(atmo_light.style.colors.on_surface_muted)
    );
    assert!(disabled.focus_ring_shadows.is_empty());
    assert_eq!(
        off.focus_ring_color,
        color_with_alpha(atmo_light.style.colors.primary, 0.55)
    );
    assert_eq!(
        off.focus_ring_shadows.last().map(|s| s.color),
        Some(rgba_to_hsla(atmo_light.style.colors.primary))
    );
}

#[test]
fn mode_only_light_to_dark_scope_switches_frosted_glass_focus_and_text_with_opaque_fallback() {
    let caps = win11_caps();
    let atmo_dark = DesignPreset::atmosphere(ThemeMode::Dark, caps);
    let atmo_light = DesignPreset::atmosphere(ThemeMode::Light, caps);

    let dark_scope = NorelScope::new().with_mode(ThemeMode::Dark);
    let light_to_dark =
        resolve_scoped_design(&atmo_light, BackdropCapability::Mica, Some(&dark_scope));
    assert_eq!(light_to_dark.backdrop(), BackdropCapability::Opaque);

    let dark_off = resolve_switch_tokens(
        false,
        false,
        true,
        None,
        None,
        Some(&dark_scope),
        &light_to_dark,
    );
    let dark_high = atmo_dark
        .style
        .colors
        .surfaces
        .at(SurfaceLevel::High)
        .with_alpha(255);
    assert_eq!(dark_off.visuals.track_bg, rgba_to_hsla(dark_high));
    assert!((dark_off.visuals.track_bg.a - 1.0).abs() < 1e-4);
    assert_eq!(
        dark_off.visuals.thumb_bg,
        rgba_to_hsla(RgbaColor::from_hex(0xE2_E9_F7))
    );
    assert_eq!(
        dark_off.label_fg,
        rgba_to_hsla(atmo_dark.style.colors.on_surface)
    );
    assert_eq!(
        dark_off.focus_ring_shadows.last().map(|s| s.color),
        Some(rgba_to_hsla(atmo_dark.style.colors.primary))
    );
}

#[test]
fn explicit_color_scope_drives_frosted_glass_focus_ring_and_label_under_mica() {
    let atmo_dark = DesignPreset::atmosphere(ThemeMode::Dark, win11_caps());
    let paper_light = DesignPreset::paper(ThemeMode::Light);
    let color_scope = NorelScope::new().with_colors(paper_light.style.colors);

    let resolved = resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&color_scope));
    assert_eq!(resolved.backdrop(), BackdropCapability::Opaque);

    let off = resolve_switch_tokens(
        false,
        false,
        true,
        None,
        None,
        Some(&color_scope),
        &resolved,
    );
    let on = resolve_switch_tokens(
        true,
        false,
        false,
        None,
        None,
        Some(&color_scope),
        &resolved,
    );
    let expected_high = paper_light
        .style
        .colors
        .surfaces
        .at(SurfaceLevel::High)
        .with_alpha(255);
    assert_eq!(off.resolved_style, SwitchStyle::FrostedGlass);
    assert_eq!(off.visuals.track_bg, rgba_to_hsla(expected_high));
    assert!((off.visuals.track_bg.a - 1.0).abs() < 1e-4);
    assert_eq!(
        off.visuals.track_border,
        color_with_alpha(paper_light.style.colors.outline, 0.90)
    );
    assert_eq!(
        on.visuals.track_bg,
        color_with_alpha(paper_light.style.colors.primary, 0.94)
    );
    assert_eq!(
        off.label_fg,
        rgba_to_hsla(paper_light.style.colors.on_surface)
    );
    assert_eq!(
        off.focus_ring_shadows.last().map(|s| s.color),
        Some(rgba_to_hsla(paper_light.style.colors.primary))
    );
    assert_eq!(
        off.focus_ring_color,
        color_with_alpha(paper_light.style.colors.primary, 0.55)
    );
}
