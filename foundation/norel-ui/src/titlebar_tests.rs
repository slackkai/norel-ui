use gpui_kit::FontWeight;
use norel_design::pal::PlatformCapabilities;
use norel_design::preset::{DesignPreset, SeedColor};
use norel_design::spec::{SurfaceLevel, ThemeMode};

use super::*;

#[test]
fn six_shell_layouts_produce_distinct_titlebar_chrome_specs() {
    use FontWeight as Fw;
    use SurfaceLevel as Sl;

    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let atmo = DesignPreset::atmosphere(ThemeMode::Dark, win11);
    let (low, cnv) = (Sl::Low, Sl::Canvas);
    let chk = |p: &DesignPreset, b: f32, st: bool, sf: bool, lv: Sl, tx: f32, w: Fw, h: f32| {
        let c = titlebar_chrome_spec(p.style.shell_layout, p.style.use_serif_headings);
        let got = (
            c.use_strong_outline,
            c.use_serif_title,
            c.surface_level,
            c.title_weight,
        );
        assert_eq!(got, (st, sf, lv, w));
        assert!((c.bottom_border_px - b).abs() < 1e-4 && (c.title_px - tx).abs() < 1e-4);
        assert!((p.style.spacing.titlebar_height - h).abs() < 1e-4);
    };
    let prec = DesignPreset::precision(ThemeMode::Dark);
    let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);
    let paper = DesignPreset::paper(ThemeMode::Light);
    let tac = DesignPreset::tactile(ThemeMode::Light);
    let swiss = DesignPreset::swiss(ThemeMode::Light);
    chk(&prec, 1.0, false, false, low, 12.0, Fw::BOLD, 32.0);
    chk(&tonal, 0.0, false, false, low, 13.5, Fw::SEMIBOLD, 42.0);
    chk(&paper, 1.0, false, true, cnv, 15.0, Fw::SEMIBOLD, 44.0);
    chk(&atmo, 0.0, false, false, low, 13.5, Fw::MEDIUM, 40.0);
    chk(&tac, 1.0, true, false, low, 12.5, Fw::BOLD, 38.0);
    chk(&swiss, 2.0, true, false, cnv, 14.0, Fw::EXTRA_BOLD, 40.0);
    assert_eq!(atmo.style.surface_bg_for_backdrop(low, false).a, 255);
    assert!(atmo.style.surface_bg_for_backdrop(low, true).a < 255);
}
