use norel_design::pal::PlatformCapabilities;
use norel_design::preset::{DesignPreset, SeedColor};
use norel_design::spec::ThemeMode;

use super::*;

#[test]
fn rail_widths_and_paddings_follow_preset_spacing_without_hardcoding() {
    use NavStyle as N;
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let prec = DesignPreset::precision(ThemeMode::Dark);
    let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);
    let paper = DesignPreset::paper(ThemeMode::Light);
    let atmo = DesignPreset::atmosphere(ThemeMode::Dark, win11);
    let tactile = DesignPreset::tactile(ThemeMode::Light);
    let swiss = DesignPreset::swiss(ThemeMode::Light);

    for (nav, st, exp, col) in [
        (N::ExpandedSidebar, &prec.style, 196.0_f32, 52.0_f32),
        (N::TonalNavRail, &tonal.style, 80.0, 80.0),
        (N::EditorialNav, &paper.style, 212.0, 52.0),
        (N::FloatingGlassRail, &atmo.style, 204.0, 56.0),
        (N::HardwareRail, &tactile.style, 208.0, 54.0),
        (N::GridIndex, &swiss.style, 216.0, 56.0),
    ] {
        assert!((resolve_rail_width(nav, false, st) - exp).abs() < 1e-4);
        assert!((resolve_rail_width(nav, true, st) - col).abs() < 1e-4);
    }
    let gpad = rail_padding(N::FloatingGlassRail, false, &atmo.style);
    assert!((gpad.left - 8.0).abs() < 1e-4 && (gpad.top - 8.0).abs() < 1e-4);
    let spad = rail_padding(N::GridIndex, false, &swiss.style);
    assert!(spad.left.abs() < 1e-4 && spad.right.abs() < 1e-4);

    let (t0, sp) = (Instant::now(), prec.motion.spring_move);
    let mut ws = RailWidthState::at(N::ExpandedSidebar, 196.0, t0);
    let eq = ws.step(N::ExpandedSidebar, 196.0, sp, false, t0);
    assert_eq!(eq, (196.0, false));
    assert!(ws.step(N::ExpandedSidebar, 52.0, sp, false, t0).1);
    let sw = ws.step(N::EditorialNav, 212.0, sp, false, t0);
    assert_eq!(sw, (212.0, false));
}

#[test]
fn nav_item_a11y_always_names_tab_with_one_based_position() {
    let active = nav_item_a11y(SharedString::from("Settings"), true, 2, 5);
    assert_eq!(active.role, Some(Role::Tab));
    assert_eq!(active.label.as_deref(), Some("Settings"));
    assert_eq!(active.selected, Some(true));
    assert_eq!(active.position, Some((3, 5)));

    let idle = nav_item_a11y(SharedString::from("Home"), false, 0, 5);
    assert_eq!(idle.role, Some(Role::Tab));
    assert_eq!(idle.label.as_deref(), Some("Home"));
    assert_eq!(idle.selected, Some(false));
    assert_eq!(idle.position, Some((1, 5)));

    assert_eq!(roving_tab_stop_index(Some(2), 5, |_| false), Some(2));
    assert_eq!(roving_tab_stop_index(None, 5, |_| false), Some(0));
    assert_eq!(roving_tab_stop_index(None, 0, |_| false), None);
}
