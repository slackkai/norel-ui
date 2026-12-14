use norel_ui::upstream::IndexPath;
use norel_ui::{
    AsyncValidateOutcome, DeleteOutcome, DraftSaveBlocked, EditorTarget, FilteredListModel,
    FormCore, NavDecision, RecordCoordinator, RecordNav, SaveOutcome, ValidationMode,
    WorkflowSaveStart,
};

use super::{
    Contact, ContactSort, ContactsStore, build_contacts_coordinator, is_email_taken,
    sample_contacts,
};

fn setup() -> (
    RecordCoordinator<u64, Contact>,
    FormCore<Contact>,
    FilteredListModel<u64, Contact>,
) {
    let (coord, initial) = build_contacts_coordinator(sample_contacts());
    let form = FormCore::new(initial)
        .with_form_validate()
        .with_validation_mode(ValidationMode::OnChange);
    let list = FilteredListModel::new(
        coord.records().to_vec(),
        |c: &Contact| c.id,
        Contact::matches,
    )
    .with_active_key(coord.active_list_key());
    (coord, form, list)
}

#[test]
fn filtered_rename_create_hide_sort_and_reorder_preserve_query_and_stable_key() {
    let (mut coord, mut form, mut list) = setup();

    assert_eq!(list.set_query("a"), Some(IndexPath::new(0)));
    assert_eq!(list.visible_keys(), vec![1, 2, 3]);

    // Rename Alice so she no longer matches "a" and save -> stays active, hidden in list.
    assert!(form.edit_field("name", |c| {
        c.name = "Zed Chen".into();
        c.email = "zed@norel.dev".into();
        c.role = "Systems".into();
    }));
    let (ticket, snap) = match coord.begin_save(false, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let finish = coord.complete_save(ticket, snap, Ok(()), &mut form);
    assert_eq!(finish.outcome, SaveOutcome::CommittedClean);
    assert!(finish.persisted && !finish.navigated);

    assert_eq!(
        list.sync(coord.records().to_vec(), coord.active_list_key()),
        None
    );
    assert_eq!(list.query(), "a");
    assert_eq!(list.visible_keys(), vec![2, 3]);

    // Sort by newest first while filtered -> order flips cleanly and query is preserved.
    let _ = list.set_sort(|a, b| ContactSort::NewestFirst.cmp(a, b));
    assert_eq!(list.visible_keys(), vec![3, 2]);
    let _ = list.clear_sort();
    assert_eq!(list.visible_keys(), vec![2, 3]);

    // Create matching contact -> filter preserved and new contact selected.
    assert_eq!(
        coord.request_nav(RecordNav::CreateNew, &mut form),
        NavDecision::Applied
    );
    assert!(form.edit_field("name", |c| {
        c.name = "Ada Lovelace".into();
        c.email = "ada@norel.dev".into();
        c.role = "Architect".into();
    }));
    let (ticket, snap) = match coord.begin_save(false, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let created_id = snap.id;
    let finish = coord.complete_save(ticket, snap, Ok(()), &mut form);
    assert!(finish.persisted);
    assert_eq!(*coord.target(), EditorTarget::Existing(created_id));
    assert_eq!(
        list.sync(coord.records().to_vec(), coord.active_list_key()),
        Some(IndexPath::new(2))
    );
    assert_eq!(list.visible_keys(), vec![2, 3, created_id]);
}

#[test]
fn create_duplicate_delete_and_undo_redo_work_without_ghost_inserts() {
    let (mut coord, mut form, list) = setup();
    assert_eq!(coord.records().len(), 3);

    // Dirty edit + undo + redo.
    assert!(form.edit_field("name", |c| c.name = "Alice Edited".into()));
    assert!(form.is_dirty());
    assert!(form.undo());
    assert!(!form.is_dirty());
    assert!(form.redo());
    assert!(form.is_dirty());

    // Duplicate while dirty prompts; discard enters Creating draft without inserting.
    assert_eq!(
        coord.request_nav(RecordNav::Duplicate(1), &mut form),
        NavDecision::ConfirmUnsaved(RecordNav::Duplicate(1))
    );
    assert_eq!(coord.confirm_discard(&mut form), (true, false));
    assert!(coord.is_creating());
    assert_eq!(coord.records().len(), 3);
    assert!(form.draft().name.contains("(Copy)"));

    // Discard back to record 2 -> still 3 records.
    assert!(form.edit_field("email", |c| c.email = "dup@norel.dev".into()));
    assert_eq!(
        coord.request_nav(RecordNav::Select(2), &mut form),
        NavDecision::ConfirmUnsaved(RecordNav::Select(2))
    );
    assert_eq!(coord.confirm_discard(&mut form), (true, false));
    assert_eq!(*coord.target(), EditorTarget::Existing(2));
    assert_eq!(coord.records().len(), 3);

    // Delete active record 2 -> selects visible neighbor 3 cleanly.
    let next = list.visible_neighbor_after_delete(&2);
    assert_eq!(next, Some(3));
    assert_eq!(
        coord.delete_record(&2, next, &mut form),
        DeleteOutcome::Deleted {
            removed_key: 2,
            was_active: true,
            next_active: Some(3),
        }
    );
    assert_eq!(coord.records().len(), 2);
    assert_eq!(*coord.target(), EditorTarget::Existing(3));
}

#[test]
fn save_failure_retry_edit_while_saving_and_window_close_guard_behave_safely() {
    let (mut coord, mut form, _) = setup();

    // Clean window close approved immediately.
    assert_eq!(
        coord.request_nav(RecordNav::Close, &mut form),
        NavDecision::CloseApproved
    );

    // Dirty edit -> window close prompts -> Save & Close fails -> does NOT close or leak guard.
    assert!(form.edit_field("name", |c| c.name = "Alice v2".into()));
    assert_eq!(
        coord.request_nav(RecordNav::Close, &mut form),
        NavDecision::ConfirmUnsaved(RecordNav::Close)
    );
    let (t1, snap1) = match coord.begin_save(true, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let failed = coord.complete_save(t1, snap1, Err("disk full".into()), &mut form);
    assert_eq!(failed.outcome, SaveOutcome::Failed("disk full".into()));
    assert!(!failed.persisted && !failed.close_approved);
    assert!(!coord.guard().has_pending());

    // Edit while saving blocks conflicting nav & preserves newer edit without leaking switch.
    let (t2, snap2) = match coord.begin_save(false, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    assert_eq!(
        coord.request_nav(RecordNav::Select(2), &mut form),
        NavDecision::BlockedWhileSaving
    );
    assert_eq!(
        coord.begin_save(false, &mut form),
        WorkflowSaveStart::Blocked(DraftSaveBlocked::AlreadySaving)
    );
    assert!(form.edit_field("name", |c| c.name = "Alice v3".into()));
    let partial = coord.complete_save(t2, snap2, Ok(()), &mut form);
    assert_eq!(partial.outcome, SaveOutcome::CommittedWithPendingEdits);
    assert!(partial.persisted && form.is_dirty());
    assert_eq!(coord.records()[0].name, "Alice v2");

    // Final Save & Close with no intervening edits approves close cleanly.
    assert_eq!(
        coord.request_nav(RecordNav::Close, &mut form),
        NavDecision::ConfirmUnsaved(RecordNav::Close)
    );
    let (t3, snap3) = match coord.begin_save(true, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let done = coord.complete_save(t3, snap3, Ok(()), &mut form);
    assert!(done.persisted && done.close_approved);
    assert_eq!(coord.records()[0].name, "Alice v3");
}

#[test]
fn async_email_uniqueness_rejects_stale_results_and_store_persists_json() {
    let (coord, mut form, _) = setup();

    // Duplicate email against Lin Wei (#2) is caught asynchronously.
    assert!(form.edit_field("email", |c| c.email = "lin.wei@norel.dev".into()));
    assert!(is_email_taken(coord.records(), 1, "LIN.WEI@norel.dev"));
    assert!(!is_email_taken(coord.records(), 2, "lin.wei@norel.dev"));

    let t1 = form.begin_async_validation("email");
    // User quickly fixes email -> newer validation starts; stale t1 must be discarded.
    assert!(form.edit_field("email", |c| c.email = "alice.new@norel.dev".into()));
    let t2 = form.begin_async_validation("email");
    assert_eq!(
        form.complete_async_validation(&t1, Err("duplicate".into())),
        AsyncValidateOutcome::IgnoredStale
    );
    assert_eq!(
        form.complete_async_validation(&t2, Ok(())),
        AsyncValidateOutcome::Applied
    );
    assert!(form.is_valid());

    // Local JSON persistence roundtrip.
    let tmp_dir =
        std::env::temp_dir().join(format!("norel-contacts-store-test-{}", std::process::id()));
    let store = ContactsStore::at_path(tmp_dir.join("contacts.json"));
    assert_eq!(store.load().ok(), Some(None));
    let save_res = store.save(coord.records());
    assert!(save_res.is_ok(), "save json failed: {save_res:?}");
    let loaded = store.load();
    assert_eq!(loaded, Ok(Some(coord.records().to_vec())));
    let _ = std::fs::remove_file(store.path());
    let _ = std::fs::remove_dir(&tmp_dir);
}

#[test]
fn contact_matches_handles_ascii_and_unicode() {
    let ascii = Contact::new(1, "Alice Chen", "alice@norel.dev", "Design Systems Lead");
    assert!(ascii.matches("") && ascii.matches("ALICE") && ascii.matches("systems"));
    assert!(!ascii.matches("robotics"));

    let unicode = Contact::new(2, "Élodie 陈", "elodie@norel.dev", "架构师");
    assert!(unicode.matches("élodie") && unicode.matches("陈") && unicode.matches("架构"));
    assert!(!unicode.matches("design"));
}
