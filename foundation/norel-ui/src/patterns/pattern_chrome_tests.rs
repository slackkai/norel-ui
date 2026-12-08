use norel_design::preset::{DesignConfig, DesignPreset};

use super::*;

fn style_for(layout: ShellLayoutKind, card: CardStyle) -> StyleSpec {
    let mut style = DesignPreset::resolve_current(DesignConfig::default()).style;
    style.shell_layout = layout;
    style.card_style = card;
    style
}

#[test]
fn chrome_is_concentric_for_every_shell_topology() {
    for layout in ShellLayoutKind::ALL {
        let m = resolve_pattern_chrome(&style_for(layout, CardStyle::HairlineBox));
        let i = m.stage_inset;
        assert!(
            i.top == i.right && i.right == i.bottom && i.bottom == i.left,
            "{layout:?}"
        );
        let expect = (m.shell_radius - m.shell_border - i.top).max(0.0);
        assert!((m.corner_radius - expect).abs() < 1e-6, "{layout:?}");
        if m.shell_radius > 0.0 {
            assert!(m.corner_radius > 0.0, "{layout:?} must round inner corners");
            assert!(
                m.transparent_root,
                "{layout:?} must inherit the shell surface"
            );
        } else {
            assert!(m.corner_radius.abs() < 1e-6 && m.stage_inset == PatternInset::default());
        }
    }
    let tonal = resolve_pattern_chrome(&style_for(
        ShellLayoutKind::TonalBlocks,
        CardStyle::BorderlessTonal,
    ));
    assert_eq!((tonal.corner_radius, tonal.panel_gap), (12.0, 8.0));
    assert!(!tonal.show_chrome_dividers && tonal.divider_width.abs() < 1e-6);
    let island = resolve_pattern_chrome(&style_for(
        ShellLayoutKind::FloatingIsland,
        CardStyle::SpecularGlass,
    ));
    assert_eq!(island.corner_radius, 8.0);
    let chassis = resolve_pattern_chrome(&style_for(
        ShellLayoutKind::HardwareChassis,
        CardStyle::BeveledChassis,
    ));
    assert_eq!(chassis.corner_radius, 4.0);
    let swiss = resolve_pattern_chrome(&style_for(
        ShellLayoutKind::SwissGrid,
        CardStyle::HardOffsetCard,
    ));
    assert!(swiss.show_chrome_dividers && swiss.divider_width == 2.0);
}

#[test]
fn corner_sets_compose_and_gate() {
    assert_eq!(
        PatternCorners::TOP_LEFT.union(PatternCorners::BOTTOM_LEFT),
        PatternCorners::LEFT
    );
    assert_eq!(
        PatternCorners::TOP.union(PatternCorners::BOTTOM),
        PatternCorners::ALL
    );
    assert_eq!(PatternCorners::RIGHT.when(false), PatternCorners::NONE);
    assert_eq!(PatternCorners::RIGHT.when(true), PatternCorners::RIGHT);
    assert_eq!(PatternCorners::default(), PatternCorners::NONE);
    assert!((ease_out_cubic(1.0) - 1.0).abs() < 1e-6 && ease_out_cubic(0.0).abs() < 1e-6);
}
