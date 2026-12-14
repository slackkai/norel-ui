#![forbid(unsafe_code)]

//! Standalone CRUD example refactored onto public Norel P0/P1 APIs:
//! `FormState<Contact>`, `RecordCoordinator<u64, Contact>`, `FilteredListDelegate` (search + sort),
//! `NorelMasterDetail`, `NorelDirtyBar::from_form`, async email uniqueness validation, simulated
//! save failure & retry, duplicate/delete, local JSON persistence, and unified window-close guard.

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
use norel_ui::upstream::{List, ListState};
use norel_ui::{
    AvatarSize, DeleteOutcome, FilteredListDelegate, FilteredListModel, FormEvent, FormState,
    NavDecision, NorelApp, NorelAvatar, NorelBadge, NorelBadgeSize, NorelBadgeVariant, NorelButton,
    NorelDirtyBar, NorelListRow, NorelMasterDetail, NorelRoot, NorelSegmentItem, NorelSegmentSize,
    NorelSegmentedControl, NorelSmoothScroll, NorelSurface, NorelSwitch, NorelTitlebar,
    RecordCoordinator, RecordNav, SaveOutcome, SystemThemePolicy, TextFieldOpts,
    UnsavedDialogOptions, ValidationMode, WorkflowSaveStart, active_design_preset,
    force_close_window, install_window_close_guard, is_narrow_stage, open_unsaved_changes_dialog,
    rgba_to_hsla, set_filtered_list_sort, subscribe_filtered_list,
};
use state::{Contact, ContactSort, ContactsStore, build_contacts_coordinator, is_email_taken};

struct ContactsCrudApp {
    coordinator: RecordCoordinator<u64, Contact>,
    form: Entity<FormState<Contact>>,
    list_state: Entity<ListState<FilteredListDelegate<u64, Contact>>>,
    store: ContactsStore,
    sort: ContactSort,
    simulate_save_error: bool,
    _subs: Vec<Subscription>,
}

impl ContactsCrudApp {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let store = ContactsStore::default_app_store();
        let contacts = store.load_or_default();
        let sort = ContactSort::NameAsc;
        let (coordinator, initial) = build_contacts_coordinator(contacts);

        let form = cx.new(|cx| {
            let opts = TextFieldOpts::new().cleanable(true);
            FormState::new(initial)
                .with_form_validate()
                .with_validation_mode(ValidationMode::OnChange)
                .bind_text_with("name", opts.clone(), |c| &c.name, |c, v| c.name = v, w, cx)
                .bind_text_with(
                    "email",
                    opts.clone(),
                    |c| &c.email,
                    |c, v| c.email = v,
                    w,
                    cx,
                )
                .bind_text_with("role", opts, |c| &c.role, |c, v| c.role = v, w, cx)
        });

        let model = FilteredListModel::new(
            coordinator.records().to_vec(),
            |c: &Contact| c.id,
            Contact::matches,
        )
        .with_active_key(coordinator.active_list_key())
        .with_sort(move |a, b| sort.cmp(a, b));
        let delegate = FilteredListDelegate::new(model, |c, is_active, _, _| {
            let row = NorelListRow::new(("contact", c.id), SharedString::from(c.name.clone()))
                .leading(NorelAvatar::new(c.name.clone()).size(AvatarSize::Small))
                .subtitle(format!("{} · {}", c.role, c.email))
                .active(is_active);
            if is_active {
                row.trailing(
                    NorelBadge::new("Current")
                        .size(NorelBadgeSize::Small)
                        .variant(NorelBadgeVariant::Primary),
                )
            } else {
                row
            }
        });
        let list_state = cx.new(|cx| delegate.into_list_state(true, w, cx));

        let form_sub = cx.subscribe_in(&form, w, |this, _, ev: &FormEvent, w, cx| {
            match ev {
                FormEvent::Changed { field } if field.as_deref() == Some("email") => {
                    this.check_email_uniqueness_async(w, cx);
                }
                FormEvent::SubmitRequested { .. } => this.save_draft(false, w, cx),
                _ => {}
            }
            cx.notify();
        });
        let list_sub = subscribe_filtered_list(&list_state, w, cx, |this, id, w, cx| {
            let _ = this.request_nav(RecordNav::Select(id), w, cx);
        });

        let weak_close = cx.weak_entity();
        install_window_close_guard(w, cx, move |w, cx| {
            weak_close
                .update(cx, |app, cx| app.request_nav(RecordNav::Close, w, cx))
                .unwrap_or(true)
        });

        Self {
            coordinator,
            form,
            list_state,
            store,
            sort,
            simulate_save_error: false,
            _subs: vec![form_sub, list_sub],
        }
    }

    fn check_email_uniqueness_async(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if !self.form.read(cx).draft().email.contains('@') {
            return;
        }
        let existing = self.coordinator.records().to_vec();
        self.form.update(cx, |f, cx| {
            let _ = f.validate_field_async("email", Duration::from_millis(140), w, cx, move |c| {
                let taken = is_email_taken(&existing, c.id, &c.email);
                async move {
                    if taken {
                        Err("Another contact already uses this email".into())
                    } else {
                        Ok(())
                    }
                }
            });
        });
    }

    fn request_nav(&mut self, nav: RecordNav<u64>, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let is_close = matches!(nav, RecordNav::Close);
        match self
            .coordinator
            .request_nav_with_form(nav, &self.form, &self.list_state, w, cx)
        {
            NavDecision::CloseApproved => true,
            NavDecision::NoOp | NavDecision::Applied => {
                cx.notify();
                is_close
            }
            NavDecision::BlockedWhileSaving => {
                NorelRoot::push_toast(
                    ToastLevel::Info,
                    "Save in progress",
                    "Wait for the current save to finish first.",
                    w,
                    cx,
                );
                cx.notify();
                false
            }
            NavDecision::ConfirmUnsaved(pending) => {
                let opts = if matches!(pending, RecordNav::Close) {
                    UnsavedDialogOptions::for_window_close()
                } else {
                    UnsavedDialogOptions::default()
                };
                let (s, d, c) = (cx.weak_entity(), cx.weak_entity(), cx.weak_entity());
                open_unsaved_changes_dialog(
                    opts,
                    move |w, cx| drop(s.update(cx, |a, cx| a.save_draft(true, w, cx))),
                    move |w, cx| {
                        drop(d.update(cx, |a, cx| {
                            let (_, close) = a.coordinator.confirm_discard_with_form(
                                &a.form,
                                &a.list_state,
                                w,
                                cx,
                            );
                            if close {
                                force_close_window(w, cx);
                            } else {
                                cx.notify();
                            }
                        }));
                    },
                    move |w, cx| {
                        drop(c.update(cx, |a, cx| {
                            a.coordinator.cancel_nav_with_list(&a.list_state, w, cx);
                            cx.notify();
                        }));
                    },
                    w,
                    cx,
                );
                false
            }
        }
    }

    fn save_draft(&mut self, continue_after_save: bool, w: &mut Window, cx: &mut Context<Self>) {
        let (ticket, snap) = match self.coordinator.begin_save_with_form(
            continue_after_save,
            &self.form,
            &self.list_state,
            w,
            cx,
        ) {
            WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
            WorkflowSaveStart::AlreadyCleanCloseApproved => {
                force_close_window(w, cx);
                return;
            }
            WorkflowSaveStart::AlreadyCleanNavigated | WorkflowSaveStart::Blocked(_) => {
                return cx.notify();
            }
            WorkflowSaveStart::ValidationFailed(errs) => {
                if let Some(msg) = errs.summary() {
                    NorelRoot::push_toast(ToastLevel::Warning, "Check form fields", msg, w, cx);
                }
                return cx.notify();
            }
        };
        let fail_now = self.simulate_save_error;
        let store = self.store.clone();
        let mut next_records = self.coordinator.records().to_vec();
        if let Some(slot) = next_records.iter_mut().find(|c| c.id == snap.id) {
            *slot = snap.clone();
        } else {
            next_records.push(snap.clone());
        }
        cx.notify();
        cx.spawn_in(w, async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(120))
                .await;
            let result = if fail_now {
                Err("Simulated save failure — disable toggle and click Retry Save".into())
            } else {
                store.save(&next_records)
            };
            let _ = this.update_in(cx, |app, w, cx| {
                let saved_name = snap.name.clone();
                let finish = app.coordinator.complete_save_with_form(
                    (ticket, snap),
                    result,
                    &app.form,
                    &app.list_state,
                    w,
                    cx,
                );
                if finish.persisted {
                    NorelRoot::push_toast(ToastLevel::Success, "Contact saved", saved_name, w, cx);
                } else if let SaveOutcome::Failed(ref msg) = finish.outcome {
                    NorelRoot::push_toast(ToastLevel::Error, "Save failed", msg.clone(), w, cx);
                }
                if finish.close_approved {
                    force_close_window(w, cx);
                    return;
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn delete_active(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.coordinator.active_list_key() else {
            return;
        };
        match self
            .coordinator
            .delete_with_form(&id, &self.form, &self.list_state, w, cx)
        {
            DeleteOutcome::Deleted { .. } => {
                let _ = self.store.save(self.coordinator.records());
                NorelRoot::push_toast(ToastLevel::Info, "Contact deleted", "List updated.", w, cx);
                cx.notify();
            }
            DeleteOutcome::BlockedWhileSaving => {
                NorelRoot::push_toast(
                    ToastLevel::Info,
                    "Save in progress",
                    "Wait for save to finish before deleting.",
                    w,
                    cx,
                );
            }
            DeleteOutcome::NotFound => {}
        }
    }

    fn set_sort(&mut self, sort: ContactSort, w: &mut Window, cx: &mut Context<Self>) {
        self.sort = sort;
        set_filtered_list_sort(&self.list_state, move |a, b| sort.cmp(a, b), w, cx);
        cx.notify();
    }

    fn render_form(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let form = self.form.read(cx);
        let email_hint = form
            .is_field_validating("email")
            .then(|| SharedString::from("Checking email uniqueness..."));
        let panel = NorelSurface::panel()
            .w_full()
            .min_w(px(0.0))
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(form.text_field_with("name", "Full Name", true, None))
            .child(form.text_field_with("email", "Email", true, email_hint))
            .child(form.text_field_with("role", "Role", true, None));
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

    fn render_master_header(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let saving = self.form.read(cx).is_saving();
        let title_row = h_flex()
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
                            .child(format!("Contacts ({})", self.coordinator.records().len())),
                    ),
            )
            .child(
                NorelButton::new("contact-new")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Plus)
                    .aria_label("New contact")
                    .disabled(saving)
                    .on_click(cx.listener(|a, _, w, cx| {
                        let _ = a.request_nav(RecordNav::CreateNew, w, cx);
                    })),
            );
        let sort_bar = NorelSegmentedControl::new(
            "contact-sort",
            vec![
                NorelSegmentItem::new("name", "Name"),
                NorelSegmentItem::new("role", "Role"),
                NorelSegmentItem::new("newest", "Newest"),
            ],
            self.sort.slug(),
        )
        .size(NorelSegmentSize::Small)
        .on_change(cx.listener(|a, slug: &SharedString, w, cx| {
            a.set_sort(ContactSort::from_slug(slug.as_ref()), w, cx);
        }));
        v_flex()
            .w_full()
            .gap(px(8.0))
            .child(title_row)
            .child(sort_bar)
    }

    fn render_detail_header(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let st = active_design_preset(cx).style;
        let form = self.form.read(cx);
        let raw_name = form.draft().name.trim();
        let title = if !raw_name.is_empty() {
            raw_name.to_string()
        } else if self.coordinator.is_creating() {
            "New Contact".to_string()
        } else {
            "Untitled Contact".to_string()
        };
        let status_badge = if form.is_dirty() {
            NorelBadge::new("Unsaved").variant(NorelBadgeVariant::Warning)
        } else if self.coordinator.is_creating() {
            NorelBadge::new("New").variant(NorelBadgeVariant::Primary)
        } else {
            NorelBadge::new("Synced").variant(NorelBadgeVariant::Success)
        };
        let (active_id, saving) = (self.coordinator.active_list_key(), form.is_saving());
        let actions = h_flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(6.0))
            .child(status_badge)
            .child(
                NorelButton::new("contact-dup")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Copy)
                    .aria_label("Duplicate contact")
                    .disabled(active_id.is_none() || saving)
                    .on_click(cx.listener(move |a, _, w, cx| {
                        if let Some(id) = active_id {
                            let _ = a.request_nav(RecordNav::Duplicate(id), w, cx);
                        }
                    })),
            )
            .child(
                NorelButton::new("contact-delete")
                    .danger()
                    .ghost()
                    .xsmall()
                    .icon(IconName::Delete)
                    .aria_label("Delete contact")
                    .disabled(active_id.is_none() || saving)
                    .on_click(cx.listener(|a, _, w, cx| a.delete_active(w, cx))),
            );
        h_flex()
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
            .child(actions)
    }
}

impl Render for ContactsCrudApp {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dirty_bar = NorelDirtyBar::from_form(
            "contact-dirty-bar",
            &self.form,
            cx.listener(|a, _, w, cx| a.save_draft(false, w, cx)),
            cx,
        );
        let weak = cx.weak_entity();
        let fail_toggle = NorelSwitch::new("contact-sim-fail")
            .label("Simulate save error")
            .checked(self.simulate_save_error)
            .on_change(move |on, _, _, cx| {
                let _ = weak.update(cx, |a, cx| {
                    a.simulate_save_error = on;
                    cx.notify();
                });
            });

        v_flex()
            .size_full()
            .child(NorelTitlebar::new("Norel Contacts CRUD").trailing(fail_toggle))
            .child(
                div().flex_1().min_h(px(0.0)).child(
                    NorelMasterDetail::new()
                        .narrow(is_narrow_stage(f32::from(w.viewport_size().width)))
                        .has_selection(self.coordinator.has_detail())
                        .master_header(self.render_master_header(cx))
                        .master_content(List::new(&self.list_state).p(px(6.0)))
                        .detail_header(self.render_detail_header(cx))
                        .detail_content(self.render_form(cx))
                        .detail_footer(dirty_bar)
                        .on_back(cx.listener(|a, _, w, cx| {
                            let _ = a.request_nav(RecordNav::BackToList, w, cx);
                        })),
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
