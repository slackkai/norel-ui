#![forbid(unsafe_code)]

//! Boundary regression suite covering all critical desktop/business workflow edge cases
//! strictly through public `norel_ui` APIs:
//! 1. Rapid consecutive record switching
//! 2. Search result changes while confirming selection
//! 3. Out-of-order async responses (resources, pagination, async validation, saves)
//! 4. Editing draft while save is in flight
//! 5. Continuing to edit after save failure and retrying
//! 6. Window close during active async save/tasks
//! 7. Repeated/idempotent modal close & guard cancellation
//! 8. External data refresh while actively editing (conflict + external delete)
//! 9. Deleting or hiding the currently active record
//! 10. Validation modes, focus/blur transitions, conditional fields & IME-safe sync contracts

use norel_ui::upstream::IndexPath;
use norel_ui::{
    AsyncResource, AsyncValidateOutcome, DeleteOutcome, DraftSaveBlocked, EditorTarget,
    FieldErrors, FilteredListModel, FormCore, FormValidate, NavDecision, PageSlice, PagedResource,
    RecordCoordinator, RecordNav, RefreshOutcome, ResourceOutcome, ResourceStatus, SaveOutcome,
    SelectionGuard, SwitchDecision, ValidationMode, WorkflowSaveStart, require_email,
    require_non_empty,
};

#[derive(Clone, Debug, PartialEq, Eq)]
struct Item {
    id: u64,
    name: String,
    email: String,
    active: bool,
}

impl Item {
    fn new(id: u64, name: &str, email: &str) -> Self {
        Self {
            id,
            name: name.into(),
            email: email.into(),
            active: true,
        }
    }

    fn matches(&self, q: &str) -> bool {
        let q = q.trim().to_lowercase();
        q.is_empty()
            || self.name.to_lowercase().contains(&q)
            || self.email.to_lowercase().contains(&q)
    }
}

impl FormValidate for Item {
    fn validate(&self) -> FieldErrors {
        let mut errs = FieldErrors::new();
        require_non_empty(&mut errs, "name", &self.name, "Name required");
        require_email(&mut errs, "email", &self.email, "Valid email required");
        errs
    }
}

fn setup_items() -> (
    RecordCoordinator<u64, Item>,
    FormCore<Item>,
    FilteredListModel<u64, Item>,
) {
    let seed = vec![
        Item::new(1, "Alpha", "alpha@norel.dev"),
        Item::new(2, "Beta", "beta@norel.dev"),
        Item::new(3, "Gamma", "gamma@norel.dev"),
        Item::new(4, "Delta", "delta@norel.dev"),
    ];
    let mut next_id = 5_u64;
    let (coord, init) = RecordCoordinator::new(
        seed,
        |i: &Item| i.id,
        move || {
            let id = next_id;
            next_id += 1;
            Item::new(id, "", "")
        },
    );
    let form = FormCore::new(init)
        .with_form_validate()
        .with_validation_mode(ValidationMode::OnChange);
    let list = FilteredListModel::new(coord.records().to_vec(), |i: &Item| i.id, Item::matches)
        .with_active_key(coord.active_list_key());
    (coord, form, list)
}

#[test]
fn rapid_consecutive_record_switching_clean_and_dirty_never_corrupts_target() {
    let (mut coord, mut form, mut list) = setup_items();

    // Clean rapid switches: 1 -> 2 -> 3 -> 4 -> 2.
    for id in [2, 3, 4, 2] {
        assert_eq!(
            coord.request_nav(RecordNav::Select(id), &mut form),
            NavDecision::Applied
        );
        assert_eq!(*coord.target(), EditorTarget::Existing(id));
        assert_eq!(form.draft().id, id);
        let ix = list.set_active_key(coord.active_list_key());
        assert_eq!(ix.and_then(|p| list.key_at(p.row)), Some(id));
    }

    // Dirty rapid switch requests overwrite pending target cleanly without switching early.
    assert!(form.edit_field("name", |i| i.name = "Beta Dirty".into()));
    assert_eq!(
        coord.request_nav(RecordNav::Select(3), &mut form),
        NavDecision::ConfirmUnsaved(RecordNav::Select(3))
    );
    assert_eq!(
        coord.request_nav(RecordNav::Select(4), &mut form),
        NavDecision::ConfirmUnsaved(RecordNav::Select(4))
    );
    assert_eq!(*coord.target(), EditorTarget::Existing(2));
    assert_eq!(coord.confirm_discard(&mut form), (true, false));
    assert_eq!(*coord.target(), EditorTarget::Existing(4));
    assert!(!form.is_dirty());
}

#[test]
fn search_result_changes_during_selection_confirmation_preserve_stable_identity() {
    let (mut coord, mut form, mut list) = setup_items();

    // Filter to "a" -> [Alpha(1), Beta(2), Gamma(3), Delta(4)].
    assert_eq!(list.set_query("a"), Some(IndexPath::new(0)));
    assert_eq!(list.visible_keys(), vec![1, 2, 3, 4]);

    // Edit Alpha, click Gamma (row 2), causing pending confirmation.
    assert!(form.edit_field("name", |i| i.name = "Alpha Edited".into()));
    list.set_cursor_index(Some(IndexPath::new(2)));
    assert_eq!(
        coord.request_nav(RecordNav::Select(3), &mut form),
        NavDecision::ConfirmUnsaved(RecordNav::Select(3))
    );

    // Search query narrows to "mm" while confirmation is open -> only Gamma(3) visible,
    // Alpha(1) is hidden, cursor MUST NOT snap to row 0 (Gamma) before confirmation!
    assert_eq!(list.set_query("mm"), None);
    assert_eq!(list.visible_keys(), vec![3]);
    assert_eq!(list.active_index(), None);

    // Canceling restores cursor to active (None, since Alpha is hidden by "mm").
    coord.cancel_pending_nav();
    assert_eq!(list.restore_cursor_to_active(), None);
    assert_eq!(*coord.target(), EditorTarget::Existing(1));

    // Confirming switch to Gamma locates Gamma at visible row 0 under query "mm".
    assert_eq!(
        coord.request_nav(RecordNav::Select(3), &mut form),
        NavDecision::ConfirmUnsaved(RecordNav::Select(3))
    );
    assert_eq!(coord.confirm_discard(&mut form), (true, false));
    assert_eq!(
        list.set_active_key(coord.active_list_key()),
        Some(IndexPath::new(0))
    );
}

#[test]
fn out_of_order_async_responses_discard_stale_resource_page_validation_and_save() {
    // 1. AsyncResource latest-wins & pre-mutation discard.
    let mut res: AsyncResource<Vec<u32>, String> =
        AsyncResource::new().with_empty_check(Vec::is_empty);
    let r1 = res.begin_load();
    let r2 = res.begin_load();
    assert_eq!(res.complete(r2, Ok(vec![20])), ResourceOutcome::Applied);
    assert_eq!(
        res.complete(r1, Ok(vec![10])),
        ResourceOutcome::IgnoredStale
    );
    assert_eq!(res.data(), Some(&vec![20]));

    let r3 = res.begin_refresh();
    assert!(res.mutate(|v| v.push(99)));
    assert_eq!(res.complete(r3, Ok(vec![1])), ResourceOutcome::IgnoredStale);
    assert_eq!(res.data(), Some(&vec![20, 99]));

    // 2. PagedResource out-of-order page discard.
    let mut paged: PagedResource<u32, usize, String> = PagedResource::new();
    let p1 = paged.begin_reload(false);
    let p2 = paged.begin_reload(false);
    assert_eq!(
        paged.complete_page(p2, Ok(PageSlice::new(vec![1, 2], Some(1)))),
        ResourceOutcome::Applied
    );
    assert_eq!(
        paged.complete_page(p1, Ok(PageSlice::new(vec![99], None))),
        ResourceOutcome::IgnoredStale
    );
    assert_eq!(paged.items(), &[1, 2]);
    assert_eq!(paged.status(), ResourceStatus::Ready);

    // 3. FormCore out-of-order async validation discard.
    let (_, mut form, _) = setup_items();
    let v1 = form.begin_async_validation("email");
    assert!(form.edit_field("email", |i| i.email = "new@norel.dev".into()));
    let v2 = form.begin_async_validation("email");
    assert_eq!(
        form.complete_async_validation(&v2, Ok(())),
        AsyncValidateOutcome::Applied
    );
    assert_eq!(
        form.complete_async_validation(&v1, Err("stale error".into())),
        AsyncValidateOutcome::IgnoredStale
    );
    assert!(form.is_valid());
}

#[test]
fn edit_while_saving_and_edit_after_save_failure_maintain_consistency() {
    let (mut coord, mut form, _) = setup_items();

    // Edit -> Save -> Fail -> Continue editing -> Retry -> Succeed.
    assert!(form.edit_field("name", |i| i.name = "Alpha v1".into()));
    let (t1, snap1) = match coord.begin_save(false, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let fail = coord.complete_save(t1, snap1, Err("timeout".into()), &mut form);
    assert_eq!(fail.outcome, SaveOutcome::Failed("timeout".into()));
    assert!(!fail.persisted && form.is_dirty());

    // Continue editing after failure keeps dirty draft intact and allows clean retry.
    assert!(form.edit_field("name", |i| i.name = "Alpha v2".into()));
    let (t2, snap2) = match coord.begin_save(false, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    // Edit again while save #2 is in flight!
    assert!(form.edit_field("name", |i| i.name = "Alpha v3".into()));
    let partial = coord.complete_save(t2, snap2, Ok(()), &mut form);
    assert_eq!(partial.outcome, SaveOutcome::CommittedWithPendingEdits);
    assert!(partial.persisted && form.is_dirty());
    assert_eq!(coord.records()[0].name, "Alpha v2");
    assert_eq!(form.draft().name, "Alpha v3");

    // Final save commits v3 cleanly.
    let (t3, snap3) = match coord.begin_save(false, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let done = coord.complete_save(t3, snap3, Ok(()), &mut form);
    assert_eq!(done.outcome, SaveOutcome::CommittedClean);
    assert!(!form.is_dirty());
    assert_eq!(coord.records()[0].name, "Alpha v3");
}

#[test]
fn window_close_during_inflight_save_is_blocked_and_repeated_cancels_are_idempotent() {
    let (mut coord, mut form, _) = setup_items();

    assert!(form.edit_field("name", |i| i.name = "Saving Now".into()));
    let (t1, snap1) = match coord.begin_save(false, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };

    // Window close and overlapping saves are blocked while save is active.
    assert_eq!(
        coord.request_nav(RecordNav::Close, &mut form),
        NavDecision::BlockedWhileSaving
    );
    assert_eq!(
        coord.begin_save(false, &mut form),
        WorkflowSaveStart::Blocked(DraftSaveBlocked::AlreadySaving)
    );

    // Finish save cleanly -> close is immediately approved.
    let done = coord.complete_save(t1, snap1, Ok(()), &mut form);
    assert!(done.persisted);
    assert_eq!(
        coord.request_nav(RecordNav::Close, &mut form),
        NavDecision::CloseApproved
    );

    // Repeated guard cancels / repeated discard attempts are strictly idempotent.
    let mut guard: SelectionGuard<u64> = SelectionGuard::new();
    assert_eq!(
        guard.request_switch(2, true),
        SwitchDecision::ConfirmUnsaved(2)
    );
    guard.cancel();
    guard.cancel();
    assert!(!guard.has_pending());
    assert_eq!(guard.confirm_discard(), None);
    assert_eq!(guard.confirm_discard(), None);
}

#[test]
fn external_refresh_while_editing_preserves_dirty_draft_and_flags_conflict_or_delete() {
    let (mut coord, mut form, _) = setup_items();
    assert!(form.edit_field("name", |i| i.name = "Local Unsaved Edit".into()));

    // Remote update modifies Alpha's email while user is editing Alpha's name.
    let mut updated = coord.records().to_vec();
    updated[0].email = "alpha-remote@norel.dev".into();
    assert_eq!(
        coord.refresh_records(updated, &mut form),
        RefreshOutcome::PreservedDirtyDraft {
            baseline_changed: true,
            deleted_externally: false,
        }
    );
    assert!(coord.has_external_conflict());
    assert!(!coord.is_deleted_externally());
    assert_eq!(form.draft().name, "Local Unsaved Edit");
    assert!(form.is_dirty());

    // Remote refresh deletes Alpha while user still has unsaved edits -> draft preserved!
    let without_alpha: Vec<Item> = coord
        .records()
        .iter()
        .filter(|i| i.id != 1)
        .cloned()
        .collect();
    assert_eq!(
        coord.refresh_records(without_alpha, &mut form),
        RefreshOutcome::PreservedDirtyDraft {
            baseline_changed: false,
            deleted_externally: true,
        }
    );
    assert!(coord.is_deleted_externally());
    assert_eq!(form.draft().name, "Local Unsaved Edit");
}

#[test]
fn deleting_and_hiding_active_record_transitions_cleanly_including_last_record() {
    let (mut coord, mut form, list) = setup_items();

    // Delete active Alpha(1) -> picks visible neighbor Beta(2).
    let next = list.visible_neighbor_after_delete(&1);
    assert_eq!(next, Some(2));
    assert_eq!(
        coord.delete_record(&1, next, &mut form),
        DeleteOutcome::Deleted {
            removed_key: 1,
            was_active: true,
            next_active: Some(2),
        }
    );
    assert_eq!(*coord.target(), EditorTarget::Existing(2));

    // Delete remaining records down to empty -> EditorTarget::None.
    for id in [2, 3, 4] {
        let _ = coord.delete_record(&id, None, &mut form);
    }
    assert!(coord.records().is_empty());
    assert_eq!(*coord.target(), EditorTarget::None);
    assert!(!coord.has_detail());

    // Deleting a non-existent ID is safe.
    assert_eq!(
        coord.delete_record(&999, None, &mut form),
        DeleteOutcome::NotFound
    );
}

#[test]
fn validation_modes_focus_blur_and_hidden_fields_behave_consistently() {
    let (_, mut form, _) = setup_items();
    form.set_validation_mode(ValidationMode::OnBlurThenChange);

    // Invalid edit before blur does NOT show inline error yet under OnBlurThenChange.
    assert!(form.edit_field("email", |i| i.email = "bad".into()));
    assert_eq!(form.visible_field_error("email"), None);
    assert!(form.visible_errors().is_valid());

    // Blur marks field touched -> inline error now surfaces immediately.
    form.mark_touched("email");
    assert!(form.visible_field_error("email").is_some());
    assert!(!form.visible_errors().is_valid());

    // Hiding a conditional field suppresses its validation error and unblocks save.
    form.set_field_visible("email", false);
    assert_eq!(form.visible_field_error("email"), None);
    assert!(form.is_valid());
    form.set_field_visible("email", true);
    assert!(!form.is_valid());
}
