use norel_design::color::RgbaColor;
use norel_design::pal::PlatformCapabilities;
use norel_design::preset::{DesignConfig, DesignPreset, PresetId, SeedColor};
use norel_design::spec::ThemeMode;

use super::*;

#[test]
fn six_card_styles_resolve_distinct_avatar_and_list_row_tokens() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let presets = [
        DesignPreset::precision(ThemeMode::Dark),
        DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo),
        DesignPreset::paper(ThemeMode::Light),
        DesignPreset::atmosphere(ThemeMode::Dark, win11),
        DesignPreset::tactile(ThemeMode::Light),
        DesignPreset::swiss(ThemeMode::Light),
    ];
    let active_state = ListRowState {
        active: true,
        selected: false,
        secondary_selected: false,
    };
    let want_avatar_r = [6.0_f32, 999.0, 999.0, 999.0, 6.0, 0.0];
    for (preset, r) in presets.iter().zip(want_avatar_r) {
        let av =
            resolve_avatar_visual(&preset.style, NorelScope::new(), BackdropCapability::Opaque);
        assert!((av.radius_px - r).abs() < 1e-5);
        let row = resolve_list_row_visual(
            &preset.style,
            active_state,
            &preset.feedback,
            NorelScope::new(),
            BackdropCapability::Opaque,
        );
        assert!(row.bg.is_some());
    }

    let tactile_row = resolve_list_row_visual(
        &presets[4].style,
        active_state,
        &presets[4].feedback,
        NorelScope::new(),
        BackdropCapability::Opaque,
    );
    assert!(matches!(
        tactile_row.marker,
        RowSelectionMarker::SignalLed(_)
    ));

    let swiss_av = resolve_avatar_visual(
        &presets[5].style,
        NorelScope::new(),
        BackdropCapability::Opaque,
    );
    assert_eq!(swiss_av.shadows.len(), 1);
    assert!(swiss_av.status_radius_px.abs() < 1e-5);
}

fn all_row_states() -> [(&'static str, ListRowState); 8] {
    [
        ("resting", ListRowState::default()),
        (
            "right_click",
            ListRowState {
                active: false,
                selected: false,
                secondary_selected: true,
            },
        ),
        (
            "cursor",
            ListRowState {
                active: false,
                selected: true,
                secondary_selected: false,
            },
        ),
        (
            "cursor_right_click",
            ListRowState {
                active: false,
                selected: true,
                secondary_selected: true,
            },
        ),
        (
            "active",
            ListRowState {
                active: true,
                selected: false,
                secondary_selected: false,
            },
        ),
        (
            "active_right_click",
            ListRowState {
                active: true,
                selected: false,
                secondary_selected: true,
            },
        ),
        (
            "active_cursor",
            ListRowState {
                active: true,
                selected: true,
                secondary_selected: false,
            },
        ),
        (
            "active_cursor_right_click",
            ListRowState {
                active: true,
                selected: true,
                secondary_selected: true,
            },
        ),
    ]
}

fn assert_preset_row_semantics(pid: PresetId, mode: ThemeMode, visuals: &[ListRowVisual; 8]) {
    let [
        resting,
        right_click,
        cursor,
        cursor_rc,
        active,
        active_rc,
        active_cursor,
        active_cursor_rc,
    ] = visuals;

    assert!(resting.bg.is_none() && !resting.title_emphasized);
    assert!(right_click.bg.is_some() && !right_click.title_emphasized);
    assert_eq!(right_click.marker, RowSelectionMarker::None);
    assert!(right_click.context_outline.is_some());

    assert!(cursor.bg.is_some() && cursor.title_emphasized);
    assert!(cursor.border_color.is_some() || cursor.bottom_rule.is_some());
    assert_eq!(cursor.marker, RowSelectionMarker::None);
    assert!(cursor.context_outline.is_none());

    assert!(active.bg.is_some() && active.title_emphasized);
    assert!(active.context_outline.is_none());
    assert!(active_cursor.bg.is_some() && active_cursor.title_emphasized);
    assert_eq!(active.marker, active_cursor.marker);

    // Right-click overlays preserve base fill/marker and nest cleanly inside any outer border.
    for (base, with_rc) in [
        (cursor, cursor_rc),
        (active, active_rc),
        (active_cursor, active_cursor_rc),
    ] {
        assert_eq!(base.bg, with_rc.bg, "{pid:?} {mode:?}: rc changed bg");
        assert_eq!(
            base.marker, with_rc.marker,
            "{pid:?} {mode:?}: rc changed marker"
        );
        let Some(outline) = with_rc.context_outline else {
            panic!("{pid:?} {mode:?}: missing context outline");
        };
        if base.border_color.is_some() && base.border_px > 0.0 {
            assert!(outline.inset_px > base.border_px);
        } else {
            assert!(outline.inset_px.abs() < 1e-5);
        }
    }

    match pid {
        PresetId::Ceramic => assert!(active.top_overlay.is_some()),
        PresetId::Tonal => assert!(active.top_overlay.is_none()),
        PresetId::Swiss => assert!(active.state_layer_tint.is_some()),
        PresetId::Tactile => {
            assert!(matches!(active.marker, RowSelectionMarker::SignalLed(_)));
        }
        PresetId::Precision | PresetId::Terminal | PresetId::Paper | PresetId::Atmosphere => {
            assert!(matches!(active.marker, RowSelectionMarker::LeftBar(_)));
        }
    }
}

#[test]
fn all_eight_presets_distinguish_active_cursor_right_click_and_combined_rows() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let states = all_row_states();

    assert_eq!(PresetId::ALL.len(), 8);
    for pid in PresetId::ALL {
        for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
            let mut cfg = DesignConfig::for_preset(pid);
            cfg.mode = mode;
            let preset = DesignPreset::resolve(cfg, win11);
            let backdrop = preset.style.resolved_backdrop;
            let visuals = states.map(|(_, st)| {
                resolve_list_row_visual(
                    &preset.style,
                    st,
                    &preset.feedback,
                    NorelScope::new(),
                    backdrop,
                )
            });

            // Every state pair is distinct and shares identical corner radius geometry.
            for i in 0..visuals.len() {
                assert!(
                    (visuals[0].radius_px - visuals[i].radius_px).abs() < 1e-5,
                    "{pid:?} {mode:?}: radius shifted for {}",
                    states[i].0
                );
                for j in (i + 1)..visuals.len() {
                    assert_ne!(
                        visuals[i], visuals[j],
                        "{pid:?} {mode:?}: {} == {}",
                        states[i].0, states[j].0
                    );
                }
            }
            assert_preset_row_semantics(pid, mode, &visuals);
        }
    }
}

#[test]
fn list_row_scope_overrides_propagate_to_active_cursor_and_right_click_states() {
    let precision = DesignPreset::precision(ThemeMode::Dark);
    let accent = RgbaColor::from_hex(0xE8_5D_04);
    let scope = NorelScope::new().with_accent(accent).with_radius(10.0);
    let resolve = |st| {
        resolve_list_row_visual(
            &precision.style,
            st,
            &precision.feedback,
            scope,
            BackdropCapability::Opaque,
        )
    };
    let cursor = resolve(ListRowState {
        active: false,
        selected: true,
        secondary_selected: false,
    });
    let right_click = resolve(ListRowState {
        active: false,
        selected: false,
        secondary_selected: true,
    });
    let active = resolve(ListRowState {
        active: true,
        selected: false,
        secondary_selected: false,
    });
    assert!((cursor.radius_px - 10.0).abs() < 1e-5);
    assert!((right_click.radius_px - 10.0).abs() < 1e-5);
    assert!((active.radius_px - 10.0).abs() < 1e-5);
    assert_eq!(
        active.marker,
        RowSelectionMarker::LeftBar(rgba_to_hsla(accent))
    );
    assert_eq!(
        right_click.context_outline.map(|o| o.color),
        Some(color_with_alpha(accent, 0.88))
    );
}

#[test]
fn mode_only_inversion_and_backdrop_fallback_update_avatar_and_list_row_tokens() {
    use crate::scope::resolve_scoped_design;

    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let light_host = DesignPreset::precision(ThemeMode::Light);

    // Light host + mode-only Dark / Oled scope (the reproduced invisible-title scenario).
    for target_mode in [ThemeMode::Dark, ThemeMode::Oled] {
        let expected = DesignPreset::precision(target_mode);
        let scope = NorelScope::new().with_mode(target_mode);
        let resolved = resolve_scoped_design(&light_host, BackdropCapability::Opaque, Some(&scope));
        assert!(!resolved.is_borrowed());
        assert_eq!(resolved.backdrop(), BackdropCapability::Opaque);

        let av = resolve_avatar_visual(&resolved.preset().style, scope, resolved.backdrop());
        assert_eq!(av.fg, rgba_to_hsla(expected.style.colors.on_surface));
        assert_eq!(
            av.bg,
            rgba_to_hsla(expected.style.colors.surfaces.surface_container_high)
        );
        assert_eq!(av.border_color, rgba_to_hsla(expected.style.colors.outline));

        let active_row = resolve_list_row_visual(
            &resolved.preset().style,
            ListRowState {
                active: true,
                selected: false,
                secondary_selected: false,
            },
            &resolved.preset().feedback,
            scope,
            resolved.backdrop(),
        );
        assert_eq!(
            active_row.title_fg,
            rgba_to_hsla(expected.style.colors.on_surface)
        );
        assert_eq!(
            active_row.subtitle_fg,
            rgba_to_hsla(expected.style.colors.on_surface_muted)
        );
        assert_ne!(
            active_row.title_fg,
            rgba_to_hsla(light_host.style.colors.on_surface)
        );
        assert_eq!(
            active_row.marker,
            RowSelectionMarker::LeftBar(rgba_to_hsla(expected.style.colors.primary))
        );
    }

    // Dark Atmosphere Mica host -> Light mode-only scope forces opaque backdrop fallback;
    // non-mutating scope borrows without clone and preserves translucency.
    let atmo_dark = DesignPreset::atmosphere(ThemeMode::Dark, win11);
    let atmo_light = DesignPreset::atmosphere(ThemeMode::Light, win11);
    let flip_light = NorelScope::new().with_mode(ThemeMode::Light);
    let flipped = resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&flip_light));
    assert_eq!(flipped.backdrop(), BackdropCapability::Opaque);
    let flipped_av = resolve_avatar_visual(&flipped.preset().style, flip_light, flipped.backdrop());
    assert!((flipped_av.bg.a - 1.0).abs() < 1e-4);
    assert!((flipped_av.border_color.a - 1.0).abs() < 1e-4);
    assert_eq!(
        flipped_av.fg,
        rgba_to_hsla(atmo_light.style.colors.on_surface)
    );
    let flipped_row = resolve_list_row_visual(
        &flipped.preset().style,
        ListRowState {
            active: true,
            selected: false,
            secondary_selected: false,
        },
        &flipped.preset().feedback,
        flip_light,
        flipped.backdrop(),
    );
    assert!(flipped_row.bg.is_some_and(|bg| (bg.a - 1.0).abs() < 1e-4));

    let radius_only = NorelScope::new().with_radius(12.0);
    let borrowed = resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&radius_only));
    assert!(borrowed.is_borrowed());
    assert_eq!(borrowed.backdrop(), BackdropCapability::Mica);
    let mica_av = resolve_avatar_visual(&borrowed.preset().style, radius_only, borrowed.backdrop());
    assert!(mica_av.bg.a < 1.0);
    assert!(mica_av.border_color.a < 1.0);
}

#[test]
fn explicit_colors_and_border_overrides_apply_to_avatar_and_list_row() {
    use crate::scope::resolve_scoped_design;

    let host = DesignPreset::precision(ThemeMode::Light);
    let custom = DesignPreset::terminal(ThemeMode::Oled).style.colors;
    let color_scope = NorelScope::new().with_colors(custom);
    let resolved = resolve_scoped_design(&host, BackdropCapability::Mica, Some(&color_scope));
    assert_eq!(resolved.backdrop(), BackdropCapability::Opaque);

    let av = resolve_avatar_visual(&resolved.preset().style, color_scope, resolved.backdrop());
    assert_eq!(av.fg, rgba_to_hsla(custom.on_surface));
    assert_eq!(av.bg, rgba_to_hsla(custom.surfaces.surface_container_high));
    assert_eq!(av.border_color, rgba_to_hsla(custom.outline));

    let row = resolve_list_row_visual(
        &resolved.preset().style,
        ListRowState {
            active: true,
            selected: true,
            secondary_selected: true,
        },
        &resolved.preset().feedback,
        color_scope,
        resolved.backdrop(),
    );
    assert_eq!(row.title_fg, rgba_to_hsla(custom.on_surface));
    assert_eq!(row.subtitle_fg, rgba_to_hsla(custom.on_surface_muted));
    assert_eq!(
        row.marker,
        RowSelectionMarker::LeftBar(rgba_to_hsla(custom.primary))
    );
    assert_eq!(
        row.context_outline.map(|o| o.color),
        Some(color_with_alpha(custom.primary, 0.88))
    );

    // Explicit show_border toggles on Avatar, while full-preset Ceramic scope stays borderless.
    let no_border = NorelScope::new().with_border(false);
    let no_border_av = resolve_avatar_visual(&host.style, no_border, BackdropCapability::Opaque);
    assert!(no_border_av.border_px.abs() < 1e-5);

    let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);
    let with_border = NorelScope::new().with_border(true);
    let bordered_tonal_av =
        resolve_avatar_visual(&tonal.style, with_border, BackdropCapability::Opaque);
    assert!((bordered_tonal_av.border_px - 1.0).abs() < 1e-5);

    let ceramic = DesignPreset::ceramic(ThemeMode::Light);
    let ceramic_scope = NorelScope::from_preset(&ceramic);
    let ceramic_resolved =
        resolve_scoped_design(&host, BackdropCapability::Opaque, Some(&ceramic_scope));
    let ceramic_av = resolve_avatar_visual(
        &ceramic_resolved.preset().style,
        ceramic_scope,
        ceramic_resolved.backdrop(),
    );
    assert!(ceramic_av.border_px.abs() < 1e-5);
}
