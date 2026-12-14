//! Unit tests for [`crate::bars`] layout, slot justification, and scoped token resolution.

use norel_design::pal::PlatformCapabilities;
use norel_design::spec::ThemeMode;

use super::*;

#[test]
fn bar_defaults_and_builders_preserve_slots() {
    let tb = NorelToolbar::default()
        .leading(div())
        .center(div())
        .trailing(div())
        .bordered(false);
    assert!(!tb.bordered);
    assert_eq!(tb.leading.len(), 1);
    assert_eq!(tb.center.len(), 1);
    assert_eq!(tb.trailing.len(), 1);

    let sb = NorelStatusBar::default().leading(div()).trailing(div());
    assert_eq!(sb.leading.len(), 1);
    assert_eq!(sb.trailing.len(), 1);
}

#[test]
fn bar_justify_aligns_single_center_or_trailing_slots_honestly() {
    assert_eq!(resolve_bar_justify(false, false, false), BarJustify::Start);
    assert_eq!(resolve_bar_justify(true, false, false), BarJustify::Start);
    assert_eq!(resolve_bar_justify(false, true, false), BarJustify::Center);
    assert_eq!(resolve_bar_justify(false, false, true), BarJustify::End);
    assert_eq!(resolve_bar_justify(true, false, true), BarJustify::Between);
    assert_eq!(resolve_bar_justify(true, true, false), BarJustify::Between);
    assert_eq!(resolve_bar_justify(false, true, true), BarJustify::Between);
    assert_eq!(resolve_bar_justify(true, true, true), BarJustify::Between);
}

#[test]
fn toolbar_inner_radius_and_scoped_tokens_respect_border_density_and_divergence() {
    assert_eq!(toolbar_inner_radius(8.0, ToolbarBorder::None), 8.0);
    assert_eq!(toolbar_inner_radius(8.0, ToolbarBorder::Bottom1), 8.0);
    assert_eq!(toolbar_inner_radius(8.0, ToolbarBorder::All1), 7.0);
    assert_eq!(toolbar_inner_radius(8.0, ToolbarBorder::All2), 6.0);
    assert_eq!(toolbar_inner_radius(0.5, ToolbarBorder::All2), 0.0);

    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let atmo = DesignPreset::atmosphere(ThemeMode::Dark, win11);
    let paper = DesignPreset::paper(ThemeMode::Light);
    let scoped = NorelScope::from_preset(&paper).with_density(Density::Comfortable);

    let tb_default =
        resolve_toolbar_tokens(&atmo, true, NorelScope::new(), BackdropCapability::Mica);
    assert_eq!(
        tb_default.min_h_px,
        atmo.style.spacing.control_height + 10.0
    );
    assert_eq!(tb_default.fg, rgba_to_hsla(atmo.style.colors.on_surface));
    assert!(tb_default.visual.bg.a < 1.0);

    let tb_scoped = resolve_toolbar_tokens(&atmo, true, scoped, BackdropCapability::Mica);
    assert_eq!(tb_scoped.min_h_px, 48.0);
    assert_eq!(tb_scoped.fg, rgba_to_hsla(paper.style.colors.on_surface));
    assert!((tb_scoped.visual.bg.a - 1.0).abs() < 1e-4);

    let sb_scoped = resolve_status_bar_tokens(&atmo, scoped, BackdropCapability::Mica);
    assert_eq!(sb_scoped.visual.min_h_px, 30.0);
    assert_eq!(
        sb_scoped.fg,
        rgba_to_hsla(paper.style.colors.on_surface_muted)
    );
    assert!((sb_scoped.visual.bg.a - 1.0).abs() < 1e-4);
}

#[test]
fn mode_only_bars_match_the_target_palette_not_the_host() {
    let host = DesignPreset::precision(ThemeMode::Light);
    for mode in [ThemeMode::Dark, ThemeMode::Oled] {
        let target = DesignPreset::precision(mode);
        let scope = NorelScope::new().with_mode(mode);
        let tb = resolve_toolbar_tokens(&host, true, scope, BackdropCapability::Mica);
        let sb = resolve_status_bar_tokens(&host, scope, BackdropCapability::Mica);
        assert_eq!(tb.fg, rgba_to_hsla(target.style.colors.on_surface));
        assert_eq!(sb.fg, rgba_to_hsla(target.style.colors.on_surface_muted));
        let expected =
            resolve_toolbar_tokens(&target, true, NorelScope::new(), BackdropCapability::Opaque);
        assert_eq!(tb.visual.bg, expected.visual.bg);
        assert_eq!(sb.visual.bg, expected.visual.bg);
    }
}
