use std::cell::Cell;
use std::rc::Rc;

use super::{FilteredListDelegate, FilteredListModel};
use crate::data_primitives::NorelListRow;
use crate::upstream::IndexPath;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    id: u64,
    name: String,
    tag: String,
}

impl Row {
    fn new(id: u64, name: &str, tag: &str) -> Self {
        Self {
            id,
            name: name.into(),
            tag: tag.into(),
        }
    }

    fn matches(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        q.is_empty()
            || self.name.to_lowercase().contains(&q)
            || self.tag.to_lowercase().contains(&q)
    }
}

fn sample_model() -> FilteredListModel<u64, Row> {
    FilteredListModel::new(
        vec![
            Row::new(1, "Alice Chen", "design"),
            Row::new(2, "Lin Wei", "kernel"),
            Row::new(3, "Maya Patel", "runtime"),
        ],
        |r| r.id,
        Row::matches,
    )
    .with_active_key(Some(2))
}

#[test]
fn filtered_refresh_preserves_query_tracks_reordered_stable_key_and_never_misselects_hidden() {
    let mut model = sample_model();
    assert_eq!(model.active_key(), Some(&2));
    assert_eq!(model.active_index(), Some(IndexPath::new(1)));
    assert_eq!(model.cursor_index(), Some(IndexPath::new(1)));

    // Filter to items containing "a" -> [Alice(1), Maya(3)]. Active key 2 (Lin) is hidden.
    assert_eq!(model.set_query("  a  "), None);
    assert_eq!(model.query(), "a");
    assert_eq!(model.visible_keys(), vec![1, 3]);
    assert_eq!(model.active_key(), Some(&2));
    assert_eq!(model.active_index(), None);
    assert_eq!(model.cursor_index(), None);

    // Rename active item 2 so it now matches "a", and reorder items so id 2 lands at visible row 1.
    let updated = vec![
        Row::new(3, "Maya Patel", "runtime"),
        Row::new(2, "Alina Wei", "kernel"),
        Row::new(1, "Alice Chen", "design"),
    ];
    assert_eq!(model.replace_items(updated), Some(IndexPath::new(1)));
    assert_eq!(model.query(), "a");
    assert_eq!(model.visible_keys(), vec![3, 2, 1]);
    assert_eq!(model.active_index(), Some(IndexPath::new(1)));
    assert_eq!(model.cursor_index(), Some(IndexPath::new(1)));

    // Rename active item 2 again so it stops matching "a" -> hidden again, never selects row 0.
    let hidden_again = vec![
        Row::new(3, "Maya Patel", "runtime"),
        Row::new(2, "Lin Wei", "kernel"),
        Row::new(1, "Alice Chen", "design"),
    ];
    assert_eq!(model.replace_items(hidden_again), None);
    assert_eq!(model.visible_keys(), vec![3, 1]);
    assert_eq!(model.active_index(), None);
    assert_eq!(model.cursor_index(), None);
}

#[test]
fn empty_results_and_deleted_active_key_never_select_unrelated_row() {
    let mut model = sample_model();
    assert_eq!(model.set_query("does-not-exist"), None);
    assert!(model.is_empty());
    assert_eq!(model.active_index(), None);
    assert_eq!(model.cursor_index(), None);
    assert_eq!(model.key_at_index(IndexPath::new(0)), None);
    assert_eq!(model.confirm_cursor_key(), None);

    // Clear query, then remove active key 2 during refresh -> active_index becomes None.
    assert_eq!(model.set_query(""), Some(IndexPath::new(1)));
    let without_two = vec![
        Row::new(1, "Alice Chen", "design"),
        Row::new(3, "Maya Patel", "runtime"),
    ];
    assert_eq!(model.replace_items(without_two), None);
    assert_eq!(model.visible_keys(), vec![1, 3]);
    assert_eq!(model.active_index(), None);
    assert_eq!(model.cursor_index(), None);
}

#[test]
fn keyboard_cursor_moves_independently_and_restores_to_active_on_cancel() {
    let mut model = sample_model();
    assert_eq!(model.active_key(), Some(&2));
    assert_eq!(model.cursor_index(), Some(IndexPath::new(1)));

    // Moving keyboard cursor to row 2 (Maya) does NOT change active_key (still 2).
    model.set_cursor_index(Some(IndexPath::new(2)));
    assert_eq!(model.active_key(), Some(&2));
    assert_eq!(model.cursor_index(), Some(IndexPath::new(2)));
    assert_eq!(model.confirm_cursor_key(), Some(3));

    // Out-of-bounds or non-zero section indices are ignored safely.
    model.set_cursor_index(Some(IndexPath::new(99)));
    assert_eq!(model.cursor_index(), None);
    model.set_cursor_index(Some(IndexPath::new(0).section(1)));
    assert_eq!(model.cursor_index(), None);
    assert_eq!(model.key_at_index(IndexPath::new(0).section(1)), None);

    // Restoring cursor after cancel snaps back to active key 2's visible row.
    assert_eq!(model.restore_cursor_to_active(), Some(IndexPath::new(1)));
    assert_eq!(model.cursor_index(), Some(IndexPath::new(1)));
}

#[test]
fn sync_with_new_item_recomputes_filter_without_clearing_query() {
    let mut model = sample_model();
    assert_eq!(model.set_query("runtime"), None);
    assert_eq!(model.visible_keys(), vec![3]);

    // Insert a matching new item and make it active -> becomes selected row 1.
    let mut items = model.items().to_vec();
    items.push(Row::new(4, "Nova Kim", "runtime"));
    assert_eq!(model.sync(items.clone(), Some(4)), Some(IndexPath::new(1)));
    assert_eq!(model.query(), "runtime");
    assert_eq!(model.visible_keys(), vec![3, 4]);

    // Insert a non-matching new item and make it active -> stays hidden, active_index is None.
    items.push(Row::new(5, "Sam Lee", "design"));
    assert_eq!(model.sync(items, Some(5)), None);
    assert_eq!(model.query(), "runtime");
    assert_eq!(model.visible_keys(), vec![3, 4]);
    assert_eq!(model.active_key(), Some(&5));
    assert_eq!(model.active_index(), None);
    assert_eq!(model.cursor_index(), None);
}

#[test]
fn active_row_cache_is_o1_and_invalidates_across_mutations() {
    let key_calls = Rc::new(Cell::new(0usize));
    let match_calls = Rc::new(Cell::new(0usize));
    let kc = Rc::clone(&key_calls);
    let mc = Rc::clone(&match_calls);

    let mut model = FilteredListModel::new(
        vec![
            Row::new(1, "Alice Chen", "design"),
            Row::new(2, "Lin Wei", "kernel"),
            Row::new(3, "Maya Patel", "runtime"),
        ],
        move |r: &Row| {
            kc.set(kc.get() + 1);
            r.id
        },
        move |r: &Row, q: &str| {
            mc.set(mc.get() + 1);
            r.matches(q)
        },
    );
    // Initial construction has active_key == None -> zero key_of calls.
    assert_eq!(key_calls.get(), 0);
    assert_eq!(model.active_row(), None);
    for row in 0..model.len() {
        assert!(!model.is_active_row(row));
    }

    // Setting active key to 2 scans once (stops at row 1 -> 2 key_of calls, never a second pass).
    assert_eq!(model.set_active_key(Some(2)), Some(IndexPath::new(1)));
    assert_eq!(key_calls.get(), 2);

    // Per-visible-row active checks, active_row(), active_index(), and restore_cursor_to_active()
    // are O(1) with zero key_of calls.
    key_calls.set(0);
    assert!(!model.is_active_row(0));
    assert!(model.is_active_row(1));
    assert!(!model.is_active_row(2));
    assert!(!model.is_active_row(99));
    assert_eq!(model.active_row(), Some(1));
    assert_eq!(model.active_index(), Some(IndexPath::new(1)));

    // Moving keyboard cursor does not change active row; restoring cursor does zero scans.
    model.set_cursor_index(Some(IndexPath::new(2)));
    assert!(model.is_active_row(1));
    assert!(!model.is_active_row(2));
    assert_eq!(model.restore_cursor_to_active(), Some(IndexPath::new(1)));
    assert_eq!(model.set_active_key(Some(2)), Some(IndexPath::new(1)));
    assert_eq!(key_calls.get(), 0);

    // Repeating the same trimmed query skips rescanning while still aligning cursor back to active.
    model.set_cursor_index(Some(IndexPath::new(0)));
    match_calls.set(0);
    assert_eq!(model.set_query("   "), Some(IndexPath::new(1)));
    assert_eq!(model.cursor_index(), Some(IndexPath::new(1)));
    assert_eq!(match_calls.get(), 0);
    assert_eq!(key_calls.get(), 0);

    // Changing query hides active key 2 -> single pass, all visible rows report inactive.
    assert_eq!(model.set_query("a"), None);
    assert_eq!(model.visible_keys(), vec![1, 3]);
    key_calls.set(0);
    assert_eq!(model.active_row(), None);
    for row in 0..model.len() {
        assert!(!model.is_active_row(row));
    }
    assert_eq!(key_calls.get(), 0);

    // Replacing items so active key 2 reappears at visible row 0 updates cache in a single pass.
    key_calls.set(0);
    let reordered = vec![
        Row::new(2, "Alina Wei", "kernel"),
        Row::new(3, "Maya Patel", "runtime"),
        Row::new(1, "Alice Chen", "design"),
    ];
    assert_eq!(model.replace_items(reordered), Some(IndexPath::new(0)));
    // Short-circuits on first matching item (row 0).
    assert_eq!(key_calls.get(), 1);
    assert!(model.is_active_row(0));
    assert!(!model.is_active_row(1));
    assert!(!model.is_active_row(2));

    // Clearing active key does zero key_of calls and marks every visible row inactive.
    key_calls.set(0);
    assert_eq!(model.set_active_key(None), None);
    assert_eq!(key_calls.get(), 0);
    for row in 0..model.len() {
        assert!(!model.is_active_row(row));
    }
}

#[test]
fn delegate_confirm_snapshot_survives_reorder_before_event_consumption() {
    let mut delegate = FilteredListDelegate::new(sample_model(), |r, is_active, _, _| {
        NorelListRow::new(("row", r.id), r.name.clone()).active(is_active)
    });

    // Simulate ListState::on_action_confirm at row 2 (Maya, id=3).
    let confirmed_ix = IndexPath::new(2);
    delegate.record_selected_index(Some(confirmed_ix));
    delegate.snapshot_confirm();

    // Mutate/reorder the filtered list before ListEvent::Confirm(IndexPath(2)) is consumed.
    delegate.model_mut().replace_items(vec![
        Row::new(3, "Maya Patel", "runtime"),
        Row::new(2, "Lin Wei", "kernel"),
        Row::new(1, "Alice Chen", "design"),
    ]);
    assert_eq!(delegate.model().key_at_index(confirmed_ix), Some(1));

    // Snapshot preserves the key confirmed at confirm-time (3), not the post-reorder key (1).
    assert_eq!(delegate.take_pending_confirm(confirmed_ix), Some(Some(3)));
    assert_eq!(delegate.take_pending_confirm(confirmed_ix), None);

    // Stale/out-of-bounds confirm stays None even if items grow before consumption.
    let oob_ix = IndexPath::new(5);
    delegate.record_selected_index(Some(oob_ix));
    delegate.snapshot_confirm();
    assert_eq!(delegate.take_pending_confirm(oob_ix), Some(None));
}
