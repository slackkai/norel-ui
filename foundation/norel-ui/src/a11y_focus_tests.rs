//! Unit tests for [`crate::a11y_focus`] focus ring projections and roving tabindex math.

use gpui_kit::{Keystroke, Modifiers, px};
use norel_design::pal::PlatformCapabilities;
use norel_design::preset::{DesignPreset, SeedColor};
use norel_design::spec::{FocusRingKind, FocusRingSpec, ThemeMode};

use super::*;

fn key(name: &str, modifiers: Modifiers) -> Keystroke {
    Keystroke {
        modifiers,
        key: name.to_string(),
        key_char: None,
    }
}

#[test]
fn focus_ring_box_shadows_projects_all_six_kinds_outset_and_inset() {
    use FocusRingKind as K;
    use ThemeMode as M;
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let cases = [
        (DesignPreset::swiss(M::Light), K::InkDouble, 2),
        (DesignPreset::tactile(M::Light), K::HardwareLock, 2),
        (DesignPreset::atmosphere(M::Dark, win11), K::LuminousHalo, 2),
        (DesignPreset::paper(M::Light), K::EditorialInk, 2),
        (
            DesignPreset::tonal(M::Dark, SeedColor::Indigo),
            K::SoftOffset,
            2,
        ),
        (DesignPreset::ceramic(M::Light), K::SoftOffset, 2),
        (DesignPreset::precision(M::Dark), K::CrispPerimeter, 1),
        (DesignPreset::terminal(M::Dark), K::CrispPerimeter, 1),
    ];

    for (preset, expected_kind, expected_layers) in cases {
        let spec = FocusRingSpec::resolve(&preset.style, &preset.feedback);
        assert_eq!(spec.kind, expected_kind);

        let outset =
            focus_ring_box_shadows(&preset.style, &preset.feedback, FocusRingPlacement::Outset);
        assert_eq!(outset.len(), expected_layers);
        assert!(outset.iter().all(|s| !s.inset));

        match expected_kind {
            K::LuminousHalo => {
                assert_eq!(outset[0].blur_radius, px(spec.halo_blur_px));
                assert_eq!(outset[0].spread_radius, px(spec.halo_spread_px));
                assert_eq!(outset[1].blur_radius, px(0.0));
                assert_eq!(outset[1].spread_radius, px(spec.width_px));
                assert_eq!(outset[1].color, rgba_to_hsla(spec.color));
            }
            K::CrispPerimeter => {
                assert_eq!(outset[0].blur_radius, px(0.0));
                assert_eq!(outset[0].spread_radius, px(spec.width_px));
                assert_eq!(outset[0].color, rgba_to_hsla(spec.color));
            }
            _ => {
                assert_eq!(outset[0].blur_radius, px(0.0));
                assert_eq!(outset[0].spread_radius, px(spec.offset_px + spec.width_px));
                assert_eq!(outset[0].color, rgba_to_hsla(spec.color));
                assert_eq!(outset[1].blur_radius, px(0.0));
                assert_eq!(outset[1].spread_radius, px(spec.offset_px));
                assert_eq!(Some(outset[1].color), spec.gap_color.map(rgba_to_hsla));
            }
        }

        let inset =
            focus_ring_box_shadows(&preset.style, &preset.feedback, FocusRingPlacement::Inset);
        assert_eq!(inset.len(), 1);
        assert!(inset[0].inset && inset[0].blur_radius == px(0.0));
        assert_eq!(inset[0].spread_radius, px(spec.width_px));
        assert_eq!(inset[0].color, rgba_to_hsla(spec.color));
    }

    let mut hidden = DesignPreset::precision(M::Dark);
    hidden.style.show_focus_ring = false;
    for placement in [FocusRingPlacement::Outset, FocusRingPlacement::Inset] {
        assert!(focus_ring_box_shadows(&hidden.style, &hidden.feedback, placement).is_empty());
    }
}

#[test]
fn roving_move_for_key_respects_axis_and_ignores_modifiers() {
    use RovingAxis as A;
    use RovingMove as M;
    let plain = Modifiers::none();
    for (k, axis, want) in [
        ("left", A::Horizontal, Some(M::Prev)),
        ("right", A::Horizontal, Some(M::Next)),
        ("up", A::Horizontal, None),
        ("down", A::Horizontal, None),
        ("up", A::Vertical, Some(M::Prev)),
        ("down", A::Vertical, Some(M::Next)),
        ("left", A::Vertical, None),
        ("right", A::Vertical, None),
        ("left", A::Both, Some(M::Prev)),
        ("up", A::Both, Some(M::Prev)),
        ("right", A::Both, Some(M::Next)),
        ("down", A::Both, Some(M::Next)),
        ("home", A::Horizontal, Some(M::First)),
        ("home", A::Vertical, Some(M::First)),
        ("end", A::Both, Some(M::Last)),
        ("enter", A::Both, None),
    ] {
        assert_eq!(roving_move_for_key(&key(k, plain), axis), want);
    }

    let mods = [
        Modifiers {
            control: true,
            ..plain
        },
        Modifiers { alt: true, ..plain },
        Modifiers {
            shift: true,
            ..plain
        },
        Modifiers {
            platform: true,
            ..plain
        },
        Modifiers {
            function: true,
            ..plain
        },
    ];
    for m in mods {
        assert_eq!(roving_move_for_key(&key("right", m), A::Both), None);
        assert_eq!(roving_move_for_key(&key("home", m), A::Both), None);
    }
}

#[test]
fn roving_step_index_and_tab_stop_skip_disabled_and_handle_wrap() {
    use RovingMove as M;
    let disabled = |i: usize| matches!(i, 1 | 3);
    for (cur, mv, wrap, want) in [
        (0, M::Next, true, Some(2)),
        (2, M::Next, true, Some(4)),
        (4, M::Next, true, Some(0)),
        (4, M::Next, false, None),
        (4, M::Prev, true, Some(2)),
        (0, M::Prev, true, Some(4)),
        (0, M::Prev, false, None),
        (2, M::First, false, Some(0)),
        (2, M::Last, false, Some(4)),
    ] {
        assert_eq!(roving_step_index(cur, 5, disabled, mv, wrap), want);
    }

    let edges = |i: usize| matches!(i, 0 | 3);
    assert_eq!(roving_step_index(2, 4, edges, M::First, false), Some(1));
    assert_eq!(roving_step_index(1, 4, edges, M::Last, false), Some(2));
    assert_eq!(roving_step_index(0, 0, |_| false, M::Next, true), None);
    assert_eq!(roving_step_index(0, 3, |_| true, M::Next, true), None);
    assert_eq!(roving_step_index(0, 3, |_| true, M::First, false), None);

    assert_eq!(roving_tab_stop_index(Some(2), 5, disabled), Some(2));
    assert_eq!(roving_tab_stop_index(Some(1), 5, disabled), Some(0));
    assert_eq!(roving_tab_stop_index(Some(9), 5, disabled), Some(0));
    assert_eq!(roving_tab_stop_index(None, 4, edges), Some(1));
    assert_eq!(roving_tab_stop_index(Some(0), 3, |_| true), None);
    assert_eq!(roving_tab_stop_index(None, 0, |_| false), None);
}
