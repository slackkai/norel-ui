use std::cell::Cell;
use std::rc::Rc;

use crate::business::draft::{DraftSaveBlocked, SaveOutcome};
use crate::business::filtered_list::FilteredListModel;
use crate::business::form::{FormCore, ValidationMode};
use crate::business::validation::{FieldErrors, FormValidate, require_email, require_non_empty};
use crate::business::workflow::RecordCoordinator;
use crate::business::workflow_types::{
    DeleteOutcome, EditorTarget, NavDecision, RecordNav, RefreshOutcome, WorkflowSaveStart,
};
use crate::upstream::IndexPath;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Rec {
    id: u64,
    name: String,
    email: String,
}

impl Rec {
    fn new(id: u64, name: &str, email: &str) -> Self {
        Self {
            id,
            name: name.into(),
            email: email.into(),
        }
    }

    fn matches(&self, q: &str) -> bool {
        let q = q.trim().to_lowercase();
        q.is_empty()
            || self.name.to_lowercase().contains(&q)
            || self.email.to_lowercase().contains(&q)
    }
}

impl FormValidate for Rec {
    fn validate(&self) -> FieldErrors {
        let mut errs = FieldErrors::new();
        require_non_empty(&mut errs, "name", &self.name, "Name required");
        require_email(&mut errs, "email", &self.email, "Valid email required");
        errs
    }
}

fn make_setup() -> (RecordCoordinator<u64, Rec>, FormCore<Rec>) {
    let next_id = Rc::new(Cell::new(10_u64));
    let id_blank = Rc::clone(&next_id);
    let id_dup = Rc::clone(&next_id);
    let records = vec![
        Rec::new(1, "Alice", "alice@norel.dev"),
        Rec::new(2, "Bob", "bob@norel.dev"),
        Rec::new(3, "Cara", "cara@norel.dev"),
    ];
    let (coord, initial) = RecordCoordinator::new(
        records,
        |r: &Rec| r.id,
        move || {
            let id = id_blank.get();
            id_blank.set(id + 1);
            Rec::new(id, "", "")
        },
    );
    let coord = coord.with_duplicate_factory(move |src| {
        let id = id_dup.get();
        id_dup.set(id + 1);
        Rec::new(id, &format!("{} (Copy)", src.name), &src.email)
    });
    let form = FormCore::new(initial)
        .with_form_validate()
        .with_validation_mode(ValidationMode::OnChange);
    (coord, form)
}

#[test]
fn rapid_switching_duplicate_delete_active_and_close_guard_stay_consistent() {
    let (mut coord, mut form) = make_setup();
    let mut list = FilteredListModel::new(coord.records().to_vec(), |r: &Rec| r.id, Rec::matches)
        .with_active_key(coord.active_list_key());

    // Rapid clean switches stay exact.
    assert_eq!(
        coord.request_nav(RecordNav::Select(3), &mut form),
        NavDecision::Applied
    );
    assert_eq!(
        coord.request_nav(RecordNav::Select(2), &mut form),
        NavDecision::Applied
    );
    assert_eq!(
        coord.request_nav(RecordNav::Select(1), &mut form),
        NavDecision::Applied
    );
    assert_eq!(coord.target(), &EditorTarget::Existing(1));

    // Duplicate record 1 -> enters Creating(new_id), not inserted until saved.
    assert_eq!(
        coord.request_nav(RecordNav::Duplicate(1), &mut form),
        NavDecision::Applied
    );
    assert!(coord.is_creating());
    assert_eq!(coord.records().len(), 3);
    assert_eq!(form.draft().name, "Alice (Copy)");

    // Edit duplicate and save -> inserted cleanly and transitions to Existing.
    assert!(form.edit_field("email", |r| r.email = "alice.copy@norel.dev".into()));
    let (ticket, snap) = match coord.begin_save(false, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let dup_id = snap.id;
    let fin = coord.complete_save(ticket, snap, Ok(()), &mut form);
    assert!(fin.persisted);
    assert_eq!(coord.target(), &EditorTarget::Existing(dup_id));
    assert_eq!(coord.records().len(), 4);

    // Delete active record while filtered/sorted -> moves to visible neighbor.
    let _ = list.sync(coord.records().to_vec(), coord.active_list_key());
    let _ = list.set_sort(|a, b| a.name.cmp(&b.name));
    let neighbor = list.visible_neighbor_after_delete(&dup_id);
    assert_eq!(neighbor, Some(2));
    let del = coord.delete_record(&dup_id, neighbor, &mut form);
    assert_eq!(
        del,
        DeleteOutcome::Deleted {
            removed_key: dup_id,
            was_active: true,
            next_active: Some(2),
        }
    );
    assert_eq!(coord.target(), &EditorTarget::Existing(2));
    assert_eq!(form.draft().name, "Bob");
    assert_eq!(
        list.remove_key(&dup_id, coord.active_list_key()),
        Some(IndexPath::new(1))
    );

    // Guarded Close when dirty -> Save & Close approves close only after clean commit.
    assert!(form.edit_field("name", |r| r.name = "Bob Updated".into()));
    assert_eq!(
        coord.request_nav(RecordNav::Close, &mut form),
        NavDecision::ConfirmUnsaved(RecordNav::Close)
    );
    let (t_close, snap_close) = match coord.begin_save(true, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let fin_close = coord.complete_save(t_close, snap_close, Ok(()), &mut form);
    assert!(fin_close.persisted && fin_close.close_approved);
}

#[test]
fn refresh_while_editing_preserves_dirty_draft_and_flags_external_conflict_or_delete() {
    let (mut coord, mut form) = make_setup();
    assert_eq!(coord.target(), &EditorTarget::Existing(1));

    // Clean active record updates smoothly on external refresh.
    let updated = vec![
        Rec::new(1, "Alice Server", "alice@norel.dev"),
        Rec::new(2, "Bob", "bob@norel.dev"),
    ];
    assert_eq!(
        coord.refresh_records(updated, &mut form),
        RefreshOutcome::UpdatedActive
    );
    assert_eq!(form.draft().name, "Alice Server");
    assert!(!form.is_dirty());

    // Dirty active record NEVER gets overwritten by external refresh; baseline updates + conflict flagged.
    assert!(form.edit_field("name", |r| r.name = "Alice Local Edit".into()));
    let remote_v2 = vec![
        Rec::new(1, "Alice Remote V2", "alice@norel.dev"),
        Rec::new(2, "Bob", "bob@norel.dev"),
    ];
    assert_eq!(
        coord.refresh_records(remote_v2, &mut form),
        RefreshOutcome::PreservedDirtyDraft {
            baseline_changed: true,
            deleted_externally: false,
        }
    );
    assert_eq!(form.draft().name, "Alice Local Edit");
    assert_eq!(form.saved().name, "Alice Remote V2");
    assert!(coord.has_external_conflict());
    assert!(form.is_dirty());

    // External deletion while dirty preserves user's local draft for recovery.
    let without_one = vec![Rec::new(2, "Bob", "bob@norel.dev")];
    assert_eq!(
        coord.refresh_records(without_one.clone(), &mut form),
        RefreshOutcome::PreservedDirtyDraft {
            baseline_changed: false,
            deleted_externally: true,
        }
    );
    assert!(coord.is_deleted_externally());
    assert_eq!(form.draft().name, "Alice Local Edit");

    // Once reverted/clean, external deletion removes active selection cleanly.
    assert!(form.revert());
    assert_eq!(
        coord.refresh_records(without_one, &mut form),
        RefreshOutcome::ActiveRemoved {
            next_active: Some(2),
        }
    );
    assert_eq!(coord.target(), &EditorTarget::Existing(2));
    assert_eq!(form.draft().name, "Bob");
}

#[test]
fn edit_during_save_and_failed_save_never_leak_pending_switch_or_corrupt_state() {
    let (mut coord, mut form) = make_setup();
    assert!(form.edit_field("name", |r| r.name = "Alice v1".into()));
    assert_eq!(
        coord.request_nav(RecordNav::Select(2), &mut form),
        NavDecision::ConfirmUnsaved(RecordNav::Select(2))
    );
    let (t1, s1) = match coord.begin_save(true, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };

    // Delete & nav are blocked while saving.
    assert_eq!(
        coord.delete_record(&1, None, &mut form),
        DeleteOutcome::BlockedWhileSaving
    );
    assert_eq!(
        coord.request_nav(RecordNav::Select(3), &mut form),
        NavDecision::BlockedWhileSaving
    );
    assert_eq!(
        coord.begin_save(false, &mut form),
        WorkflowSaveStart::Blocked(DraftSaveBlocked::AlreadySaving)
    );

    // User keeps editing during save #1 -> commits v1, preserves v2 dirty, cancels pending jump.
    assert!(form.edit_field("name", |r| r.name = "Alice v2".into()));
    let fin1 = coord.complete_save(t1, s1, Ok(()), &mut form);
    assert_eq!(fin1.outcome, SaveOutcome::CommittedWithPendingEdits);
    assert!(fin1.persisted && !fin1.navigated);
    assert_eq!(coord.target(), &EditorTarget::Existing(1));
    assert!(!coord.guard().has_pending());
    assert_eq!(form.draft().name, "Alice v2");

    // Failed save keeps draft intact so user can edit further and retry cleanly.
    let (t2, s2) = match coord.begin_save(false, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let fin2 = coord.complete_save(t2, s2, Err("503 unavailable".into()), &mut form);
    assert_eq!(fin2.outcome, SaveOutcome::Failed("503 unavailable".into()));
    assert!(!fin2.persisted);
    assert!(form.is_dirty());
    assert!(form.edit_field("name", |r| r.name = "Alice v3".into()));
    let (t3, s3) = match coord.begin_save(false, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let fin3 = coord.complete_save(t3, s3, Ok(()), &mut form);
    assert_eq!(fin3.outcome, SaveOutcome::CommittedClean);
    assert_eq!(
        coord.record_by_key(&1).map(|r| r.name.as_str()),
        Some("Alice v3")
    );
}
