use std::collections::HashSet;

use gpui_kit::{Length, Overflow, TextOverflow, Toggled, WhiteSpace, px, relative};
use norel_design::preset::DesignPreset;
use norel_design::spec::{CardStyle, ThemeMode};

use crate::a11y_focus::{RovingMove, roving_step_index};

use super::render::{
    COMPACT_ITEM_MAX_SHARE_FACTOR, SEGMENT_OBSERVER_BORDERS, build_segment_label,
    build_segment_led, build_segment_shell, compact_content, compact_item_max_width_fraction,
    render_segment_active_overlay, segment_item_a11y,
};
use super::*;

#[test]
fn segment_builders_preserve_contract_and_defaults() {
    let item = NorelSegmentItem::new("grid", "Grid")
        .icon(IconName::LayoutDashboard)
        .disabled(true);
    assert_eq!(item.value.as_ref(), "grid");
    assert_eq!(item.label.as_ref(), "Grid");
    assert!(item.icon.is_some() && item.disabled);

    let control = NorelSegmentedControl::new("seg-test", vec![item], "grid")
        .small()
        .full_width(false)
        .disabled(true);
    assert_eq!(control.size, NorelSegmentSize::Small);
    assert!(!control.full_width && control.disabled);
}

#[test]
fn segment_roving_tab_stop_and_wrap_skip_disabled() {
    let disabled = [false, true, false];
    assert_eq!(roving_tab_stop_index(Some(2), 3, |i| disabled[i]), Some(2));
    assert_eq!(roving_tab_stop_index(Some(1), 3, |i| disabled[i]), Some(0));
    assert_eq!(roving_tab_stop_index(Some(0), 3, |_| true), None);

    assert_eq!(
        roving_step_index(0, 3, |i| disabled[i], RovingMove::Next, true),
        Some(2)
    );
    assert_eq!(
        roving_step_index(2, 3, |i| disabled[i], RovingMove::Next, true),
        Some(0)
    );
    assert_eq!(
        roving_step_index(0, 3, |i| disabled[i], RovingMove::Prev, true),
        Some(2)
    );
    assert_eq!(
        roving_step_index(2, 3, |i| disabled[i], RovingMove::First, true),
        Some(0)
    );
    assert_eq!(
        roving_step_index(0, 3, |i| disabled[i], RovingMove::Last, true),
        Some(2)
    );
    assert_eq!(
        roving_step_index(0, 3, |_| true, RovingMove::Next, true),
        None
    );
}

fn collect_seg_keys(parent: &ElementId, vals: &[&str]) -> Vec<(ElementId, ElementId, usize)> {
    let mut keys = ScopedItemKeys::new(parent, SEG_ITEM_NS, SEG_FOCUS_NS, vals.len());
    let mut seen: Vec<SharedString> = Vec::with_capacity(vals.len());
    let mut out = Vec::with_capacity(vals.len());
    for &raw in vals {
        let val = SharedString::from(raw.to_owned());
        let triple = keys.next_keys(&val, &seen, |s| s);
        seen.push(val);
        out.push(triple);
    }
    out
}

#[test]
fn segment_keys_stay_stable_across_reorders_and_avoid_duplicate_or_namespace_collisions() {
    let parent = ElementId::from("view-mode");
    let initial = collect_seg_keys(&parent, &["day", "week", "month"]);
    let reordered = collect_seg_keys(&parent, &["month", "hour", "day", "week"]);

    assert_eq!(initial[0].0, reordered[2].0);
    assert_eq!(initial[0].1, reordered[2].1);
    assert_eq!(initial[1].0, reordered[3].0);
    assert_eq!(initial[1].1, reordered[3].1);
    assert_eq!(initial[2].0, reordered[0].0);
    assert_eq!(initial[2].1, reordered[0].1);

    let glide_key = ElementId::from((parent.clone(), "h-indicator-glide"));
    let adversarial = [
        "list",
        "list",
        "list",
        "list-1",
        "list#1",
        "1",
        "",
        "h-indicator-glide",
        SEG_ITEM_NS,
        SEG_FOCUS_NS,
    ];
    let generated = collect_seg_keys(&parent, &adversarial);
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

    let p_a = ElementId::from("seg-a");
    let p_b = ElementId::from("seg");
    let k_a = collect_seg_keys(&p_a, &["b"]);
    let k_b = collect_seg_keys(&p_b, &["a-b"]);
    assert_ne!(k_a[0].0, k_b[0].0);
    assert_ne!(k_a[0].1, k_b[0].1);

    let large_vals: Vec<String> = (0..38)
        .map(|i| {
            if i % 9 == 0 {
                "dup".into()
            } else {
                format!("seg-{i}")
            }
        })
        .collect();
    let large_refs: Vec<&str> = large_vals.iter().map(String::as_str).collect();
    let large_keys = collect_seg_keys(&parent, &large_refs);
    let unique_focus: HashSet<ElementId> = large_keys.iter().map(|(_, f, _)| f.clone()).collect();
    assert_eq!(unique_focus.len(), 38);
    assert_eq!(large_keys[0].2, 0);
    assert_eq!(large_keys[9].2, 1);
    assert_eq!(large_keys[18].2, 2);
}

#[test]
fn segment_narrow_full_width_false_and_long_labels_shrink_while_preserving_a11y() {
    let preset = DesignPreset::precision(ThemeMode::Dark);
    let metrics = resolve_segment_metrics(NorelSegmentSize::Auto, &preset, None);
    let visual = resolve_segmented_visual(CardStyle::HairlineBox, &preset.style, None, false);

    let mut compact_track =
        build_segment_track_shell(ElementId::from("compact"), false, false, &visual);
    let ct = compact_track.style();
    assert_eq!(ct.size.width, None);
    assert_eq!(ct.min_size.width, Some(Length::Definite(px(0.0).into())));
    assert_eq!(ct.max_size.width, Some(Length::Definite(relative(1.0))));
    assert_ne!(ct.flex_shrink, Some(0.0));

    let mut full_track = build_segment_track_shell(ElementId::from("full"), true, false, &visual);
    let ft = full_track.style();
    assert_eq!(ft.size.width, Some(Length::Definite(relative(1.0))));
    assert_eq!(ft.min_size.width, Some(Length::Definite(px(0.0).into())));

    let mut compact_item = build_segment_shell(
        ElementId::from("seg-c"),
        (0, 3),
        false,
        false,
        metrics,
        &visual,
    );
    let ci = compact_item.style();
    assert_eq!(ci.min_size.width, Some(Length::Definite(px(0.0).into())));
    assert_eq!(
        ci.max_size.width,
        Some(Length::Definite(relative(
            COMPACT_ITEM_MAX_SHARE_FACTOR / 3.0
        )))
    );
    assert_eq!(ci.flex_grow, None);
    assert_ne!(ci.flex_shrink, Some(0.0));
    assert_eq!(ci.overflow.x, None);

    let mut full_item = build_segment_shell(
        ElementId::from("seg-f"),
        (0, 3),
        true,
        false,
        metrics,
        &visual,
    );
    let fi = full_item.style();
    assert_eq!(fi.min_size.width, Some(Length::Definite(px(0.0).into())));
    assert_eq!(fi.max_size.width, None);
    assert_eq!(fi.flex_grow, Some(1.0));

    let long_label =
        SharedString::from("Detailed Side-By-Side Split Comparison With Telemetry Metrics");
    let mut label_el = build_segment_label(long_label.clone(), true, metrics, &visual);
    let ls = label_el.style();
    assert_eq!(ls.min_size.width, Some(Length::Definite(px(0.0).into())));
    assert_eq!(ls.flex_shrink, Some(1.0));
    assert_eq!(ls.overflow.x, Some(Overflow::Hidden));
    assert_eq!(ls.text.white_space, Some(WhiteSpace::Nowrap));
    assert!(matches!(
        ls.text.text_overflow,
        Some(TextOverflow::Truncate(_))
    ));

    let a11y = segment_item_a11y(long_label.clone(), true, 1, 3);
    assert_eq!(a11y.role, Some(Role::RadioButton));
    assert_eq!(a11y.label, Some(long_label));
    assert_eq!(a11y.toggled, Some(Toggled::True));
    assert_eq!(a11y.position, Some((2, 3)));
}

#[test]
fn segment_active_state_preserves_shell_geometry_and_glide_border_contract() {
    let preset = DesignPreset::precision(ThemeMode::Dark);
    let metrics = resolve_segment_metrics(NorelSegmentSize::Medium, &preset, None);
    let cards = [
        CardStyle::HairlineBox,
        CardStyle::BorderlessTonal,
        CardStyle::EditorialRule,
        CardStyle::SpecularGlass,
        CardStyle::BeveledChassis,
        CardStyle::HardOffsetCard,
    ];

    assert_eq!(SEGMENT_OBSERVER_BORDERS, (0.0, 0.0));

    for card in cards {
        let visual = resolve_segmented_visual(card, &preset.style, None, false);
        for full_width in [false, true] {
            for idx in [0, 1] {
                let mut inactive = build_segment_shell(
                    ElementId::from("s"),
                    (idx, 2),
                    full_width,
                    false,
                    metrics,
                    &visual,
                );
                let mut settled = build_segment_shell(
                    ElementId::from("s"),
                    (idx, 2),
                    full_width,
                    true,
                    metrics,
                    &visual,
                );
                let (is, ss) = (inactive.style(), settled.style());

                assert_eq!(is.border_widths, ss.border_widths);
                assert_eq!(is.border_widths.top, None);
                assert_eq!(is.border_widths.right, None);
                assert_eq!(is.border_widths.bottom, None);
                if idx > 0 && visual.item_divider.is_some() {
                    assert!(is.border_widths.left.is_some());
                } else {
                    assert_eq!(is.border_widths.left, None);
                }
                assert_eq!(is.padding, ss.padding);
                assert_eq!(is.size.height, ss.size.height);
            }
        }

        let expects_overlay = visual.active_border.is_some()
            || visual.active_bottom_bar.is_some()
            || visual.active_top_rim.is_some();
        assert_eq!(
            render_segment_active_overlay(&visual).is_some(),
            expects_overlay
        );
        if let Some(led) = visual.active_led {
            let (mut off, mut on) = (build_segment_led(false, led), build_segment_led(true, led));
            assert_eq!(off.style().size, on.style().size);
            assert_eq!(off.style().flex_shrink, Some(0.0));
            assert!(off.style().background.is_none() && on.style().background.is_some());
        }
    }
}

#[test]
fn compact_spacing_yields_before_text_without_changing_natural_padding() {
    let preset = DesignPreset::precision(ThemeMode::Light);
    let visual = resolve_segmented_visual(CardStyle::HairlineBox, &preset.style, None, false);
    for size in [
        NorelSegmentSize::XSmall,
        NorelSegmentSize::Auto,
        NorelSegmentSize::Large,
    ] {
        let m = resolve_segment_metrics(size, &preset, None);
        let mut shell = build_segment_shell("key".into(), (0, 3), false, true, m, &visual);
        let mut content = compact_content(build_segment_label("OK".into(), true, m, &visual), m);
        let style = content.style();
        assert_eq!(shell.style().padding.left, Some(px(2.0).into()));
        assert_eq!(style.margin.left, Some(px(m.pad_x - 2.0).into()));
        assert_eq!(style.margin.left, style.margin.right);
        assert_eq!(style.flex_shrink, Some(0.0));
        assert_eq!(style.max_size.width, Some(Length::Definite(relative(1.0))));
        assert!(matches!(
            style.text.text_overflow,
            Some(TextOverflow::Truncate(_))
        ));
        let mut full = build_segment_shell("full".into(), (0, 3), true, true, m, &visual);
        assert_eq!(full.style().padding.left, Some(px(m.pad_x).into()));
    }
}

#[test]
fn compact_item_cap_bounds_long_labels_while_preserving_single_item_and_full_width() {
    assert_eq!(compact_item_max_width_fraction(0), None);
    assert_eq!(compact_item_max_width_fraction(1), None);

    let mut prev = 1.0_f32;
    for total in 2..=8 {
        let Some(ratio) = compact_item_max_width_fraction(total) else {
            panic!("multi-item compact track must have a proportional cap");
        };
        let equal_share = 1.0 / total as f32;
        assert!(ratio > equal_share && ratio < prev);
        assert!(ratio < 1.0);
        prev = ratio;
    }

    let preset = DesignPreset::precision(ThemeMode::Light);
    let metrics = resolve_segment_metrics(NorelSegmentSize::Auto, &preset, None);
    let visual = resolve_segmented_visual(CardStyle::HairlineBox, &preset.style, None, false);

    let mut single_compact = build_segment_shell(
        ElementId::from("solo"),
        (0, 1),
        false,
        true,
        metrics,
        &visual,
    );
    assert_eq!(single_compact.style().max_size.width, None);
    assert_eq!(single_compact.style().flex_grow, None);

    let mut three_compact = build_segment_shell(
        ElementId::from("tri"),
        (1, 3),
        false,
        false,
        metrics,
        &visual,
    );
    let ts = three_compact.style();
    assert_eq!(ts.min_size.width, Some(Length::Definite(px(0.0).into())));
    assert_eq!(
        ts.max_size.width,
        Some(Length::Definite(relative(
            COMPACT_ITEM_MAX_SHARE_FACTOR / 3.0
        )))
    );
    assert_eq!(ts.flex_grow, None);
    assert_ne!(ts.flex_shrink, Some(0.0));
    assert_eq!(ts.overflow.x, None);
    assert_eq!(ts.overflow.y, None);

    let mut three_full = build_segment_shell(
        ElementId::from("tri-fw"),
        (1, 3),
        true,
        false,
        metrics,
        &visual,
    );
    let fs = three_full.style();
    assert_eq!(fs.flex_grow, Some(1.0));
    assert_eq!(fs.max_size.width, None);
}
