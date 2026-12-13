#![forbid(unsafe_code)]

//! Standalone CRUD example: `List` + `NorelListRow: Selectable`, `NorelMasterDetail`,
//! `DraftController`, `NorelDirtyBar`, `SelectionGuard`, window persistence & live theme sync.

use std::{rc::Rc, time::Duration};

use norel_ui::gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use norel_ui::gpui_kit::{
    App, AppContext as _, Context, Entity, FontWeight, IntoElement, ParentElement as _, Render,
    SharedString, Styled as _, Subscription, Task, Window, div, px,
};
use norel_ui::norel_design::pane::ToastLevel;
use norel_ui::norel_design::preset::PresetId;
use norel_ui::upstream::{IndexPath, InputEvent, InputState, List, ListDelegate, ListState};
use norel_ui::{
    AvatarSize, DraftController, DraftSaveBlocked, FieldErrors, FormValidate, NorelApp,
    NorelAvatar, NorelBadge, NorelBadgeVariant, NorelButton, NorelDirtyBar, NorelField,
    NorelInputFrame, NorelListRow, NorelMasterDetail, NorelRoot, NorelSmoothScroll, NorelSurface,
    NorelTitlebar, SaveOutcome, SelectionGuard, SwitchDecision, SystemThemePolicy,
    UnsavedDialogOptions, active_design_preset, is_narrow_stage, open_unsaved_changes_dialog,
    require_email, require_non_empty, rgba_to_hsla,
};

#[derive(Clone, Debug, PartialEq, Eq)]
struct Contact {
    id: u64,
    name: String,
    email: String,
    role: String,
}

impl Contact {
    fn new(id: u64, name: &str, email: &str, role: &str) -> Self {
        Self {
            id,
            name: name.into(),
            email: email.into(),
            role: role.into(),
        }
    }

    fn matches(&self, q: &str) -> bool {
        q.is_empty()
            || [&self.name, &self.email, &self.role]
                .iter()
                .any(|s| s.to_lowercase().contains(q))
    }
}

impl FormValidate for Contact {
    fn validate(&self) -> FieldErrors {
        let mut errs = FieldErrors::new();
        require_non_empty(&mut errs, "name", &self.name, "Name is required");
        require_email(&mut errs, "email", &self.email, "Enter a valid email");
        require_non_empty(&mut errs, "role", &self.role, "Role is required");
        errs
    }
}

type PickFn = Rc<dyn Fn(u64, &mut Window, &mut App)>;

struct ContactListDelegate {
    contacts: Vec<Contact>,
    filtered: Vec<usize>,
    active_id: Option<u64>,
    selected_ix: Option<IndexPath>,
    on_pick: PickFn,
}

impl ContactListDelegate {
    fn sync_selected(&mut self) {
        self.selected_ix = self.active_id.and_then(|id| {
            self.filtered
                .iter()
                .position(|&row| self.contacts[row].id == id)
                .map(IndexPath::new)
        });
    }
}

impl ListDelegate for ContactListDelegate {
    type Item = NorelListRow;

    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        let q = query.trim().to_lowercase();
        self.filtered = self
            .contacts
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.matches(&q).then_some(i))
            .collect();
        self.sync_selected();
        cx.notify();
        Task::ready(())
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        self.filtered.len()
    }

    fn render_item(
        &mut self,
        ix: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) -> Option<Self::Item> {
        let c = self.contacts.get(*self.filtered.get(ix.row)?)?;
        Some(
            NorelListRow::new(("contact", c.id), SharedString::from(c.name.clone()))
                .leading(NorelAvatar::new(c.name.clone()).size(AvatarSize::Small))
                .subtitle(format!("{} · {}", c.role, c.email))
                .selected(self.active_id == Some(c.id)),
        )
    }

    fn set_selected_index(
        &mut self,
        ix: Option<IndexPath>,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) {
        self.selected_ix = ix;
        cx.notify();
    }

    fn confirm(&mut self, _: bool, w: &mut Window, cx: &mut Context<ListState<Self>>) {
        if let Some(c) = self
            .selected_ix
            .and_then(|ix| self.filtered.get(ix.row))
            .and_then(|&r| self.contacts.get(r))
        {
            (self.on_pick)(c.id, w, cx);
        }
    }
}

struct ContactsCrudApp {
    contacts: Vec<Contact>,
    active_id: Option<u64>,
    draft: DraftController<Contact>,
    guard: SelectionGuard<u64>,
    syncing: bool,
    list_state: Entity<ListState<ContactListDelegate>>,
    inputs: [Entity<InputState>; 3],
    _subs: Vec<Subscription>,
}

impl ContactsCrudApp {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let contacts = vec![
            Contact::new(1, "Alice Chen", "alice@norel.dev", "Design Systems Lead"),
            Contact::new(2, "Lin Wei", "lin.wei@norel.dev", "Robotics Firmware"),
            Contact::new(3, "Maya Patel", "maya@norel.dev", "Agent Runtime"),
        ];
        let first = contacts[0].clone();
        let weak = cx.weak_entity();
        let delegate = ContactListDelegate {
            filtered: (0..contacts.len()).collect(),
            contacts: contacts.clone(),
            active_id: Some(first.id),
            selected_ix: Some(IndexPath::new(0)),
            on_pick: Rc::new(move |id, w, cx| {
                drop(weak.update(cx, |a, cx| a.request_select(id, w, cx)));
            }),
        };
        let list_state = cx.new(|cx| ListState::new(delegate, w, cx).searchable(true));
        let inputs = [
            cx.new(|cx| InputState::new(w, cx).default_value(first.name.clone())),
            cx.new(|cx| InputState::new(w, cx).default_value(first.email.clone())),
            cx.new(|cx| InputState::new(w, cx).default_value(first.role.clone())),
        ];
        let setters: [fn(&mut Contact, String); 3] =
            [|c, v| c.name = v, |c, v| c.email = v, |c, v| c.role = v];
        let subs = inputs
            .iter()
            .zip(setters)
            .map(|(inp, assign)| {
                cx.subscribe_in(inp, w, move |this, st, ev: &InputEvent, _, cx| {
                    if !this.syncing
                        && matches!(ev, InputEvent::Change)
                        && this
                            .draft
                            .edit(|c| assign(c, st.read(cx).value().to_string()))
                    {
                        let _ = this.draft.validate();
                        cx.notify();
                    }
                })
            })
            .collect();
        Self {
            contacts,
            active_id: Some(first.id),
            draft: DraftController::new(first),
            guard: SelectionGuard::new(),
            syncing: false,
            list_state,
            inputs,
            _subs: subs,
        }
    }

    fn request_select(&mut self, target_id: u64, w: &mut Window, cx: &mut Context<Self>) {
        if self.active_id == Some(target_id) {
            return;
        }
        match self.guard.request_switch(target_id, self.draft.is_dirty()) {
            SwitchDecision::Proceed(id) => self.load_contact(Some(id), w, cx),
            SwitchDecision::ConfirmUnsaved(_) => {
                let (s, d, c) = (cx.weak_entity(), cx.weak_entity(), cx.weak_entity());
                open_unsaved_changes_dialog(
                    UnsavedDialogOptions::default(),
                    move |w, cx| drop(s.update(cx, |a, cx| a.save_draft(w, cx))),
                    move |w, cx| {
                        let _ = d.update(cx, |a, cx| {
                            if let Some(id) = a.guard.confirm_discard() {
                                a.load_contact(Some(id), w, cx);
                            }
                        });
                    },
                    move |_, cx| drop(c.update(cx, |a, cx| (a.guard.cancel(), cx.notify()))),
                    w,
                    cx,
                );
            }
        }
    }

    fn load_contact(&mut self, id: Option<u64>, w: &mut Window, cx: &mut Context<Self>) {
        self.active_id = id;
        if let Some(rec) = id
            .and_then(|k| self.contacts.iter().find(|c| c.id == k))
            .cloned()
        {
            self.draft.reset_to(rec);
            self.sync_inputs(w, cx);
        }
        self.sync_list(cx);
        cx.notify();
    }

    fn sync_inputs(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let cur = self.draft.draft().clone();
        self.syncing = true;
        for (input, val) in self.inputs.iter().zip([cur.name, cur.email, cur.role]) {
            input.update(cx, |i, cx| i.set_value(val, w, cx));
        }
        self.syncing = false;
    }

    fn sync_list(&self, cx: &mut Context<Self>) {
        let (contacts, active_id) = (self.contacts.clone(), self.active_id);
        self.list_state.update(cx, |state, cx| {
            let d = state.delegate_mut();
            d.contacts = contacts;
            d.active_id = active_id;
            d.sync_selected();
            cx.notify();
        });
    }

    fn save_draft(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let (ticket, snap) = match self.draft.begin_save() {
            Ok(pair) => pair,
            Err(DraftSaveBlocked::ValidationFailed(errs)) => {
                if let Some(msg) = errs.summary() {
                    NorelRoot::push_toast(ToastLevel::Warning, "Check form fields", msg, w, cx);
                }
                return cx.notify();
            }
            Err(_) => return,
        };
        cx.notify();
        cx.spawn_in(w, async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(120))
                .await;
            let _ = this.update_in(cx, |app, w, cx| {
                let outcome = app.draft.complete_save(ticket, Ok(()));
                if matches!(
                    outcome,
                    SaveOutcome::CommittedClean | SaveOutcome::CommittedWithPendingEdits
                ) {
                    if let Some(slot) = app.contacts.iter_mut().find(|c| c.id == snap.id) {
                        *slot = snap;
                    }
                    app.sync_list(cx);
                    NorelRoot::push_toast(
                        ToastLevel::Success,
                        "Contact saved",
                        app.draft.saved().name.clone(),
                        w,
                        cx,
                    );
                    if let Some(next) = app.guard.confirm_after_save(&outcome) {
                        app.load_contact(Some(next), w, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn add_contact(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let id = self.contacts.iter().map(|c| c.id).max().unwrap_or(0) + 1;
        self.contacts.push(Contact::new(
            id,
            &format!("New Contact {id}"),
            &format!("user{id}@norel.dev"),
            "Engineer",
        ));
        self.sync_list(cx);
        self.request_select(id, w, cx);
    }

    fn render_form(&self) -> impl IntoElement + use<> {
        let mut panel = NorelSurface::panel()
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(12.0));
        for (label, key, ix) in [
            ("Full Name", "name", 0),
            ("Email", "email", 1),
            ("Role", "role", 2),
        ] {
            panel = panel.child(
                NorelField::new(
                    label,
                    NorelInputFrame::new(&self.inputs[ix]).cleanable(true),
                )
                .required(true)
                .error_opt(self.draft.field_error(key)),
            );
        }
        NorelSmoothScroll::new("contact-form-scroll")
            .size_full()
            .child(div().p(px(16.0)).max_w(px(560.0)).child(panel))
    }

    fn render_dirty_bar(&self, cx: &Context<Self>) -> NorelDirtyBar {
        let err = self
            .draft
            .save_state()
            .error_message()
            .map(str::to_owned)
            .or_else(|| self.draft.errors().summary());
        NorelDirtyBar::new(
            "contact-dirty-bar",
            self.draft.is_dirty() || self.draft.is_saving(),
        )
        .saving(self.draft.is_saving())
        .can_undo(self.draft.can_undo())
        .error_message(err)
        .on_undo(cx.listener(|a, _, w, cx| {
            if a.draft.undo() {
                let _ = a.draft.validate();
                a.sync_inputs(w, cx);
                cx.notify();
            }
        }))
        .on_revert(cx.listener(|a, _, w, cx| {
            if a.draft.revert() {
                a.sync_inputs(w, cx);
                cx.notify();
            }
        }))
        .on_save(cx.listener(|a, _, w, cx| a.save_draft(w, cx)))
    }
}

impl Render for ContactsCrudApp {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let st = active_design_preset(cx).style;
        let name = self.draft.draft().name.clone();
        let master_hdr = h_flex()
            .items_center()
            .justify_between()
            .child(
                h_flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(Icon::new(IconName::User).small())
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Contacts")),
            )
            .child(
                NorelButton::new("contact-new")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Plus)
                    .aria_label("New contact")
                    .on_click(cx.listener(|a, _, w, cx| a.add_contact(w, cx))),
            );
        let detail_hdr = h_flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                h_flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(NorelAvatar::new(name.clone()).size(AvatarSize::Small))
                    .child(
                        div()
                            .text_size(px(st.typography.subheading_px))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba_to_hsla(st.colors.on_surface))
                            .child(name),
                    ),
            )
            .child(if self.draft.is_dirty() {
                NorelBadge::new("Unsaved").variant(NorelBadgeVariant::Warning)
            } else {
                NorelBadge::new("Synced").variant(NorelBadgeVariant::Success)
            });

        v_flex()
            .size_full()
            .child(NorelTitlebar::new("Norel Contacts CRUD"))
            .child(
                div().flex_1().min_h(px(0.0)).child(
                    NorelMasterDetail::new()
                        .narrow(is_narrow_stage(f32::from(w.viewport_size().width)))
                        .has_selection(self.active_id.is_some())
                        .master_header(master_hdr)
                        .master_content(List::new(&self.list_state).p(px(6.0)))
                        .detail_header(detail_hdr)
                        .detail_content(self.render_form())
                        .detail_footer(self.render_dirty_bar(cx))
                        .on_back(cx.listener(|a, _, w, cx| a.load_contact(None, w, cx))),
                ),
            )
    }
}

fn main() {
    NorelApp::new("Norel Contacts CRUD")
        .preset(PresetId::Precision)
        .persist_window_state("NorelContactsCrudExample")
        .follow_system_theme(SystemThemePolicy::Manual)
        .run(ContactsCrudApp::new);
}
