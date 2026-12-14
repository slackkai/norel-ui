use std::collections::HashSet;

use gpui_kit::{Length, Overflow, TextOverflow, WhiteSpace, relative};
use norel_design::pal::PlatformCapabilities;
use norel_design::preset::{DesignConfig, DesignPreset, PresetId};
use norel_design::spec::{CardStyle, ThemeMode};

use crate::a11y_focus::{RovingMove, roving_step_index};
use crate::color_picker::hsla_to_rgba;
use crate::theme_bridge::{MIN_TEXT_CONTRAST, rgba_to_hsla};

use super::render::{
    TAB_BADGE_MAX_WIDTH_RATIO, TAB_OBSERVER_BORDERS, build_tab_badge, build_tab_badge_label,
    build_tab_label, build_tab_led, build_tab_shell, render_tab_active_overlay, tab_item_a11y,
};
use super::*;

#[test]
fn tab_builders_preserve_items_badges_and_overrides() {
    let item = NorelTabItem::new("files", "Files")
        .icon(IconName::FolderOpen)
        .badge("12")
        .disabled(true);
    assert_eq!(item.id.as_ref(), "files");
    assert_eq!(item.badge.as_deref(), Some("12"));
    assert!(item.icon.is_some() && item.disabled);

    let tabs = NorelTabs::new("tabs-demo", vec![item], "files")
        .tab_style(TabStyle::Pill)
        .size(NorelButtonSize::Small);
    assert_eq!(tabs.tab_style, TabStyle::Pill);
    assert_eq!(tabs.size, NorelButtonSize::Small);
}

#[test]
fn underline_text_contrasts_on_canvas_and_panel_without_recoloring_the_indicator() {
    let caps = PlatformCapabilities::windows_runtime(26_100, false, true);
    for pid in PresetId::ALL {
        for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
            let mut config = DesignConfig::for_preset(pid);
            config.mode = mode;
            let style = DesignPreset::resolve(config, caps).style;
            let c = &style.colors;
            let bgs = [c.surfaces.surface, c.surfaces.surface_container];
            for kind in [TabStyle::Underline, TabStyle::Auto] {
                let v = resolve_tabs_visual(kind, style.card_style, &style, None, false);
                if v.resolved != TabStyle::Underline {
                    continue;
                }
                let fg = hsla_to_rgba(v.active_fg);
                for bg in bgs {
                    let ratio = fg.composite_over(bg).contrast_ratio(bg);
                    assert!(ratio >= MIN_TEXT_CONTRAST, "{pid:?}/{mode:?}: {ratio}");
                }
                assert_eq!(v.active_bottom_bar, Some(rgba_to_hsla(c.primary)));
                if style.card_style == CardStyle::HardOffsetCard {
                    assert_eq!(fg, c.on_surface);
                } else if bgs
                    .iter()
                    .all(|&bg| c.primary.contrast_ratio(bg) >= MIN_TEXT_CONTRAST)
                {
                    assert_eq!(fg, c.primary);
                }
            }
        }
    }
}

#[test]
fn underline_text_uses_the_scoped_surface_and_visible_accent_contrast() {
    let style = DesignPreset::precision(ThemeMode::Dark).style;
    let c = &style.colors;
    for level in [
        SurfaceLevel::Canvas,
        SurfaceLevel::High,
        SurfaceLevel::Highest,
    ] {
        let bg = c.surfaces.at(level);
        for accent in [bg, c.on_surface.with_alpha(24), c.on_surface] {
            let scope = NorelScope::new()
                .with_surface_level(level)
                .with_accent(accent);
            let v = resolve_tabs_visual(
                TabStyle::Auto,
                style.card_style,
                &style,
                Some(&scope),
                false,
            );
            let fg = hsla_to_rgba(v.active_fg);
            assert!(fg.composite_over(bg).contrast_ratio(bg) >= MIN_TEXT_CONTRAST);
            assert_eq!(v.active_bottom_bar, Some(rgba_to_hsla(accent)));
            assert_eq!(fg == accent, accent == c.on_surface);
        }
    }
}

#[test]
fn tab_roving_navigation_skips_disabled_and_wraps() {
    let disabled = [true, false, true, false];
    assert_eq!(roving_tab_stop_index(Some(0), 4, |i| disabled[i]), Some(1));
    assert_eq!(roving_tab_stop_index(Some(3), 4, |i| disabled[i]), Some(3));
    assert_eq!(roving_tab_stop_index(Some(0), 4, |_| true), None);
    assert_eq!(
        roving_step_index(1, 4, |i| disabled[i], RovingMove::Next, true),
        Some(3)
    );
    assert_eq!(
        roving_step_index(1, 4, |i| disabled[i], RovingMove::Prev, true),
        Some(3)
    );
    assert_eq!(
        roving_step_index(3, 4, |i| disabled[i], RovingMove::First, true),
        Some(1)
    );
    assert_eq!(
        roving_step_index(1, 4, |i| disabled[i], RovingMove::Last, true),
        Some(3)
    );
    assert_eq!(
        roving_step_index(0, 4, |_| true, RovingMove::Next, true),
        None
    );
}

fn collect_tab_keys(parent: &ElementId, ids: &[&str]) -> Vec<(ElementId, ElementId, usize)> {
    let mut keys = ScopedItemKeys::new(parent, TAB_ITEM_NS, TAB_FOCUS_NS, ids.len());
    let mut seen: Vec<SharedString> = Vec::with_capacity(ids.len());
    let mut out = Vec::with_capacity(ids.len());
    for &raw in ids {
        let id = SharedString::from(raw.to_owned());
        let triple = keys.next_keys(&id, &seen, |s| s);
        seen.push(id);
        out.push(triple);
    }
    out
}

#[test]
fn tab_keys_stay_stable_across_reorders_and_avoid_duplicate_or_namespace_collisions() {
    let parent = ElementId::from("editor-tabs");
    let initial = collect_tab_keys(&parent, &["overview", "files", "settings"]);
    let reordered = collect_tab_keys(&parent, &["settings", "intro", "overview", "files"]);

    assert_eq!(initial[0].0, reordered[2].0);
    assert_eq!(initial[0].1, reordered[2].1);
    assert_eq!(initial[1].0, reordered[3].0);
    assert_eq!(initial[1].1, reordered[3].1);
    assert_eq!(initial[2].0, reordered[0].0);
    assert_eq!(initial[2].1, reordered[0].1);

    let glide_key = ElementId::from((parent.clone(), "h-indicator-glide"));
    let adversarial = [
        "dup",
        "dup",
        "dup",
        "dup-1",
        "dup#1",
        "1",
        "",
        "h-indicator-glide",
        TAB_ITEM_NS,
        TAB_FOCUS_NS,
    ];
    let generated = collect_tab_keys(&parent, &adversarial);
    assert_eq!(generated[0].2, 0);
    assert_eq!(generated[1].2, 1);
    assert_eq!(generated[2].2, 2);
    assert_eq!(generated[3].2, 0);

    let mut all_keys = HashSet::new();
    assert!(all_keys.insert(glide_key));
    for (el_id, focus_key, _) in &generated {
        assert!(all_keys.insert(el_id.clone()));
        assert!(all_keys.insert(focus_key.clone()));
    }

    let p_a = ElementId::from("tabs-a");
    let p_b = ElementId::from("tabs");
    let k_a = collect_tab_keys(&p_a, &["b"]);
    let k_b = collect_tab_keys(&p_b, &["a-b"]);
    assert_ne!(k_a[0].0, k_b[0].0);
    assert_ne!(k_a[0].1, k_b[0].1);

    let large_ids: Vec<String> = (0..40)
        .map(|i| {
            if i % 10 == 0 {
                "shared".into()
            } else {
                format!("tab-{i}")
            }
        })
        .collect();
    let large_refs: Vec<&str> = large_ids.iter().map(String::as_str).collect();
    let large_keys = collect_tab_keys(&parent, &large_refs);
    let unique_focus: HashSet<ElementId> = large_keys.iter().map(|(_, f, _)| f.clone()).collect();
    assert_eq!(unique_focus.len(), 40);
    assert_eq!(large_keys[0].2, 0);
    assert_eq!(large_keys[10].2, 1);
    assert_eq!(large_keys[20].2, 2);
    assert_eq!(large_keys[30].2, 3);
}

#[test]
fn narrow_long_tab_label_truncates_while_preserving_natural_width_and_full_a11y_name() {
    let preset = DesignPreset::precision(ThemeMode::Dark);
    let metrics = resolve_tab_metrics(NorelButtonSize::Auto, &preset, None);
    let visual = resolve_tabs_visual(
        TabStyle::Pill,
        CardStyle::HairlineBox,
        &preset.style,
        None,
        false,
    );

    let mut shell = build_tab_shell(ElementId::from("long-tab"), metrics, &visual, true);
    let shell_style = shell.style();
    assert_eq!(shell_style.size.width, None);
    assert_eq!(
        shell_style.min_size.width,
        Some(Length::Definite(px(0.0).into()))
    );
    assert_eq!(
        shell_style.max_size.width,
        Some(Length::Definite(relative(1.0)))
    );
    assert_ne!(shell_style.flex_shrink, Some(0.0));

    let long_label =
        SharedString::from("Workspace Diagnostics And Long Running Build Telemetry Overview Panel");
    let mut label_el = build_tab_label(long_label.clone(), true, metrics, &visual, None);
    let label_style = label_el.style();
    assert_eq!(
        label_style.min_size.width,
        Some(Length::Definite(px(0.0).into()))
    );
    assert_eq!(label_style.flex_shrink, Some(1.0));
    assert_eq!(label_style.overflow.x, Some(Overflow::Hidden));
    assert_eq!(label_style.text.white_space, Some(WhiteSpace::Nowrap));
    assert!(matches!(
        label_style.text.text_overflow,
        Some(TextOverflow::Truncate(_))
    ));

    let a11y = tab_item_a11y(long_label.clone(), true, 0, 3);
    assert_eq!(a11y.role, Some(Role::Tab));
    assert_eq!(a11y.label, Some(long_label));
    assert_eq!(a11y.selected, Some(true));
    assert_eq!(a11y.position, Some((1, 3)));
}

#[test]
fn tab_active_state_preserves_shell_geometry_and_glide_border_contract() {
    let preset = DesignPreset::precision(ThemeMode::Dark);
    let metrics = resolve_tab_metrics(NorelButtonSize::Medium, &preset, None);
    let cards = [
        CardStyle::HairlineBox,
        CardStyle::BorderlessTonal,
        CardStyle::EditorialRule,
        CardStyle::SpecularGlass,
        CardStyle::BeveledChassis,
        CardStyle::HardOffsetCard,
    ];

    assert_eq!(TAB_OBSERVER_BORDERS, (0.0, 0.0));

    for card in cards {
        for style in TabStyle::ALL {
            let visual = resolve_tabs_visual(style, card, &preset.style, None, false);
            let mut inactive = build_tab_shell(ElementId::from("t"), metrics, &visual, false);
            let mut settled = build_tab_shell(ElementId::from("t"), metrics, &visual, true);
            let (is, ss) = (inactive.style(), settled.style());

            assert_eq!(is.border_widths, ss.border_widths);
            assert_eq!(is.border_widths.top, None);
            assert_eq!(is.border_widths.right, None);
            assert_eq!(is.border_widths.bottom, None);
            assert_eq!(is.border_widths.left, None);
            assert_eq!(is.padding, ss.padding);
            assert_eq!(is.size.height, ss.size.height);

            let expects_overlay = visual.active_border.is_some()
                || visual.active_bottom_bar.is_some()
                || visual.active_top_rim.is_some();
            assert_eq!(
                render_tab_active_overlay(&visual).is_some(),
                expects_overlay
            );
            if let Some(led) = visual.active_led {
                let (mut off, mut on) = (build_tab_led(false, led), build_tab_led(true, led));
                assert_eq!(off.style().size, on.style().size);
                assert_eq!(off.style().flex_shrink, Some(0.0));
                assert!(off.style().background.is_none() && on.style().background.is_some());
            }
        }
    }
}

#[test]
fn tab_badge_shrinks_within_relative_bound_truncates_internally_without_outer_clipping() {
    let preset = DesignPreset::precision(ThemeMode::Dark);
    let metrics = resolve_tab_metrics(NorelButtonSize::Auto, &preset, None);
    let long_badge = SharedString::from("999999+ Unbounded Status Notification Counter");
    let short_badge = SharedString::from("24");
    let cards = [
        CardStyle::HairlineBox,
        CardStyle::BorderlessTonal,
        CardStyle::EditorialRule,
        CardStyle::SpecularGlass,
        CardStyle::BeveledChassis,
        CardStyle::HardOffsetCard,
    ];

    const { assert!(TAB_BADGE_MAX_WIDTH_RATIO > 0.0 && TAB_BADGE_MAX_WIDTH_RATIO < 0.5) };

    for card in cards {
        for style in TabStyle::ALL {
            let visual = resolve_tabs_visual(style, card, &preset.style, None, false);
            for active in [false, true] {
                let mut badge =
                    build_tab_badge(long_badge.clone(), active, metrics.font_px, &visual);
                let bs = badge.style();
                assert_eq!(bs.flex_shrink, Some(1.0));
                assert_eq!(bs.min_size.width, None);
                assert_eq!(
                    bs.max_size.width,
                    Some(Length::Definite(relative(TAB_BADGE_MAX_WIDTH_RATIO)))
                );
                assert_eq!(bs.overflow.x, None);
                assert_eq!(bs.overflow.y, None);

                let mut inner =
                    build_tab_badge_label(short_badge.clone(), active, metrics.font_px, &visual);
                let is = inner.style();
                assert_eq!(is.min_size.width, Some(Length::Definite(px(0.0).into())));
                assert_eq!(is.max_size.width, Some(Length::Definite(relative(1.0))));
                assert_eq!(is.flex_shrink, Some(1.0));
                assert_eq!(is.overflow.x, Some(Overflow::Hidden));
                assert_eq!(is.text.white_space, Some(WhiteSpace::Nowrap));
                assert!(matches!(
                    is.text.text_overflow,
                    Some(TextOverflow::Truncate(_))
                ));
            }
        }
    }

    let item = NorelTabItem::new("diag", "Diagnostics Overview")
        .icon(IconName::Palette)
        .badge(long_badge);
    let a11y = tab_item_a11y(item.label.clone(), true, 1, 2);
    assert_eq!(a11y.role, Some(Role::Tab));
    assert_eq!(a11y.label.as_deref(), Some("Diagnostics Overview"));
    assert_eq!(a11y.selected, Some(true));
    assert_eq!(a11y.position, Some((2, 2)));
}
