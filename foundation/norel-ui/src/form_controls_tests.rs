//! Unit tests for [`crate::form_controls`] field, checkbox, and radio geometry.

use norel_design::pal::{BackdropCapability, PlatformCapabilities};
use norel_design::preset::{DesignPreset, SeedColor};
use norel_design::spec::ThemeMode;

use super::*;
use crate::form_controls_style::resolve_radio_visual;

#[test]
fn field_and_checkbox_builders_and_six_style_geometry_match_contract() {
    let field = NorelField::new("Workspace Name", div())
        .required(true)
        .helper("Visible in the titlebar.")
        .optional_error(Some("Name is required.".into()));
    assert!(field.required);
    assert_eq!(field.helper.as_deref(), Some("Visible in the titlebar."));
    assert_eq!(field.error.as_deref(), Some("Name is required."));

    let cb = NorelCheckbox::new("cb-test")
        .checked(false)
        .indeterminate(true)
        .label("Select all")
        .description("Includes hidden files");
    assert!(!cb.checked && cb.indeterminate);
    assert_eq!(cb.label.as_deref(), Some("Select all"));

    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let presets = [
        (DesignPreset::precision(ThemeMode::Dark), 3.0_f32),
        (DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo), 6.0),
        (DesignPreset::paper(ThemeMode::Light), 2.0),
        (DesignPreset::atmosphere(ThemeMode::Dark, win11), 5.0),
        (DesignPreset::tactile(ThemeMode::Light), 4.0),
        (DesignPreset::swiss(ThemeMode::Light), 0.0),
    ];
    for (preset, want_r) in &presets {
        let v = resolve_checkbox_visual(
            &preset.style,
            true,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );
        assert!((v.radius_px - *want_r).abs() < 1e-5);
        let r = resolve_radio_visual(
            &preset.style,
            true,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );
        assert!(r.outer_px >= 16.0);
    }
    let swiss = resolve_checkbox_visual(
        &presets[5].0.style,
        false,
        NorelScope::new(),
        BackdropCapability::Opaque,
    );
    assert!((swiss.border_px - 2.0).abs() < 1e-5 && swiss.shadows.len() == 1);
}

#[test]
fn radio_group_builders_and_color_lerp_preserve_contract() {
    let group = NorelRadioGroup::new(
        "rg-test",
        vec![
            NorelRadioOption::new("system", "System").description("Follows OS setting"),
            NorelRadioOption::new("manual", "Manual").disabled(true),
        ],
        "system",
    )
    .horizontal()
    .aria_label("Theme mode");
    let _ = group;

    let red = gpui_kit::red();
    let blue = gpui_kit::blue();
    assert_eq!(lerp_hsla(red, blue, 0.0), red);
    assert_eq!(lerp_hsla(red, blue, 1.0), blue);
    let fade_in = lerp_hsla(gpui_kit::Hsla::transparent_black(), blue.alpha(0.8), 0.5);
    assert!((fade_in.a - 0.4).abs() < 1e-4 && (fade_in.h - blue.h).abs() < 1e-4);
    assert!(lerp_opt_hsla(None, Some(blue), 0.0).is_none());
    assert!((lerp_opt_hsla(None, Some(blue), 0.5).map_or(0.0, |c| c.a) - 0.5).abs() < 1e-4);
}
