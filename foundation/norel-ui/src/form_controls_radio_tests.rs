//! Targeted behavioral unit tests for [`crate::form_controls_radio::NorelRadioGroup`]
//! unified scoped rendering and stable value-based option/focus/spring identity.

use std::collections::HashSet;

use norel_design::color::RgbaColor;
use norel_design::pal::{BackdropCapability, PlatformCapabilities};
use norel_design::preset::DesignPreset;
use norel_design::spec::{NorelScope, SurfaceLevel, ThemeMode};

use super::*;
use crate::scope::resolve_scoped_design;

fn win11_caps() -> PlatformCapabilities {
    PlatformCapabilities::windows_runtime(26_100, false, true)
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct IdentitySnapshot {
    value: SharedString,
    occurrence: usize,
    option_id: ElementId,
    focus_id: ElementId,
    spring_id: ElementId,
    hover_group: SharedString,
}

fn collect_identities(
    parent_id: &ElementId,
    options: &[NorelRadioOption],
) -> Vec<IdentitySnapshot> {
    let (mut item_keys, spring_ns) = radio_key_generators(parent_id, options.len());
    let mut out: Vec<IdentitySnapshot> = Vec::with_capacity(options.len());
    for opt in options {
        let (option_id, focus_id, occurrence) =
            item_keys.next_keys(&opt.value, &out, |s: &IdentitySnapshot| &s.value);
        out.push(IdentitySnapshot {
            value: opt.value.clone(),
            occurrence,
            option_id,
            focus_id,
            spring_id: spring_ns.key(&opt.value, occurrence),
            hover_group: radio_hover_group(parent_id, &opt.value, occurrence),
        });
    }
    out
}

#[test]
fn unscoped_and_non_mutating_radio_borrows_preset_and_tracks_mica_to_opaque() {
    let atmo_dark = DesignPreset::atmosphere(ThemeMode::Dark, win11_caps());
    let accent = RgbaColor::from_hex(0x38_BD_F8);
    let accent_scope = NorelScope::new().with_accent(accent);

    let mica = resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, None);
    assert!(mica.is_borrowed());
    let mica_tokens = resolve_radio_tokens(None, true, &mica);
    assert!(mica_tokens.visuals.0.bg.a < 1.0);
    assert!(mica_tokens.visuals.0.hover_bg.a < 1.0);
    assert!(mica_tokens.visuals.0.border_color.a < 1.0);
    assert!(!mica_tokens.focus_ring.is_empty());

    let accented_design =
        resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&accent_scope));
    assert!(accented_design.is_borrowed());
    let accented = resolve_radio_tokens(Some(&accent_scope), false, &accented_design);
    assert_eq!(accented.visuals.1.dot_color, rgba_to_hsla(accent));
    assert!(accented.focus_ring.is_empty());

    let opaque = resolve_scoped_design(&atmo_dark, BackdropCapability::Opaque, None);
    assert!(opaque.is_borrowed());
    let opaque_tokens = resolve_radio_tokens(None, false, &opaque);
    assert!((opaque_tokens.visuals.0.bg.a - 1.0).abs() < 1e-4);
    assert!((opaque_tokens.visuals.0.hover_bg.a - 1.0).abs() < 1e-4);
    assert!((opaque_tokens.visuals.0.border_color.a - 1.0).abs() < 1e-4);
}

#[test]
fn mode_only_scopes_switch_radio_visuals_focus_and_copy_with_opaque_fallback() {
    let caps = win11_caps();
    let atmo_dark = DesignPreset::atmosphere(ThemeMode::Dark, caps);
    let atmo_light = DesignPreset::atmosphere(ThemeMode::Light, caps);

    // Dark Mica host -> Light mode-only scope
    let light_scope = NorelScope::new().with_mode(ThemeMode::Light);
    let dark_to_light =
        resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&light_scope));
    assert_eq!(dark_to_light.backdrop(), BackdropCapability::Opaque);

    let lt = resolve_radio_tokens(Some(&light_scope), true, &dark_to_light);
    let light_low = atmo_light
        .style
        .colors
        .surfaces
        .at(SurfaceLevel::Low)
        .with_alpha(255);
    assert_eq!(lt.visuals.0.bg, rgba_to_hsla(light_low));
    assert!((lt.visuals.0.bg.a - 1.0).abs() < 1e-4);
    assert_eq!(
        lt.visuals.0.border_color,
        rgba_to_hsla(atmo_light.style.colors.outline)
    );
    assert_eq!(
        lt.visuals.1.dot_color,
        rgba_to_hsla(atmo_light.style.colors.primary)
    );
    assert_eq!(
        lt.on_surface,
        rgba_to_hsla(atmo_light.style.colors.on_surface)
    );
    assert_eq!(
        lt.on_surface_muted,
        rgba_to_hsla(atmo_light.style.colors.on_surface_muted)
    );
    assert_eq!(
        lt.focus_ring.last().map(|s| s.color),
        Some(rgba_to_hsla(atmo_light.style.colors.primary))
    );

    // Light Mica host -> Dark mode-only scope
    let dark_scope = NorelScope::new().with_mode(ThemeMode::Dark);
    let light_to_dark =
        resolve_scoped_design(&atmo_light, BackdropCapability::Mica, Some(&dark_scope));
    assert_eq!(light_to_dark.backdrop(), BackdropCapability::Opaque);

    let dk = resolve_radio_tokens(Some(&dark_scope), true, &light_to_dark);
    let dark_low = atmo_dark
        .style
        .colors
        .surfaces
        .at(SurfaceLevel::Low)
        .with_alpha(255);
    assert_eq!(dk.visuals.0.bg, rgba_to_hsla(dark_low));
    assert!((dk.visuals.0.bg.a - 1.0).abs() < 1e-4);
    assert_eq!(
        dk.on_surface,
        rgba_to_hsla(atmo_dark.style.colors.on_surface)
    );
    assert_eq!(
        dk.focus_ring.last().map(|s| s.color),
        Some(rgba_to_hsla(atmo_dark.style.colors.primary))
    );
}

#[test]
fn explicit_color_and_cross_preset_scopes_force_opaque_and_unify_radio_tokens() {
    let atmo_dark = DesignPreset::atmosphere(ThemeMode::Dark, win11_caps());
    let paper_light = DesignPreset::paper(ThemeMode::Light);
    let tactile_dark = DesignPreset::tactile(ThemeMode::Dark);

    // Explicit color override under Mica host
    let color_scope = NorelScope::new().with_colors(paper_light.style.colors);
    let colored = resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&color_scope));
    assert_eq!(colored.backdrop(), BackdropCapability::Opaque);

    let ct = resolve_radio_tokens(Some(&color_scope), true, &colored);
    let paper_low = paper_light
        .style
        .colors
        .surfaces
        .at(SurfaceLevel::Low)
        .with_alpha(255);
    assert_eq!(ct.visuals.0.bg, rgba_to_hsla(paper_low));
    assert!((ct.visuals.0.bg.a - 1.0).abs() < 1e-4);
    assert_eq!(
        ct.visuals.1.dot_color,
        rgba_to_hsla(paper_light.style.colors.primary)
    );
    assert_eq!(
        ct.on_surface,
        rgba_to_hsla(paper_light.style.colors.on_surface)
    );
    assert_eq!(
        ct.on_surface_muted,
        rgba_to_hsla(paper_light.style.colors.on_surface_muted)
    );
    assert_eq!(
        ct.focus_ring.last().map(|s| s.color),
        Some(rgba_to_hsla(paper_light.style.colors.primary))
    );

    // Cross-preset scope under Mica host (Tactile dark inside Atmosphere dark)
    let tac_scope = NorelScope::from_preset(&tactile_dark);
    let tac_resolved =
        resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&tac_scope));
    assert_eq!(tac_resolved.backdrop(), BackdropCapability::Opaque);

    let tt = resolve_radio_tokens(Some(&tac_scope), true, &tac_resolved);
    let tac_lowest = tactile_dark
        .style
        .colors
        .surfaces
        .at(SurfaceLevel::Lowest)
        .with_alpha(255);
    assert_eq!(tt.visuals.0.bg, rgba_to_hsla(tac_lowest));
    assert!((tt.visuals.0.bg.a - 1.0).abs() < 1e-4);
    assert_eq!(
        tt.on_surface,
        rgba_to_hsla(tactile_dark.style.colors.on_surface)
    );
    assert_eq!(
        tt.focus_ring.first().map(|s| s.color),
        Some(rgba_to_hsla(tactile_dark.style.colors.primary))
    );
}

#[test]
fn only_first_matching_radio_is_checked_and_duplicates_do_not_emit_changes() {
    let selected = SharedString::from("dup");
    let options = [
        NorelRadioOption::new("dup", "First"),
        NorelRadioOption::new("other", "Another value"),
        NorelRadioOption::new("dup", "Second"),
    ];
    let states: Vec<_> = collect_identities(&ElementId::from("group"), &options)
        .iter()
        .map(|snap| RovingSelection::for_item(&snap.value, &selected, snap.occurrence))
        .collect();
    assert_eq!(
        states,
        [
            RovingSelection::Active,
            RovingSelection::Other,
            RovingSelection::Duplicate
        ]
    );
}

#[test]
fn radio_identities_stay_stable_across_reorder_and_insertion() {
    let parent = ElementId::from("theme-radio-group");
    let before = vec![
        NorelRadioOption::new("alpha", "Alpha"),
        NorelRadioOption::new("beta", "Beta"),
        NorelRadioOption::new("gamma", "Gamma"),
    ];
    let reordered = vec![
        NorelRadioOption::new("zero", "Zero"),
        NorelRadioOption::new("gamma", "Gamma"),
        NorelRadioOption::new("alpha", "Alpha"),
        NorelRadioOption::new("beta", "Beta"),
    ];

    let ids_before = collect_identities(&parent, &before);
    let ids_after = collect_identities(&parent, &reordered);

    for snap in &ids_before {
        let matched = ids_after.iter().find(|other| other.value == snap.value);
        assert_eq!(matched, Some(snap));
    }
}

#[test]
fn radio_identities_prevent_duplicate_delimiter_and_cross_parent_collisions() {
    let parent_a = ElementId::from("group-a");
    let parent_b = ElementId::from("group-b");

    let tricky = vec![
        NorelRadioOption::new("dup", "Dup 0"),
        NorelRadioOption::new("dup", "Dup 1"),
        NorelRadioOption::new("dup-1", "Literal dup-1"),
        NorelRadioOption::new("dup#1", "Literal dup#1"),
        NorelRadioOption::new("dup", "Dup 2"),
        NorelRadioOption::new("focus", "Literal focus"),
        NorelRadioOption::new("spring", "Literal spring"),
        NorelRadioOption::new("opt", "Literal opt"),
        NorelRadioOption::new("", "Empty 0"),
        NorelRadioOption::new("", "Empty 1"),
    ];

    let ids_a = collect_identities(&parent_a, &tricky);
    let ids_b = collect_identities(&parent_b, &tricky);

    let mut all_element_ids = HashSet::new();
    let mut all_hover_groups = HashSet::new();
    for snap in ids_a.iter().chain(ids_b.iter()) {
        assert!(all_element_ids.insert(snap.option_id.clone()));
        assert!(all_element_ids.insert(snap.focus_id.clone()));
        assert!(all_element_ids.insert(snap.spring_id.clone()));
        assert!(all_hover_groups.insert(snap.hover_group.clone()));
    }
    assert_eq!(all_element_ids.len(), 3 * (ids_a.len() + ids_b.len()));
    assert_eq!(all_hover_groups.len(), ids_a.len() + ids_b.len());

    // Large list (> 32 items) exercises HashMap occurrence tracking and remains collision-free.
    let mut large = Vec::with_capacity(40);
    for i in 0..40 {
        large.push(NorelRadioOption::new(
            format!("opt-{}", i % 10),
            format!("Opt {i}"),
        ));
    }
    let large_ids = collect_identities(&parent_a, &large);
    let mut large_set = HashSet::new();
    for snap in &large_ids {
        assert!(large_set.insert(snap.option_id.clone()));
        assert!(large_set.insert(snap.focus_id.clone()));
        assert!(large_set.insert(snap.spring_id.clone()));
    }
    assert_eq!(large_set.len(), 3 * large.len());
    assert_eq!(large_ids[0].occurrence, 0);
    assert_eq!(large_ids[10].occurrence, 1);
    assert_eq!(large_ids[20].occurrence, 2);
    assert_eq!(large_ids[30].occurrence, 3);
}
