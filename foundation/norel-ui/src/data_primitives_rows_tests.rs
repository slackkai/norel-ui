use gpui_kit::component::{Disableable, IconName, Selectable};

use super::{NorelBreadcrumb, NorelBreadcrumbItem, NorelListRow};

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
        .selected(true);
    assert!(row.selected && !row.disabled);
    assert_eq!(
        row.subtitle.as_deref(),
        Some("8 languages · 312 WCAG proofs")
    );

    fn mark_selected<T: Selectable>(item: T) -> T {
        let item = item.secondary_selected(true).selected(true);
        assert!(item.is_selected());
        item
    }

    fn mark_disabled<T: Disableable>(item: T) -> T {
        item.disabled(true)
    }

    let trait_row = mark_disabled(mark_selected(NorelListRow::new("row-2", "Alice Chen")));
    assert!(trait_row.is_selected());
    assert!(trait_row.secondary_selected);
    assert!(trait_row.disabled);
}
