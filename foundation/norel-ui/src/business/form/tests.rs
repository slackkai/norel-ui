use crate::business::draft::{DraftSaveBlocked, SaveOutcome};
use crate::business::validation::{
    FieldErrors, FormValidate, require_email, require_non_empty, require_range,
};

use super::{AsyncValidateOutcome, FormCore, ValidationMode};

#[derive(Clone, Debug, PartialEq)]
struct Profile {
    name: String,
    email: String,
    password: String,
    confirm_password: String,
    port: u16,
    custom_endpoint: String,
}

impl Profile {
    fn sample() -> Self {
        Self {
            name: "Alice".into(),
            email: "alice@norel.dev".into(),
            password: "secret".into(),
            confirm_password: "secret".into(),
            port: 8080,
            custom_endpoint: String::new(),
        }
    }
}

impl FormValidate for Profile {
    fn validate(&self) -> FieldErrors {
        let mut errs = FieldErrors::new();
        require_non_empty(&mut errs, "name", &self.name, "Name is required");
        require_email(&mut errs, "email", &self.email, "Enter a valid email");
        require_range(
            &mut errs,
            "port",
            self.port,
            1024,
            65535,
            "Port out of range",
        );
        if self.password != self.confirm_password {
            errs.insert("confirm_password", "Passwords must match");
        }
        require_non_empty(
            &mut errs,
            "custom_endpoint",
            &self.custom_endpoint,
            "Endpoint required when enabled",
        );
        errs
    }
}

#[test]
fn validation_modes_cross_field_and_hidden_fields_behave_accurately() {
    let mut form = FormCore::new(Profile::sample())
        .with_form_validate()
        .with_validation_mode(ValidationMode::OnBlurThenChange);
    // Hide optional conditional field initially so its validator error does not block submit.
    form.set_field_visible("custom_endpoint", false);

    // Edit email to invalid before blurring -> OnBlurThenChange hides error until touched/submitted.
    assert!(form.edit_field("email", |p| p.email = "bad".into()));
    assert!(form.is_dirty());
    assert!(form.is_field_dirty("email"));
    assert!(!form.is_touched("email"));
    assert_eq!(form.visible_field_error("email"), None);

    // Blur reveals the validation error, then fixing it clears immediately on change.
    form.mark_touched("email");
    assert!(form.is_touched("email"));
    assert_eq!(
        form.visible_field_error("email"),
        Some("Enter a valid email")
    );
    assert!(form.edit_field("email", |p| p.email = "alice@ok.dev".into()));
    assert_eq!(form.visible_field_error("email"), None);

    // Cross-field password mismatch check.
    assert!(form.edit_field("confirm_password", |p| p.confirm_password = "other".into()));
    form.mark_touched("confirm_password");
    assert_eq!(
        form.visible_field_error("confirm_password"),
        Some("Passwords must match")
    );
    assert!(matches!(
        form.begin_save(),
        Err(DraftSaveBlocked::ValidationFailed(ref errs)) if errs.contains("confirm_password")
    ));
    assert!(form.is_submitted());

    // Fix cross-field error -> hidden `custom_endpoint` stays excluded so save succeeds!
    assert!(form.edit_field("confirm_password", |p| p.confirm_password = "secret".into()));
    let (ticket, snap) = match form.begin_save() {
        Ok(pair) => pair,
        Err(err) => panic!("expected clean save start, got {err:?}"),
    };
    assert_eq!(snap.email, "alice@ok.dev");
    assert_eq!(
        form.complete_save(ticket, Ok(())),
        SaveOutcome::CommittedClean
    );
    assert!(!form.is_dirty());
    assert!(!form.is_field_dirty("email"));

    // Revealing `custom_endpoint` immediately makes its validation active again.
    form.set_field_visible("custom_endpoint", true);
    assert!(!form.validate_now());
    assert_eq!(
        form.field_error("custom_endpoint"),
        Some("Endpoint required when enabled")
    );
}

#[test]
fn parse_errors_and_async_validation_reject_stale_responses_and_block_save() {
    let mut form = FormCore::new(Profile::sample())
        .with_form_validate()
        .with_validation_mode(ValidationMode::OnChange);
    form.set_field_visible("custom_endpoint", false);

    // Simulated invalid numeric draft text preserves last valid model value & blocks save.
    assert!(form.set_parse_error("port", Some("Enter a valid port".into())));
    assert!(form.is_dirty());
    assert_eq!(form.visible_field_error("port"), Some("Enter a valid port"));
    assert!(matches!(
        form.begin_save(),
        Err(DraftSaveBlocked::ValidationFailed(ref errs)) if errs.contains("port")
    ));

    // Valid numeric edit clears parse error.
    assert!(form.edit_field("port", |p| p.port = 9090));
    assert_eq!(form.visible_field_error("port"), None);

    // Async validation: start ticket #1, supersede with edit + ticket #2 -> #1 must be ignored.
    let t1 = form.begin_async_validation("email");
    assert!(form.is_validating());
    assert!(form.is_field_validating("email"));

    assert!(form.edit_field("email", |p| p.email = "taken@norel.dev".into()));
    assert!(!form.is_field_validating("email"));
    assert_eq!(
        form.complete_async_validation(&t1, Err("Stale error".into())),
        AsyncValidateOutcome::IgnoredStale
    );
    assert_eq!(form.field_error("email"), None);

    // Start ticket #2 on current revision -> applies cleanly and blocks save.
    let t2 = form.begin_async_validation("email");
    assert_eq!(
        form.complete_async_validation(&t2, Err("Email already in use".into())),
        AsyncValidateOutcome::Applied
    );
    assert!(!form.is_validating());
    assert_eq!(
        form.visible_field_error("email"),
        Some("Email already in use")
    );
    assert!(matches!(
        form.begin_save(),
        Err(DraftSaveBlocked::ValidationFailed(ref errs)) if errs.contains("email")
    ));

    // Resetting to a new record invalidates all active async checks and clears dirty/touched state.
    let t3 = form.begin_async_validation("email");
    form.reset_to(Profile::sample());
    assert_eq!(
        form.complete_async_validation(&t3, Err("Old record error".into())),
        AsyncValidateOutcome::IgnoredStale
    );
    assert!(!form.is_dirty());
    assert!(!form.any_touched());
    assert!(!form.is_validating());
}

#[test]
fn hundred_field_form_tracks_undo_redo_revert_and_per_field_metadata() {
    #[derive(Clone, PartialEq, Eq)]
    struct BigForm {
        fields: Vec<String>,
    }

    let initial = BigForm {
        fields: (0..100).map(|i| format!("val-{i}")).collect(),
    };
    let mut form = FormCore::new(initial).with_validator(|f| {
        let mut errs = FieldErrors::new();
        for (ix, v) in f.fields.iter().enumerate() {
            if v.trim().is_empty() {
                errs.insert(format!("f{ix}"), "Required");
            }
        }
        errs
    });

    assert!(form.edit_field("f42", |f| f.fields[42] = "updated".into()));
    assert!(form.edit_field("f99", |f| f.fields[99] = String::new()));
    assert!(form.is_dirty());
    assert!(form.is_field_dirty("f42"));
    assert!(form.is_field_dirty("f99"));
    assert!(!form.is_field_dirty("f0"));

    form.mark_touched("f99");
    assert_eq!(form.visible_field_error("f99"), Some("Required"));
    assert_eq!(form.visible_field_error("f42"), None);

    assert!(form.undo());
    assert_eq!(form.draft().fields[99], "val-99");
    assert_eq!(form.visible_field_error("f99"), None);
    assert!(form.can_redo());
    assert!(form.redo());
    assert_eq!(form.draft().fields[99], "");

    assert!(form.revert());
    assert!(!form.is_dirty());
    assert_eq!(form.draft().fields[42], "val-42");
    assert_eq!(form.draft().fields[99], "val-99");
}
