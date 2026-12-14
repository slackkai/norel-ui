use std::collections::HashSet;

use gpui_kit::component::{Disableable, IconName, Selectable};
use gpui_kit::{
    CursorStyle, ElementId, Length, Overflow, Role, SharedString, StyleRefinement, Styled as _,
    TextOverflow, WhiteSpace, px, relative,
};
use norel_design::color::RgbaColor;
use norel_design::pal::{BackdropCapability, PlatformCapabilities};
use norel_design::preset::DesignPreset;
use norel_design::spec::{NorelScope, ThemeMode};

use super::list_row::{apply_row_shell_style, list_row_needs_ui_font, resolve_list_row_tokens};
use super::{
    CRUMB_FOCUS_NS, CRUMB_ITEM_NS, NorelBreadcrumb, NorelBreadcrumbItem, NorelListRow,
    breadcrumb_has_clickable_items, build_breadcrumb_root, build_crumb_shell, crumb_a11y_props,
    crumb_hover_colors, crumb_item_clickable, render_crumb_label, resolve_breadcrumb_visual,
};
use crate::a11y_focus::{FocusRingPlacement, ScopedItemKeys, focus_ring_box_shadows};
use crate::data_primitives_style::{ListRowState, RowSelectionMarker};
use crate::feedback::NorelFeedbackLayer;
use crate::scope::resolve_scoped_design;
use crate::theme_bridge::{color_with_alpha, rgba_to_hsla};

#[test]
fn breadcrumb_and_list_row_builders_and_traits_work() {
    let crumbs = NorelBreadcrumb::new(
        "bc-test",
        vec![
            NorelBreadcrumbItem::new("root", "Workspace").icon(IconName::Folder),
            NorelBreadcrumbItem::new("ui", "norel-ui"),
        ],
    )
    .separator("›");
    assert_eq!(crumbs.items.len(), 2);
    assert_eq!(crumbs.separator.as_ref(), "›");

    let row = NorelListRow::new("row-1", "Design Tokens")
        .subtitle("8 languages · 312 WCAG proofs")
        .active(true)
        .selected(true);
    assert!(row.active && row.is_active() && row.selected && !row.disabled);
    assert_eq!(
        row.subtitle.as_deref(),
        Some("8 languages · 312 WCAG proofs")
    );

    fn mark_selected<T: Selectable>(item: T) -> T {
        let item = item.secondary_selected(true).selected(true);
        assert!(item.is_selected());
        item
    }

    fn apply_upstream_list_flags<T: Selectable>(item: T, cursor: bool, right_clicked: bool) -> T {
        item.selected(cursor).secondary_selected(right_clicked)
    }

    fn mark_disabled<T: Disableable>(item: T) -> T {
        item.disabled(true)
    }

    let trait_row = mark_disabled(mark_selected(NorelListRow::new("row-2", "Alice Chen")));
    assert!(!trait_row.is_active());
    assert!(trait_row.is_selected());
    assert!(trait_row.secondary_selected);
    assert!(trait_row.disabled);

    // Upstream ListState::render_list_item overwrites Selectable::selected/secondary_selected,
    // which must preserve the stable active record flag.
    let active_row = apply_upstream_list_flags(
        NorelListRow::new("row-3", "Lin Wei").active(true),
        false,
        true,
    );
    assert!(active_row.is_active());
    assert!(!active_row.is_selected());
    assert!(active_row.secondary_selected);
}

#[test]
fn mode_inversion_updates_breadcrumb_and_list_row_colors_focus_ring_and_backdrop() {
    let light_host = DesignPreset::precision(ThemeMode::Light);
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);

    for target_mode in [ThemeMode::Dark, ThemeMode::Oled] {
        let expected = DesignPreset::precision(target_mode);
        let scope = NorelScope::new().with_mode(target_mode);
        let resolved = resolve_scoped_design(&light_host, BackdropCapability::Opaque, Some(&scope));
        assert!(!resolved.is_borrowed());

        let bc = resolve_breadcrumb_visual(&resolved, scope, true);
        assert_eq!(bc.fg, rgba_to_hsla(expected.style.colors.on_surface));
        assert_ne!(bc.fg, rgba_to_hsla(light_host.style.colors.on_surface));
        assert_eq!(
            bc.muted,
            rgba_to_hsla(expected.style.colors.on_surface_muted)
        );
        assert_eq!(
            bc.separator_fg,
            color_with_alpha(expected.style.colors.on_surface_muted, 0.65)
        );
        assert_eq!(bc.hover_fg, rgba_to_hsla(expected.style.colors.primary));
        assert_eq!(
            bc.ring,
            focus_ring_box_shadows(
                &expected.style,
                &expected.feedback,
                FocusRingPlacement::Inset
            )
        );

        let row = resolve_list_row_tokens(
            &resolved,
            ListRowState {
                active: true,
                selected: true,
                secondary_selected: true,
            },
            scope,
            true,
        );
        assert_eq!(
            row.visual.title_fg,
            rgba_to_hsla(expected.style.colors.on_surface)
        );
        assert_ne!(
            row.visual.title_fg,
            rgba_to_hsla(light_host.style.colors.on_surface)
        );
        assert_eq!(
            row.visual.marker,
            RowSelectionMarker::LeftBar(rgba_to_hsla(expected.style.colors.primary))
        );
        assert!(row.visual.context_outline.is_some());
        assert_eq!(
            row.ring,
            focus_ring_box_shadows(
                &expected.style,
                &expected.feedback,
                FocusRingPlacement::Inset
            )
        );
    }

    // Dark Mica host + Light mode-only scope forces opaque fallback; non-mutating scope borrows.
    let atmo_dark = DesignPreset::atmosphere(ThemeMode::Dark, win11);
    let flip_light = NorelScope::new().with_mode(ThemeMode::Light);
    let flipped = resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&flip_light));
    assert_eq!(flipped.backdrop(), BackdropCapability::Opaque);
    let flipped_row = resolve_list_row_tokens(
        &flipped,
        ListRowState {
            active: true,
            selected: false,
            secondary_selected: false,
        },
        flip_light,
        false,
    );
    assert!(flipped_row.ring.is_empty());
    assert!(
        flipped_row
            .visual
            .bg
            .is_some_and(|bg| (bg.a - 1.0).abs() < 1e-4)
    );

    let accent_only = NorelScope::new().with_accent(RgbaColor::from_hex(0x38_BD_F8));
    let borrowed = resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&accent_only));
    assert!(borrowed.is_borrowed());
    let borrowed_bc = resolve_breadcrumb_visual(&borrowed, accent_only, true);
    assert_eq!(
        borrowed_bc.hover_fg,
        rgba_to_hsla(RgbaColor::from_hex(0x38_BD_F8))
    );
}

#[test]
fn explicit_colors_and_instance_styled_overrides_apply_to_breadcrumb_and_list_row() {
    let light_host = DesignPreset::precision(ThemeMode::Light);
    let explicit = DesignPreset::terminal(ThemeMode::Oled).style.colors;
    let scope = NorelScope::new().with_colors(explicit).with_mono_ui(true);
    let resolved = resolve_scoped_design(&light_host, BackdropCapability::Mica, Some(&scope));
    assert_eq!(resolved.backdrop(), BackdropCapability::Opaque);

    let bc = resolve_breadcrumb_visual(&resolved, scope, true);
    assert_eq!(bc.fg, rgba_to_hsla(explicit.on_surface));
    assert_eq!(bc.muted, rgba_to_hsla(explicit.on_surface_muted));
    assert_eq!(bc.hover_fg, rgba_to_hsla(explicit.primary));
    assert!(!bc.ring.is_empty());

    let custom_fg = rgba_to_hsla(RgbaColor::from_hex(0xFF_AA_00));
    let custom_bg = rgba_to_hsla(RgbaColor::from_hex(0x11_22_33));
    let mut host_style = StyleRefinement {
        background: Some(custom_bg.into()),
        ..Default::default()
    };
    host_style.text.color = Some(custom_fg);
    host_style.text.font_family = Some(SharedString::from("InstanceFont"));

    let mut bc_root = build_breadcrumb_root(
        ElementId::from("bc-styled"),
        &bc,
        Some(SharedString::from("Consolas")),
        &host_style,
    );
    let bc_style = bc_root.style();
    assert_eq!(bc_style.background, Some(custom_bg.into()));
    assert_eq!(bc_style.text.color, Some(custom_fg));
    assert_eq!(bc_style.text.font_family.as_deref(), Some("InstanceFont"));

    // ListRow scoped mono_ui + instance Styled priority.
    assert!(list_row_needs_ui_font(
        Some(&scope),
        &StyleRefinement::default()
    ));
    assert!(!list_row_needs_ui_font(Some(&scope), &host_style));
    assert!(!list_row_needs_ui_font(
        Some(&NorelScope::new().with_mode(ThemeMode::Dark)),
        &StyleRefinement::default()
    ));

    let row_tokens = resolve_list_row_tokens(
        &resolved,
        ListRowState {
            active: true,
            selected: false,
            secondary_selected: false,
        },
        scope,
        true,
    );
    assert_eq!(
        row_tokens.visual.title_fg,
        rgba_to_hsla(explicit.on_surface)
    );
    let mut row_layer = apply_row_shell_style(
        NorelFeedbackLayer::new("row-styled"),
        &row_tokens.visual,
        row_tokens.min_h,
        false,
        Some(SharedString::from("Consolas")),
        &host_style,
    );
    let rs = row_layer.style();
    assert_eq!(rs.background, Some(custom_bg.into()));
    assert_eq!(rs.text.color, Some(custom_fg));
    assert_eq!(rs.text.font_family.as_deref(), Some("InstanceFont"));
}

#[test]
fn breadcrumb_long_segment_truncates_cleanly_while_preserving_full_a11y_label() {
    let long_text = SharedString::from(
        "多语言超长面包屑节点名称 VeryLongUnbrokenWorkspaceDirectorySegmentNameForEllipsis",
    );
    let a11y_last = crumb_a11y_props(&long_text, true);
    assert_eq!(a11y_last.role, Some(Role::Link));
    assert_eq!(a11y_last.label.as_ref(), Some(&long_text));
    assert_eq!(a11y_last.selected, Some(true));

    let a11y_ancestor = crumb_a11y_props(&long_text, false);
    assert_eq!(a11y_ancestor.label.as_ref(), Some(&long_text));
    assert_eq!(a11y_ancestor.selected, None);

    let mut label = render_crumb_label(long_text);
    let ls = label.style();
    assert_eq!(ls.min_size.width, Some(Length::Definite(px(0.0).into())));
    assert_eq!(ls.max_size.width, Some(Length::Definite(relative(1.0))));
    assert_eq!(ls.overflow.x, Some(Overflow::Hidden));
    assert_eq!(ls.overflow.y, Some(Overflow::Hidden));
    assert_eq!(ls.text.white_space, Some(WhiteSpace::Nowrap));
    assert!(matches!(
        ls.text.text_overflow,
        Some(TextOverflow::Truncate(_))
    ));
    assert_eq!(ls.flex_grow, None);

    let preset = DesignPreset::precision(ThemeMode::Dark);
    let resolved = resolve_scoped_design(&preset, BackdropCapability::Opaque, None);
    let visual = resolve_breadcrumb_visual(&resolved, NorelScope::new(), true);
    let mut shell = build_crumb_shell(
        ElementId::from("crumb-long"),
        &visual,
        visual.fg,
        true,
        false,
    );
    let ss = shell.style();
    assert_eq!(ss.min_size.width, Some(Length::Definite(px(0.0).into())));
    assert_eq!(ss.max_size.width, Some(Length::Definite(relative(1.0))));
    // Outer rounded crumb shell must NOT clip overflow permanently.
    assert_eq!(ss.overflow.x, None);
    assert_eq!(ss.overflow.y, None);
}

#[test]
fn breadcrumb_only_truly_clickable_items_get_pointer_hover_and_focus_ring() {
    let preset = DesignPreset::precision(ThemeMode::Dark);
    let resolved = resolve_scoped_design(&preset, BackdropCapability::Opaque, None);

    // No on_select -> zero clickable items, zero focus ring allocated.
    assert!(!breadcrumb_has_clickable_items(3, false));
    assert!(!crumb_item_clickable(false, false));
    assert!(!crumb_item_clickable(true, false));
    let inert_vis = resolve_breadcrumb_visual(&resolved, NorelScope::new(), false);
    assert!(inert_vis.ring.is_empty());

    // Single item even with on_select -> last item is non-clickable, zero focus ring.
    assert!(!breadcrumb_has_clickable_items(1, true));
    assert!(!crumb_item_clickable(true, true));

    // Multiple items with on_select -> only ancestors are clickable.
    assert!(breadcrumb_has_clickable_items(3, true));
    assert!(crumb_item_clickable(false, true));
    assert!(!crumb_item_clickable(true, true));
    let active_vis = resolve_breadcrumb_visual(&resolved, NorelScope::new(), true);
    assert!(!active_vis.ring.is_empty());

    assert_eq!(crumb_hover_colors(&inert_vis, false), None);
    let mut non_clickable_ancestor = build_crumb_shell(
        ElementId::from("crumb-inert"),
        &inert_vis,
        inert_vis.fg,
        false,
        false,
    );
    assert_eq!(non_clickable_ancestor.style().mouse_cursor, None);

    assert_eq!(crumb_hover_colors(&active_vis, false), None);
    let mut non_clickable_last = build_crumb_shell(
        ElementId::from("crumb-last"),
        &active_vis,
        active_vis.fg,
        true,
        false,
    );
    assert_eq!(non_clickable_last.style().mouse_cursor, None);

    assert_eq!(
        crumb_hover_colors(&active_vis, true),
        Some((active_vis.hover_bg, active_vis.hover_fg))
    );
    let mut clickable_ancestor = build_crumb_shell(
        ElementId::from("crumb-click"),
        &active_vis,
        active_vis.fg,
        false,
        true,
    );
    assert_eq!(
        clickable_ancestor.style().mouse_cursor,
        Some(CursorStyle::PointingHand)
    );
}

fn collect_crumb_keys(
    parent: &ElementId,
    items: &[NorelBreadcrumbItem],
) -> Vec<(ElementId, ElementId, usize)> {
    let mut keys = ScopedItemKeys::new(parent, CRUMB_ITEM_NS, CRUMB_FOCUS_NS, items.len());
    items
        .iter()
        .enumerate()
        .map(|(idx, item)| keys.next_keys(&item.id, &items[..idx], |it| &it.id))
        .collect()
}

#[test]
fn breadcrumb_focus_and_element_ids_follow_logical_item_id_stably_and_disambiguate_duplicates() {
    let parent = ElementId::from("nav-bc");
    let before = [
        NorelBreadcrumbItem::new("workspace", "Workspace"),
        NorelBreadcrumbItem::new("src", "src"),
        NorelBreadcrumbItem::new("ui", "norel-ui"),
    ];
    let after_prepend = [
        NorelBreadcrumbItem::new("org", "Org"),
        NorelBreadcrumbItem::new("repo", "Repo"),
        NorelBreadcrumbItem::new("workspace", "Workspace"),
        NorelBreadcrumbItem::new("src", "src"),
        NorelBreadcrumbItem::new("ui", "norel-ui"),
    ];
    let keys_before = collect_crumb_keys(&parent, &before);
    let keys_after = collect_crumb_keys(&parent, &after_prepend);
    assert!(keys_before.iter().all(|(_, _, occ)| *occ == 0));
    assert!(keys_after.iter().all(|(_, _, occ)| *occ == 0));

    // Logical item "src" moved from index 1 to index 3, yet retains identical element & focus IDs.
    assert_eq!(keys_before[1].0, keys_after[3].0);
    assert_eq!(keys_before[1].1, keys_after[3].1);
    assert_ne!(keys_before[1].0, keys_before[1].1);

    // Duplicate IDs (including reserved/namespace names and "") never collide.
    let dupes = [
        NorelBreadcrumbItem::new("src", "src"),
        NorelBreadcrumbItem::new("focus", "focus"),
        NorelBreadcrumbItem::new("crumb", "crumb"),
        NorelBreadcrumbItem::new("src", "src (nested)"),
        NorelBreadcrumbItem::new("", "empty"),
        NorelBreadcrumbItem::new("", "empty 2"),
        NorelBreadcrumbItem::new(CRUMB_ITEM_NS, "item-ns"),
        NorelBreadcrumbItem::new(CRUMB_FOCUS_NS, "focus-ns"),
    ];
    let dupe_keys = collect_crumb_keys(&parent, &dupes);
    let occs: Vec<usize> = dupe_keys.iter().map(|(_, _, occ)| *occ).collect();
    assert_eq!(occs, [0, 0, 0, 1, 0, 1, 0, 0]);

    let mut all_ids = HashSet::new();
    assert!(all_ids.insert(parent.clone()));
    for (el_id, focus_key, _) in &dupe_keys {
        assert!(all_ids.insert(el_id.clone()));
        assert!(all_ids.insert(focus_key.clone()));
    }
    assert_eq!(all_ids.len(), dupes.len() * 2 + 1);

    // Large trail (> 32 items) exercises ScopedItemKeys HashMap path and dynamic dup suffixes.
    let large: Vec<NorelBreadcrumbItem> = (0..40)
        .map(|i| NorelBreadcrumbItem::new(format!("seg-{}", i % 4), format!("Segment {i}")))
        .collect();
    let large_keys = collect_crumb_keys(&parent, &large);
    assert_eq!(large_keys[0].2, 0);
    assert_eq!(large_keys[4].2, 1);
    assert_eq!(large_keys[36].2, 9);
    let mut large_ids = HashSet::with_capacity(large.len() * 2);
    for (el_id, focus_key, _) in &large_keys {
        assert!(large_ids.insert(el_id.clone()));
        assert!(large_ids.insert(focus_key.clone()));
    }
    assert_eq!(large_ids.len(), large.len() * 2);

    // Separate breadcrumb containers (including prefix-sharing names) produce disjoint IDs.
    let other_keys = collect_crumb_keys(&ElementId::from("other-bc"), &large[..1]);
    assert_ne!(large_keys[0].0, other_keys[0].0);
    assert_ne!(large_keys[0].1, other_keys[0].1);

    let k_a = collect_crumb_keys(
        &ElementId::from("bc-a"),
        &[NorelBreadcrumbItem::new("b", "B")],
    );
    let k_b = collect_crumb_keys(
        &ElementId::from("bc"),
        &[NorelBreadcrumbItem::new("a-b", "AB")],
    );
    assert_ne!(k_a[0].0, k_b[0].0);
    assert_ne!(k_a[0].1, k_b[0].1);
}
