use super::{DraftController, DraftSaveBlocked, SaveOutcome, SaveState};
use crate::business::validation::{FieldErrors, FormValidate, require_email, require_non_empty};

#[derive(Clone, Debug, PartialEq, Eq)]
struct Contact {
    name: String,
    email: String,
}

impl FormValidate for Contact {
    fn validate(&self) -> FieldErrors {
        let mut errors = FieldErrors::new();
        require_non_empty(&mut errors, "name", &self.name, "Name is required");
        require_email(&mut errors, "email", &self.email, "Valid email required");
        errors
    }
}

fn alice() -> Contact {
    Contact {
        name: "Alice".into(),
        email: "alice@norel.dev".into(),
    }
}

#[test]
fn draft_tracks_dirty_undo_redo_revert_and_validation() {
    let mut ctrl = DraftController::new(alice()).with_max_history(2);
    assert!(!ctrl.is_dirty());
    assert_eq!(ctrl.begin_save(), Err(DraftSaveBlocked::Clean));

    assert!(ctrl.edit(|c| c.name = "  ".into()));
    assert!(ctrl.is_dirty());
    assert!(matches!(
        ctrl.begin_save(),
        Err(DraftSaveBlocked::ValidationFailed(ref errs)) if errs.contains("name")
    ));
    assert_eq!(ctrl.field_error("name"), Some("Name is required"));

    assert!(ctrl.edit(|c| c.name = "Alice Chen".into()));
    assert!(ctrl.edit(|c| c.email = "alice.chen@norel.dev".into()));
    assert!(ctrl.validate());
    assert!(ctrl.can_undo());

    // Bounded history (max 2) undoes email then name change.
    assert!(ctrl.undo());
    assert_eq!(ctrl.draft().email, "alice@norel.dev");
    assert!(ctrl.can_redo());
    assert!(ctrl.redo());
    assert_eq!(ctrl.draft().email, "alice.chen@norel.dev");

    // Revert restores saved baseline and can itself be undone.
    assert!(ctrl.revert());
    assert!(!ctrl.is_dirty());
    assert_eq!(ctrl.draft(), &alice());
    assert!(ctrl.undo());
    assert_eq!(ctrl.draft().name, "Alice Chen");
}

#[test]
fn async_save_preserves_concurrent_edits_rejects_stale_and_recovers_failures() {
    let mut ctrl = DraftController::new(alice());
    ctrl.edit(|c| c.name = "Alice v1".into());

    let (t1, snap1) = match ctrl.begin_save() {
        Ok(pair) => pair,
        Err(err) => panic!("unexpected block: {err:?}"),
    };
    assert_eq!(snap1.name, "Alice v1");
    assert!(ctrl.is_saving());
    assert_eq!(ctrl.begin_save(), Err(DraftSaveBlocked::AlreadySaving));

    // User keeps editing while save #1 is still in flight.
    ctrl.edit(|c| c.name = "Alice v2".into());
    assert!(ctrl.has_edits_beyond_inflight());

    // Save #1 finishes cleanly: baseline advances to v1, newer draft v2 stays dirty!
    assert_eq!(
        ctrl.complete_save(t1, Ok(())),
        SaveOutcome::CommittedWithPendingEdits
    );
    assert_eq!(ctrl.saved().name, "Alice v1");
    assert_eq!(ctrl.draft().name, "Alice v2");
    assert!(ctrl.is_dirty());

    // Start save #2, then simulate network failure -> draft & saved stay intact for retry.
    let (t2, _) = match ctrl.begin_save() {
        Ok(pair) => pair,
        Err(err) => panic!("unexpected block: {err:?}"),
    };
    assert_eq!(
        ctrl.complete_save(t2, Err("network timeout".into())),
        SaveOutcome::Failed("network timeout".into())
    );
    assert_eq!(ctrl.save_state().error_message(), Some("network timeout"));
    assert_eq!(ctrl.draft().name, "Alice v2");
    assert_eq!(ctrl.saved().name, "Alice v1");

    // Retry save #3, then edit + supersede with save #4; out-of-order #3 completion is ignored.
    let (t3, _) = match ctrl.begin_save() {
        Ok(pair) => pair,
        Err(err) => panic!("unexpected block: {err:?}"),
    };
    ctrl.edit(|c| c.name = "Alice v3".into());
    let (t4, snap4) = match ctrl.begin_save() {
        Ok(pair) => pair,
        Err(err) => panic!("unexpected block: {err:?}"),
    };
    assert_eq!(snap4.name, "Alice v3");
    assert_eq!(ctrl.complete_save(t3, Ok(())), SaveOutcome::IgnoredStale);
    assert_eq!(ctrl.complete_save(t4, Ok(())), SaveOutcome::CommittedClean);
    assert!(!ctrl.is_dirty());
    assert!(matches!(ctrl.save_state(), SaveState::Saved { .. }));

    // Switching record invalidates any prior in-flight ticket.
    ctrl.edit(|c| c.name = "Alice v4".into());
    let (t5, _) = match ctrl.begin_save() {
        Ok(pair) => pair,
        Err(err) => panic!("unexpected block: {err:?}"),
    };
    ctrl.reset_to(Contact {
        name: "Bob".into(),
        email: "bob@norel.dev".into(),
    });
    assert_eq!(ctrl.complete_save(t5, Ok(())), SaveOutcome::IgnoredStale);
    assert_eq!(ctrl.draft().name, "Bob");
    assert!(!ctrl.is_dirty());
}
