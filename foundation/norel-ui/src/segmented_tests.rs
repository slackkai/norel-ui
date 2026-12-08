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
    use crate::a11y_focus::RovingMove;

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
}
