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
fn tab_roving_navigation_skips_disabled_and_wraps() {
    use crate::a11y_focus::RovingMove;

    let disabled = [true, false, true, false];
    assert_eq!(roving_tab_stop_index(Some(0), 4, |i| disabled[i]), Some(1));
    assert_eq!(roving_tab_stop_index(Some(3), 4, |i| disabled[i]), Some(3));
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
}
