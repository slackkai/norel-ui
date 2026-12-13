#![forbid(unsafe_code)]

use norel_ui::gpui_kit::{App, Context, SharedString, Task, Window};
use norel_ui::upstream::{Disableable, IndexPath, ListDelegate, ListState, Selectable};
use norel_ui::{
    CustomSettingDescriptor, CustomSettingsCategory, DraftController, DraftSaveBlocked,
    DynamicSettingsModel, FieldErrors, FormValidate, NorelButton, NorelListRow, SaveOutcome,
    SelectionGuard, SettingValue, SettingsSchema, SwitchDecision, require_email, require_non_empty,
};

#[derive(Clone, Debug, PartialEq, Eq)]
struct ContactRecord {
    id: u64,
    name: String,
    email: String,
    role: String,
}

impl FormValidate for ContactRecord {
    fn validate(&self) -> FieldErrors {
        let mut errors = FieldErrors::new();
        require_non_empty(&mut errors, "name", &self.name, "Contact name is required");
        require_email(&mut errors, "email", &self.email, "Enter a valid email");
        errors
    }
}

struct ContactListDelegate {
    all: Vec<ContactRecord>,
    filtered: Vec<usize>,
    selected: Option<IndexPath>,
}

impl ListDelegate for ContactListDelegate {
    type Item = NorelListRow;

    fn perform_search(
        &mut self,
        query: &str,
        _window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        let needle = query.trim().to_lowercase();
        self.filtered = self
            .all
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                needle.is_empty()
                    || c.name.to_lowercase().contains(&needle)
                    || c.email.to_lowercase().contains(&needle)
                    || c.role.to_lowercase().contains(&needle)
            })
            .map(|(ix, _)| ix)
            .collect();
        cx.notify();
        Task::ready(())
    }

    fn items_count(&self, _section: usize, _cx: &App) -> usize {
        self.filtered.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _window: &mut Window,
        _cx: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        let &record_ix = self.filtered.get(ix.row)?;
        let contact = self.all.get(record_ix)?;
        Some(
            NorelListRow::new(
                ("contact-row", contact.id),
                SharedString::from(contact.name.clone()),
            )
            .subtitle(format!("{} · {}", contact.role, contact.email))
            .selected(self.selected == Some(ix)),
        )
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) {
        self.selected = ix;
        cx.notify();
    }
}

fn assert_selectable_and_disableable<T: Selectable + Disableable>(item: T) -> T {
    let item = item.secondary_selected(true).selected(true).disabled(false);
    assert!(item.is_selected());
    item
}

#[test]
fn norel_list_row_and_button_satisfy_upstream_list_delegate_and_traits() {
    fn assert_delegate<D: ListDelegate<Item = NorelListRow>>() {}
    assert_delegate::<ContactListDelegate>();

    let _row = assert_selectable_and_disableable(NorelListRow::new("c1", "Alice Chen"));
    let _btn = assert_selectable_and_disableable(NorelButton::new("b1").label("Save"));
}

#[test]
fn end_to_end_contact_crud_draft_validation_async_save_and_switch_guard() {
    let mut store = [
        ContactRecord {
            id: 1,
            name: "Alice Chen".into(),
            email: "alice@norel.dev".into(),
            role: "Lead Engineer".into(),
        },
        ContactRecord {
            id: 2,
            name: "Lin Wei".into(),
            email: "lin.wei@norel.dev".into(),
            role: "Robotics Ops".into(),
        },
    ];

    let mut active_id = store[0].id;
    assert_eq!(active_id, 1);
    let mut draft = DraftController::new(store[0].clone());
    let mut guard = SelectionGuard::new();

    // Clean switch proceeds immediately.
    assert_eq!(
        guard.request_switch(2_u64, draft.is_dirty()),
        SwitchDecision::Proceed(2)
    );
    active_id = 2;
    draft.reset_to(store[1].clone());

    // Edit invalid email -> validation blocks save cleanly.
    draft.edit(|c| c.email = "not-an-email".into());
    assert!(matches!(
        draft.begin_save(),
        Err(DraftSaveBlocked::ValidationFailed(ref errs)) if errs.contains("email")
    ));

    // Attempting to switch back to Alice while dirty triggers unsaved-changes confirmation.
    assert_eq!(
        guard.request_switch(1_u64, draft.is_dirty()),
        SwitchDecision::ConfirmUnsaved(1)
    );

    // Fix email, start async save, then type role update while save is in flight.
    draft.edit(|c| c.email = "lin@norel.dev".into());
    let (ticket1, snap1) = match draft.begin_save() {
        Ok(pair) => pair,
        Err(err) => panic!("expected save ticket, got {err:?}"),
    };
    draft.edit(|c| c.role = "Field Systems Lead".into());

    // First save finishes -> baseline updated, newer role edit stays dirty so switch waits!
    store[1] = snap1;
    let outcome1 = draft.complete_save(ticket1, Ok(()));
    assert_eq!(outcome1, SaveOutcome::CommittedWithPendingEdits);
    assert_eq!(guard.confirm_after_save(&outcome1), None);
    assert_eq!(active_id, 2);

    // Save the remaining role edit cleanly -> guard now releases switch to Alice.
    let (ticket2, snap2) = match draft.begin_save() {
        Ok(pair) => pair,
        Err(err) => panic!("expected second save ticket, got {err:?}"),
    };
    store[1] = snap2;
    let outcome2 = draft.complete_save(ticket2, Ok(()));
    assert_eq!(outcome2, SaveOutcome::CommittedClean);
    assert_eq!(guard.confirm_after_save(&outcome2), Some(1));
    assert_eq!(store[1].email, "lin@norel.dev");
    assert_eq!(store[1].role, "Field Systems Lead");
}

#[test]
fn host_defined_dynamic_settings_schema_works_without_12_item_limit() {
    let mut schema = SettingsSchema::new()
        .category(CustomSettingsCategory::new("general", "General"))
        .category(CustomSettingsCategory::new("sync", "Sync"));
    for idx in 0..20 {
        let cat = if idx < 10 { "general" } else { "sync" };
        schema = schema.item(CustomSettingDescriptor::toggle(
            format!("flag_{idx}"),
            cat,
            format!("Feature Flag {idx}"),
            idx % 2 == 0,
        ));
    }

    let mut model = DynamicSettingsModel::new(schema);
    assert_eq!(model.schema().items().len(), 20);
    assert_eq!(model.filtered_items().len(), 10);
    assert!(model.set_value("flag_0", SettingValue::Bool(false)));
    assert_eq!(model.dirty_count(), 1);
    assert!(model.undo());
    assert_eq!(model.dirty_count(), 0);
}
