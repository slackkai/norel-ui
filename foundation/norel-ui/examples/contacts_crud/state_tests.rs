use norel_ui::upstream::IndexPath;
use norel_ui::{DraftSaveBlocked, FilteredListModel, SaveOutcome};

use super::{Contact, ContactNav, ContactsCrudState, EditorTarget, NavStep, SaveStart};

fn make_list(state: &ContactsCrudState) -> FilteredListModel<u64, Contact> {
    FilteredListModel::new(
        state.contacts().to_vec(),
        |c: &Contact| c.id,
        Contact::matches,
    )
    .with_active_key(state.active_list_id())
}

fn sync_list(
    list: &mut FilteredListModel<u64, Contact>,
    state: &ContactsCrudState,
) -> Option<IndexPath> {
    list.sync(state.contacts().to_vec(), state.active_list_id())
}

#[test]
fn filtered_rename_create_hide_and_reorder_preserve_query_and_stable_key() {
    let mut state = ContactsCrudState::with_sample_contacts();
    let mut list = make_list(&state);

    // Filter by "a": [Alice(1), Lin(2, Firmware), Maya(3)], active is Alice(1) at row 0.
    assert_eq!(list.set_query("a"), Some(IndexPath::new(0)));
    assert_eq!(list.visible_keys(), vec![1, 2, 3]);

    // Rename Alice so she no longer matches "a" and save -> stays active, hidden in list,
    // NEVER mis-selects Lin at row 0.
    assert!(state.edit(|c| {
        c.name = "Zed Chen".into();
        c.email = "zed@norel.dev".into();
        c.role = "Systems".into();
    }));
    let (ticket, snap) = match state.begin_save(false) {
        SaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let finish = state.complete_save(ticket, snap, Ok(()));
    assert_eq!(finish.outcome, SaveOutcome::CommittedClean);
    assert!(finish.persisted);
    assert!(!finish.navigated);

    assert_eq!(sync_list(&mut list, &state), None);
    assert_eq!(list.query(), "a");
    assert_eq!(list.visible_keys(), vec![2, 3]);
    assert_eq!(list.active_index(), None);
    assert_eq!(list.cursor_index(), None);

    // Create a new contact matching "a" -> filter "a" is preserved and the new contact is selected.
    assert_eq!(state.request_nav(ContactNav::CreateNew), NavStep::Applied);
    assert_eq!(sync_list(&mut list, &state), None);
    assert!(state.edit(|c| {
        c.name = "Ada Lovelace".into();
        c.email = "ada@norel.dev".into();
        c.role = "Architect".into();
    }));
    let (ticket, snap) = match state.begin_save(false) {
        SaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let created_id = snap.id;
    let finish = state.complete_save(ticket, snap, Ok(()));
    assert!(finish.persisted);
    assert_eq!(state.target(), EditorTarget::Existing(created_id));
    assert_eq!(sync_list(&mut list, &state), Some(IndexPath::new(2)));
    assert_eq!(list.query(), "a");
    assert_eq!(list.visible_keys(), vec![2, 3, created_id]);

    // Reorder items while filtered -> stable key follows Ada to her new visible row 0.
    let mut reordered = state.contacts().to_vec();
    reordered.reverse();
    assert_eq!(list.replace_items(reordered), Some(IndexPath::new(0)));
    assert_eq!(list.visible_keys(), vec![created_id, 3, 2]);
    assert_eq!(list.active_key(), Some(&created_id));

    // Create a non-matching contact -> filter "a" preserved, hidden, never selects row 0.
    assert_eq!(state.request_nav(ContactNav::CreateNew), NavStep::Applied);
    assert!(state.edit(|c| {
        c.name = "Bob Wu".into();
        c.email = "bob@norel.dev".into();
        c.role = "Ops".into();
    }));
    let (ticket, snap) = match state.begin_save(false) {
        SaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let bob_id = snap.id;
    let finish = state.complete_save(ticket, snap, Ok(()));
    assert!(finish.persisted);
    assert_eq!(state.target(), EditorTarget::Existing(bob_id));
    assert_eq!(sync_list(&mut list, &state), None);
    assert_eq!(list.query(), "a");
    assert_eq!(list.active_index(), None);
    assert_eq!(list.cursor_index(), None);
}

#[test]
fn canceling_or_discarding_create_never_inserts_record() {
    let mut state = ContactsCrudState::with_sample_contacts();
    let mut list = make_list(&state);
    assert_eq!(state.contacts().len(), 3);

    // Dirty existing record -> click New -> Cancel: stays on record 1, zero new records inserted.
    assert!(state.edit(|c| c.name = "Alice Edited".into()));
    assert_eq!(
        state.request_nav(ContactNav::CreateNew),
        NavStep::ConfirmUnsaved(ContactNav::CreateNew)
    );
    state.cancel_pending_nav();
    assert_eq!(list.restore_cursor_to_active(), Some(IndexPath::new(0)));
    assert_eq!(state.contacts().len(), 3);
    assert_eq!(state.target(), EditorTarget::Existing(1));
    assert!(state.draft().is_dirty());
    assert!(!state.guard().has_pending());

    // Discard dirty record 1 to enter CreateNew -> still 3 records (not inserted before save).
    assert_eq!(
        state.request_nav(ContactNav::CreateNew),
        NavStep::ConfirmUnsaved(ContactNav::CreateNew)
    );
    assert!(state.confirm_discard());
    assert!(state.is_creating());
    assert_eq!(state.contacts().len(), 3);
    assert_eq!(sync_list(&mut list, &state), None);

    // Type draft into new contact, click Contact 2 -> Cancel keeps Creating with zero inserts.
    assert!(state.edit(|c| c.name = "Draft Person".into()));
    list.set_cursor_index(Some(IndexPath::new(1)));
    assert_eq!(
        state.request_nav(ContactNav::Select(2)),
        NavStep::ConfirmUnsaved(ContactNav::Select(2))
    );
    state.cancel_pending_nav();
    assert_eq!(list.restore_cursor_to_active(), None);
    assert!(state.is_creating());
    assert_eq!(state.contacts().len(), 3);

    // Click Contact 2 again and Discard -> switches to Contact 2, still zero records inserted.
    assert_eq!(
        state.request_nav(ContactNav::Select(2)),
        NavStep::ConfirmUnsaved(ContactNav::Select(2))
    );
    assert!(state.confirm_discard());
    assert_eq!(state.target(), EditorTarget::Existing(2));
    assert!(!state.draft().is_dirty());
    assert_eq!(state.contacts().len(), 3);
    assert_eq!(sync_list(&mut list, &state), Some(IndexPath::new(1)));
}

#[test]
fn narrow_back_is_guarded_and_discard_clears_stale_dirty_state() {
    let mut state = ContactsCrudState::with_sample_contacts();
    let mut list = make_list(&state);

    // Dirty Contact 1 -> Back must prompt via SelectionGuard.
    assert!(state.edit(|c| c.role = "Principal Designer".into()));
    assert_eq!(
        state.request_nav(ContactNav::BackToList),
        NavStep::ConfirmUnsaved(ContactNav::BackToList)
    );

    // Cancel Back keeps detail open and dirty state intact.
    state.cancel_pending_nav();
    assert_eq!(state.target(), EditorTarget::Existing(1));
    assert!(state.draft().is_dirty());
    assert_eq!(list.restore_cursor_to_active(), Some(IndexPath::new(0)));

    // Back -> Discard truly clears dirty state and returns to list.
    assert_eq!(
        state.request_nav(ContactNav::BackToList),
        NavStep::ConfirmUnsaved(ContactNav::BackToList)
    );
    assert!(state.confirm_discard());
    assert_eq!(state.target(), EditorTarget::None);
    assert!(!state.has_detail());
    assert!(!state.draft().is_dirty());
    assert_eq!(sync_list(&mut list, &state), None);

    // Selecting Contact 2 (or Contact 1) afterward proceeds immediately with no ghost prompt.
    assert_eq!(state.request_nav(ContactNav::Select(2)), NavStep::Applied);
    assert_eq!(state.target(), EditorTarget::Existing(2));
    assert!(!state.draft().is_dirty());
    assert_eq!(sync_list(&mut list, &state), Some(IndexPath::new(1)));
}

#[test]
fn failed_or_invalid_save_and_continue_never_leaks_into_later_normal_save() {
    let mut state = ContactsCrudState::with_sample_contacts();

    // 1) Validation failure during Save & Continue clears the pending switch.
    assert!(state.edit(|c| c.email = "invalid-email".into()));
    assert_eq!(
        state.request_nav(ContactNav::Select(2)),
        NavStep::ConfirmUnsaved(ContactNav::Select(2))
    );
    assert!(matches!(
        state.begin_save(true),
        SaveStart::ValidationFailed(_)
    ));
    assert!(!state.guard().has_pending());
    assert_eq!(state.target(), EditorTarget::Existing(1));

    // Fix email and click normal Save -> must stay on Contact 1, NOT jump to Contact 2.
    assert!(state.edit(|c| c.email = "alice.v2@norel.dev".into()));
    let (ticket, snap) = match state.begin_save(false) {
        SaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let finish = state.complete_save(ticket, snap, Ok(()));
    assert_eq!(finish.outcome, SaveOutcome::CommittedClean);
    assert!(finish.persisted);
    assert!(!finish.navigated);
    assert_eq!(state.target(), EditorTarget::Existing(1));

    // 2) Async save failure during Save & Continue clears the pending switch.
    assert!(state.edit(|c| c.name = "Alice v3".into()));
    assert_eq!(
        state.request_nav(ContactNav::Select(3)),
        NavStep::ConfirmUnsaved(ContactNav::Select(3))
    );
    let (ticket, snap) = match state.begin_save(true) {
        SaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let failed = state.complete_save(ticket, snap, Err("network offline".into()));
    assert_eq!(
        failed.outcome,
        SaveOutcome::Failed("network offline".into())
    );
    assert!(!failed.persisted);
    assert!(!failed.navigated);
    assert!(!state.guard().has_pending());
    assert_eq!(state.target(), EditorTarget::Existing(1));

    // Later normal Retry Save commits cleanly and stays on Contact 1 (zero leak to Contact 3).
    let (ticket, snap) = match state.begin_save(false) {
        SaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let retried = state.complete_save(ticket, snap, Ok(()));
    assert_eq!(retried.outcome, SaveOutcome::CommittedClean);
    assert!(retried.persisted);
    assert!(!retried.navigated);
    assert_eq!(state.target(), EditorTarget::Existing(1));
    assert_eq!(state.contacts()[0].name, "Alice v3");
}

#[test]
fn edit_while_saving_blocks_conflicts_does_not_jump_and_does_not_leak() {
    let mut state = ContactsCrudState::with_sample_contacts();

    assert!(state.edit(|c| c.name = "Alice v1".into()));
    assert_eq!(
        state.request_nav(ContactNav::Select(2)),
        NavStep::ConfirmUnsaved(ContactNav::Select(2))
    );
    let (ticket1, snap1) = match state.begin_save(true) {
        SaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };

    // Conflicting navigation, undo, revert, and overlapping saves are blocked while saving.
    assert_eq!(
        state.request_nav(ContactNav::Select(3)),
        NavStep::BlockedWhileSaving
    );
    assert_eq!(
        state.request_nav(ContactNav::CreateNew),
        NavStep::BlockedWhileSaving
    );
    assert_eq!(
        state.request_nav(ContactNav::BackToList),
        NavStep::BlockedWhileSaving
    );
    assert!(!state.undo());
    assert!(!state.revert());
    assert_eq!(
        state.begin_save(false),
        SaveStart::Blocked(DraftSaveBlocked::AlreadySaving)
    );

    // User types a newer edit while save #1 is in flight.
    assert!(state.edit(|c| c.name = "Alice v2".into()));

    // Save #1 finishes: v1 is persisted, v2 stays dirty, MUST NOT jump, and guard is cleared.
    let finish1 = state.complete_save(ticket1, snap1, Ok(()));
    assert_eq!(finish1.outcome, SaveOutcome::CommittedWithPendingEdits);
    assert!(finish1.persisted);
    assert!(!finish1.navigated);
    assert_eq!(state.target(), EditorTarget::Existing(1));
    assert_eq!(state.contacts()[0].name, "Alice v1");
    assert_eq!(state.draft().draft().name, "Alice v2");
    assert!(state.draft().is_dirty());
    assert!(!state.guard().has_pending());

    // Subsequent normal Save commits v2 cleanly and stays on Contact 1 (no leaked jump).
    let (ticket2, snap2) = match state.begin_save(false) {
        SaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let finish2 = state.complete_save(ticket2, snap2, Ok(()));
    assert_eq!(finish2.outcome, SaveOutcome::CommittedClean);
    assert!(finish2.persisted);
    assert!(!finish2.navigated);
    assert_eq!(state.target(), EditorTarget::Existing(1));
    assert_eq!(state.contacts()[0].name, "Alice v2");

    // Clean Save & Continue with no intervening edits jumps to the requested target.
    assert!(state.edit(|c| c.name = "Alice v3".into()));
    assert_eq!(
        state.request_nav(ContactNav::Select(2)),
        NavStep::ConfirmUnsaved(ContactNav::Select(2))
    );
    let (ticket3, snap3) = match state.begin_save(true) {
        SaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let finish3 = state.complete_save(ticket3, snap3, Ok(()));
    assert_eq!(finish3.outcome, SaveOutcome::CommittedClean);
    assert!(finish3.persisted);
    assert!(finish3.navigated);
    assert_eq!(state.target(), EditorTarget::Existing(2));
    assert!(!state.draft().is_dirty());
    assert_eq!(state.contacts()[0].name, "Alice v3");
}

#[test]
fn creating_contact_edit_while_saving_inserts_once_and_does_not_jump() {
    let mut state = ContactsCrudState::with_sample_contacts();
    assert_eq!(state.request_nav(ContactNav::CreateNew), NavStep::Applied);
    assert!(state.edit(|c| {
        c.name = "Nova v1".into();
        c.email = "nova@norel.dev".into();
        c.role = "Runtime".into();
    }));

    assert_eq!(
        state.request_nav(ContactNav::Select(2)),
        NavStep::ConfirmUnsaved(ContactNav::Select(2))
    );
    let (t1, snap1) = match state.begin_save(true) {
        SaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let new_id = snap1.id;
    assert_eq!(state.contacts().len(), 3);

    // Edit while saving the brand-new contact.
    assert!(state.edit(|c| c.name = "Nova v2".into()));
    let finish1 = state.complete_save(t1, snap1, Ok(()));
    assert_eq!(finish1.outcome, SaveOutcome::CommittedWithPendingEdits);
    assert!(finish1.persisted);
    assert!(!finish1.navigated);
    assert_eq!(state.contacts().len(), 4);
    assert_eq!(state.target(), EditorTarget::Existing(new_id));
    assert!(state.draft().is_dirty());

    // Normal save updates the newly created contact in place without duplicating it or jumping.
    let (t2, snap2) = match state.begin_save(false) {
        SaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let finish2 = state.complete_save(t2, snap2, Ok(()));
    assert_eq!(finish2.outcome, SaveOutcome::CommittedClean);
    assert!(finish2.persisted);
    assert!(!finish2.navigated);
    assert_eq!(state.contacts().len(), 4);
    assert_eq!(state.target(), EditorTarget::Existing(new_id));
    assert_eq!(state.contacts()[3].name, "Nova v2");
}

#[test]
fn contact_matches_handles_ascii_unicode_and_active_only_nav_sync() {
    let ascii = Contact::new(1, "Alice Chen", "alice@norel.dev", "Design Systems Lead");
    assert!(ascii.matches(""));
    assert!(ascii.matches("   "));
    assert!(ascii.matches("ALICE"));
    assert!(ascii.matches("  nOrEl.DeV "));
    assert!(ascii.matches("systems"));
    assert!(!ascii.matches("robotics"));
    assert!(!ascii.matches("a-query-much-longer-than-any-field-on-this-contact"));

    let unicode = Contact::new(2, "Élodie 陈", "elodie@norel.dev", "架构师");
    assert!(unicode.matches("élodie"));
    assert!(unicode.matches("ÉLODIE"));
    assert!(unicode.matches("陈"));
    assert!(unicode.matches("架构"));
    assert!(unicode.matches("NOREL"));
    assert!(!unicode.matches("design"));

    // Navigation-only transitions update active_list_id without modifying contacts, so
    // active-only list sync preserves the current filter and aligns selection accurately.
    let mut state = ContactsCrudState::with_sample_contacts();
    let mut list = make_list(&state);
    assert_eq!(list.set_query("a"), Some(IndexPath::new(0)));
    assert_eq!(state.request_nav(ContactNav::Select(3)), NavStep::Applied);
    assert_eq!(
        list.set_active_key(state.active_list_id()),
        Some(IndexPath::new(2))
    );
    assert_eq!(list.query(), "a");
    assert_eq!(state.request_nav(ContactNav::CreateNew), NavStep::Applied);
    assert_eq!(list.set_active_key(state.active_list_id()), None);
}
