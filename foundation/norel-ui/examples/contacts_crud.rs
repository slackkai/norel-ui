#![forbid(unsafe_code)]

//! Standalone CRUD example: `List` + `FilteredListDelegate` + `NorelListRow: Selectable`,
//! `NorelMasterDetail`, `DraftController`, `NorelDirtyBar`, `SelectionGuard`, window persistence
//! & live theme sync.

#[path = "contacts_crud/state.rs"]
mod state;

use std::time::Duration;

use norel_ui::gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use norel_ui::gpui_kit::{
    AppContext as _, Context, Entity, FontWeight, IntoElement, ParentElement as _, Render,
    SharedString, Styled as _, Subscription, Window, div, px,
};
use norel_ui::norel_design::pane::ToastLevel;
use norel_ui::norel_design::preset::PresetId;
use norel_ui::upstream::{InputEvent, InputState, List, ListState};
use norel_ui::{
    AvatarSize, FilteredListDelegate, FilteredListModel, NorelApp, NorelAvatar, NorelBadge,
    NorelBadgeSize, NorelBadgeVariant, NorelButton, NorelDirtyBar, NorelField, NorelInputFrame,
    NorelListRow, NorelMasterDetail, NorelRoot, NorelSmoothScroll, NorelSurface, NorelTitlebar,
    SaveOutcome, SystemThemePolicy, UnsavedDialogOptions, active_design_preset, is_narrow_stage,
    open_unsaved_changes_dialog, restore_filtered_list_selection, rgba_to_hsla,
    set_filtered_list_active, subscribe_filtered_list, sync_filtered_list,
};
use state::{Contact, ContactNav, ContactsCrudState, NavStep, SaveStart};

struct ContactsCrudApp {
    state: ContactsCrudState,
    syncing: bool,
    list_state: Entity<ListState<FilteredListDelegate<u64, Contact>>>,
    inputs: [Entity<InputState>; 3],
    _subs: Vec<Subscription>,
}

impl ContactsCrudApp {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = ContactsCrudState::with_sample_contacts();
        let model = FilteredListModel::new(
            state.contacts().to_vec(),
            |c: &Contact| c.id,
            Contact::matches,
        )
        .with_active_key(state.active_list_id());
        let delegate = FilteredListDelegate::new(model, |c, is_active, _, _| {
            let mut row = NorelListRow::new(("contact", c.id), SharedString::from(c.name.clone()))
                .leading(NorelAvatar::new(c.name.clone()).size(AvatarSize::Small))
                .subtitle(format!("{} · {}", c.role, c.email))
                .active(is_active);
            if is_active {
                row = row.trailing(
                    NorelBadge::new("Current")
                        .size(NorelBadgeSize::Small)
                        .variant(NorelBadgeVariant::Primary),
                );
            }
            row
        });
        let list_state = cx.new(|cx| delegate.into_list_state(true, w, cx));

        let initial = state.draft().draft().clone();
        let inputs = [
            cx.new(|cx| InputState::new(w, cx).default_value(initial.name)),
            cx.new(|cx| InputState::new(w, cx).default_value(initial.email)),
            cx.new(|cx| InputState::new(w, cx).default_value(initial.role)),
        ];
        let setters: [fn(&mut Contact, String); 3] =
            [|c, v| c.name = v, |c, v| c.email = v, |c, v| c.role = v];
        let mut subs: Vec<Subscription> = inputs
            .iter()
            .zip(setters)
            .map(|(inp, assign)| {
                cx.subscribe_in(inp, w, move |this, st, ev: &InputEvent, _, cx| {
                    if !this.syncing
                        && matches!(ev, InputEvent::Change)
                        && this
                            .state
                            .edit(|c| assign(c, st.read(cx).value().to_string()))
                    {
                        cx.notify();
                    }
                })
            })
            .collect();
        subs.push(subscribe_filtered_list(
            &list_state,
            w,
            cx,
            |this, id, w, cx| {
                this.request_nav(ContactNav::Select(id), w, cx);
            },
        ));

        Self {
            state,
            syncing: false,
            list_state,
            inputs,
            _subs: subs,
        }
    }

    fn request_nav(&mut self, nav: ContactNav, w: &mut Window, cx: &mut Context<Self>) {
        match self.state.request_nav(nav) {
            NavStep::NoOp => {
                restore_filtered_list_selection(&self.list_state, w, cx);
                cx.notify();
            }
            NavStep::BlockedWhileSaving => {
                restore_filtered_list_selection(&self.list_state, w, cx);
                NorelRoot::push_toast(
                    ToastLevel::Info,
                    "Save in progress",
                    "Wait for the current save to finish before switching records.",
                    w,
                    cx,
                );
                cx.notify();
            }
            NavStep::Applied => {
                self.sync_inputs(w, cx);
                self.sync_list_active(w, cx);
                cx.notify();
            }
            NavStep::ConfirmUnsaved(_) => {
                let (s, d, c) = (cx.weak_entity(), cx.weak_entity(), cx.weak_entity());
                open_unsaved_changes_dialog(
                    UnsavedDialogOptions::default(),
                    move |w, cx| drop(s.update(cx, |a, cx| a.save_draft(true, w, cx))),
                    move |w, cx| drop(d.update(cx, |a, cx| a.discard_and_continue(w, cx))),
                    move |w, cx| drop(c.update(cx, |a, cx| a.cancel_pending_nav(w, cx))),
                    w,
                    cx,
                );
            }
        }
    }

    fn discard_and_continue(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.state.confirm_discard() {
            self.sync_inputs(w, cx);
            self.sync_list_active(w, cx);
        } else {
            restore_filtered_list_selection(&self.list_state, w, cx);
        }
        cx.notify();
    }

    fn cancel_pending_nav(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.state.cancel_pending_nav();
        restore_filtered_list_selection(&self.list_state, w, cx);
        cx.notify();
    }

    fn sync_inputs(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let cur = self.state.draft().draft().clone();
        self.syncing = true;
        for (input, val) in self.inputs.iter().zip([cur.name, cur.email, cur.role]) {
            input.update(cx, |i, cx| i.set_value(val, w, cx));
        }
        self.syncing = false;
    }

    fn sync_list(&self, w: &mut Window, cx: &mut Context<Self>) {
        sync_filtered_list(
            &self.list_state,
            self.state.contacts().to_vec(),
            self.state.active_list_id(),
            w,
            cx,
        );
    }

    fn sync_list_active(&self, w: &mut Window, cx: &mut Context<Self>) {
        set_filtered_list_active(&self.list_state, self.state.active_list_id(), w, cx);
    }

    fn save_draft(&mut self, continue_after_save: bool, w: &mut Window, cx: &mut Context<Self>) {
        let (ticket, snap) = match self.state.begin_save(continue_after_save) {
            SaveStart::Started { ticket, snapshot } => (ticket, snapshot),
            SaveStart::AlreadyCleanNavigated => {
                self.sync_inputs(w, cx);
                self.sync_list_active(w, cx);
                return cx.notify();
            }
            SaveStart::ValidationFailed(errs) => {
                restore_filtered_list_selection(&self.list_state, w, cx);
                if let Some(msg) = errs.summary() {
                    NorelRoot::push_toast(ToastLevel::Warning, "Check form fields", msg, w, cx);
                }
                return cx.notify();
            }
            SaveStart::Blocked(_) => {
                restore_filtered_list_selection(&self.list_state, w, cx);
                return cx.notify();
            }
        };
        restore_filtered_list_selection(&self.list_state, w, cx);
        cx.notify();
        cx.spawn_in(w, async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(120))
                .await;
            let _ = this.update_in(cx, |app, w, cx| {
                let saved_name = snap.name.clone();
                let finish = app.state.complete_save(ticket, snap, Ok(()));
                if finish.persisted {
                    app.sync_list(w, cx);
                    NorelRoot::push_toast(ToastLevel::Success, "Contact saved", saved_name, w, cx);
                } else if finish.navigated {
                    app.sync_list_active(w, cx);
                } else if matches!(finish.outcome, SaveOutcome::Failed(_)) {
                    restore_filtered_list_selection(&app.list_state, w, cx);
                }
                if finish.navigated {
                    app.sync_inputs(w, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn render_form(&self) -> impl IntoElement + use<> {
        let mut panel = NorelSurface::panel()
            .w_full()
            .min_w(px(0.0))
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
                .error_opt(self.state.draft().field_error(key)),
            );
        }
        NorelSmoothScroll::new("contact-form-scroll")
            .size_full()
            .child(
                div()
                    .w_full()
                    .min_w(px(0.0))
                    .max_w(px(560.0))
                    .mx_auto()
                    .p(px(16.0))
                    .child(panel),
            )
    }

    fn render_dirty_bar(&self, cx: &Context<Self>) -> NorelDirtyBar {
        let draft = self.state.draft();
        let err = draft
            .save_state()
            .error_message()
            .map(str::to_owned)
            .or_else(|| draft.errors().summary());
        NorelDirtyBar::new("contact-dirty-bar", draft.is_dirty() || draft.is_saving())
            .saving(draft.is_saving())
            .can_undo(draft.can_undo())
            .error_message(err)
            .on_undo(cx.listener(|a, _, w, cx| {
                if a.state.undo() {
                    a.sync_inputs(w, cx);
                    cx.notify();
                }
            }))
            .on_revert(cx.listener(|a, _, w, cx| {
                if a.state.revert() {
                    a.sync_inputs(w, cx);
                    cx.notify();
                }
            }))
            .on_save(cx.listener(|a, _, w, cx| a.save_draft(false, w, cx)))
    }
}

impl Render for ContactsCrudApp {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let st = active_design_preset(cx).style;
        let raw_name = self.state.draft().draft().name.trim();
        let title = if raw_name.is_empty() {
            if self.state.is_creating() {
                "New Contact".to_string()
            } else {
                "Untitled Contact".to_string()
            }
        } else {
            raw_name.to_string()
        };
        let master_hdr = h_flex()
            .w_full()
            .min_w(px(0.0))
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                h_flex()
                    .flex_1()
                    .min_w(px(0.0))
                    .items_center()
                    .gap(px(6.0))
                    .child(Icon::new(IconName::User).small())
                    .child(
                        div()
                            .min_w(px(0.0))
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Contacts"),
                    ),
            )
            .child(
                div().flex_shrink_0().child(
                    NorelButton::new("contact-new")
                        .ghost()
                        .xsmall()
                        .icon(IconName::Plus)
                        .aria_label("New contact")
                        .disabled(self.state.draft().is_saving())
                        .on_click(
                            cx.listener(|a, _, w, cx| a.request_nav(ContactNav::CreateNew, w, cx)),
                        ),
                ),
            );
        let status_badge = if self.state.draft().is_dirty() {
            NorelBadge::new("Unsaved").variant(NorelBadgeVariant::Warning)
        } else if self.state.is_creating() {
            NorelBadge::new("New").variant(NorelBadgeVariant::Primary)
        } else {
            NorelBadge::new("Synced").variant(NorelBadgeVariant::Success)
        };
        let detail_hdr = h_flex()
            .w_full()
            .min_w(px(0.0))
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                h_flex()
                    .flex_1()
                    .min_w(px(0.0))
                    .items_center()
                    .gap(px(8.0))
                    .child(NorelAvatar::new(title.clone()).size(AvatarSize::Small))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .truncate()
                            .text_size(px(st.typography.subheading_px))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba_to_hsla(st.colors.on_surface))
                            .child(title),
                    ),
            )
            .child(div().flex_shrink_0().child(status_badge));

        v_flex()
            .size_full()
            .child(NorelTitlebar::new("Norel Contacts CRUD"))
            .child(
                div().flex_1().min_h(px(0.0)).child(
                    NorelMasterDetail::new()
                        .narrow(is_narrow_stage(f32::from(w.viewport_size().width)))
                        .has_selection(self.state.has_detail())
                        .master_header(master_hdr)
                        .master_content(List::new(&self.list_state).p(px(6.0)))
                        .detail_header(detail_hdr)
                        .detail_content(self.render_form())
                        .detail_footer(self.render_dirty_bar(cx))
                        .on_back(
                            cx.listener(|a, _, w, cx| a.request_nav(ContactNav::BackToList, w, cx)),
                        ),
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
