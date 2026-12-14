#![forbid(unsafe_code)]

//! Example B: Device Management & Real-Time Telemetry Monitor.
//!
//! Validates high-frequency simulated telemetry streams (strictly simulated — zero real hardware
//! or control commands), multi-panel layout (`NorelMasterDetail` + `NorelSplitLayout`),
//! `ResourceState` stale-safe polling + save consistency, `PagedResourceState` incremental event
//! log, and typed `FormState` parameter editing with conditional fields and failure recovery.

#[path = "device_monitor/state.rs"]
mod state;
#[path = "device_monitor/views.rs"]
mod views;

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use norel_ui::gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use norel_ui::gpui_kit::{
    AppContext as _, Context, Entity, FontWeight, IntoElement, ParentElement as _, Render,
    SharedString, Styled as _, Subscription, Task, Window, div, px,
};
use norel_ui::norel_design::pane::ToastLevel;
use norel_ui::norel_design::preset::PresetId;
use norel_ui::upstream::{List, ListState};
use norel_ui::{
    FilteredListDelegate, FormEvent, FormState, NavDecision, NorelApp, NorelButton, NorelDirtyBar,
    NorelMasterDetail, NorelRoot, NorelSegmentItem, NorelSegmentSize, NorelSegmentedControl,
    NorelSplitLayout, NorelSwitch, NorelTitlebar, PagedResourceState, RecordCoordinator, RecordNav,
    ResourceState, SaveOutcome, SystemThemePolicy, UnsavedDialogOptions, WorkflowSaveStart,
    force_close_window, install_window_close_guard, is_narrow_stage, open_unsaved_changes_dialog,
    subscribe_filtered_list, sync_filtered_list,
};
use state::{
    DeviceLogEntry, DeviceRecord, DeviceStatus, SimulatedFleet, StatusFilter, TelemetrySnapshot,
    build_device_coordinator, sample_devices, simulated_event_page,
};
use views::{build_device_form, build_device_list, render_params_pane, render_telemetry_pane};

pub(crate) struct DeviceMonitorApp {
    pub(crate) coordinator: RecordCoordinator<String, DeviceRecord>,
    pub(crate) form: Entity<FormState<DeviceRecord>>,
    list_state: Entity<ListState<FilteredListDelegate<String, DeviceRecord>>>,
    pub(crate) telemetry: Entity<ResourceState<TelemetrySnapshot, String>>,
    pub(crate) events: Entity<PagedResourceState<DeviceLogEntry, usize, String>>,
    simulator: SimulatedFleet,
    status_filter: Rc<Cell<StatusFilter>>,
    streaming: bool,
    pub(crate) stream_hz: u32,
    simulate_save_error: bool,
    _stream_task: Task<()>,
    _subs: Vec<Subscription>,
}

impl DeviceMonitorApp {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let (coordinator, initial) = build_device_coordinator(sample_devices());
        let simulator = SimulatedFleet::new(&initial);
        let initial_snap = {
            let mut s = simulator.clone();
            s.step(&initial)
        };
        let status_filter = Rc::new(Cell::new(StatusFilter::All));
        let form = build_device_form(initial.clone(), w, cx);
        let list_state = build_device_list(
            coordinator.records().to_vec(),
            coordinator.active_list_key(),
            Rc::clone(&status_filter),
            w,
            cx,
        );
        let telemetry = cx.new(|_| ResourceState::ready(initial_snap));
        let events = cx.new(|cx| {
            let mut p = PagedResourceState::new();
            let id = initial.id.clone();
            p.reload(false, cx, async move { Ok(simulated_event_page(&id, 0)) });
            p
        });

        let form_sub = cx.subscribe_in(&form, w, |this, f, ev: &FormEvent, w, cx| {
            let show_alert = f.read(cx).draft().alerts_enabled;
            if f.read(cx).is_field_visible("alert_threshold_c") != show_alert {
                f.update(cx, |st, cx| {
                    st.set_field_visible("alert_threshold_c", show_alert, cx);
                });
            }
            if matches!(ev, FormEvent::SubmitRequested { .. }) {
                this.save_params(false, w, cx);
            }
            cx.notify();
        });
        let list_sub = subscribe_filtered_list(&list_state, w, cx, |this, id, w, cx| {
            let _ = this.request_nav(RecordNav::Select(id), w, cx);
        });
        let weak_close = cx.weak_entity();
        install_window_close_guard(w, cx, move |w, cx| {
            weak_close
                .update(cx, |a, cx| a.request_nav(RecordNav::Close, w, cx))
                .unwrap_or(true)
        });

        let stream_task = Self::spawn_telemetry_loop(cx);
        Self {
            coordinator,
            form,
            list_state,
            telemetry,
            events,
            simulator,
            status_filter,
            streaming: true,
            stream_hz: 5,
            simulate_save_error: false,
            _stream_task: stream_task,
            _subs: vec![form_sub, list_sub],
        }
    }

    fn spawn_telemetry_loop(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                let hz = this
                    .read_with(cx, |app, _| app.stream_hz.max(1))
                    .unwrap_or(5);
                let interval = Duration::from_millis((1000 / u64::from(hz)).max(50));
                cx.background_executor().timer(interval).await;
                let alive = this.update(cx, |app, cx| {
                    if app.streaming {
                        app.tick_telemetry(cx);
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
    }

    fn active_device(&self) -> Option<DeviceRecord> {
        self.coordinator
            .active_list_key()
            .and_then(|id| self.coordinator.record_by_key(&id).cloned())
    }

    fn tick_telemetry(&mut self, cx: &mut Context<Self>) {
        let Some(dev) = self.active_device() else {
            return;
        };
        let snap = self.simulator.step(&dev);
        self.telemetry.update(cx, |res, cx| res.set_data(snap, cx));
        cx.notify();
    }

    fn on_device_changed(&mut self, cx: &mut Context<Self>) {
        if let Some(dev) = self.active_device() {
            let snap = self.simulator.reseed(&dev);
            self.telemetry.update(cx, |res, cx| res.set_data(snap, cx));
            let id = dev.id.clone();
            self.events.update(cx, |ev, cx| {
                ev.reload(false, cx, async move { Ok(simulated_event_page(&id, 0)) });
            });
            let alerts_on = dev.alerts_enabled;
            self.form.update(cx, |f, cx| {
                f.set_field_visible("alert_threshold_c", alerts_on, cx);
            });
        }
    }

    fn request_nav(
        &mut self,
        nav: RecordNav<String>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let is_close = matches!(nav, RecordNav::Close);
        match self
            .coordinator
            .request_nav_with_form(nav, &self.form, &self.list_state, w, cx)
        {
            NavDecision::CloseApproved => true,
            NavDecision::Applied => {
                self.on_device_changed(cx);
                cx.notify();
                is_close
            }
            NavDecision::NoOp => {
                cx.notify();
                is_close
            }
            NavDecision::BlockedWhileSaving => {
                NorelRoot::push_toast(
                    ToastLevel::Info,
                    "Commit in progress",
                    "Wait for parameter commit to finish first.",
                    w,
                    cx,
                );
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
                    move |w, cx| drop(s.update(cx, |a, cx| a.save_params(true, w, cx))),
                    move |w, cx| {
                        drop(d.update(cx, |a, cx| {
                            let (ok, close) = a.coordinator.confirm_discard_with_form(
                                &a.form,
                                &a.list_state,
                                w,
                                cx,
                            );
                            if close {
                                force_close_window(w, cx);
                            } else if ok {
                                a.on_device_changed(cx);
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

    fn save_params(&mut self, continue_after: bool, w: &mut Window, cx: &mut Context<Self>) {
        let (ticket, snap) = match self.coordinator.begin_save_with_form(
            continue_after,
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
            WorkflowSaveStart::AlreadyCleanNavigated => {
                self.on_device_changed(cx);
                return cx.notify();
            }
            WorkflowSaveStart::ValidationFailed(errs) => {
                if let Some(msg) = errs.summary() {
                    NorelRoot::push_toast(ToastLevel::Warning, "Invalid parameters", msg, w, cx);
                }
                return cx.notify();
            }
            WorkflowSaveStart::Blocked(_) => return cx.notify(),
        };
        let fail = self.simulate_save_error;
        cx.notify();
        cx.spawn_in(w, async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(160))
                .await;
            let result = if fail {
                Err("Simulated controller NACK — toggle off and click Retry Save".into())
            } else {
                Ok(())
            };
            let _ = this.update_in(cx, |app, w, cx| {
                let label = snap.label.clone();
                let finish = app.coordinator.complete_save_with_form(
                    (ticket, snap),
                    result,
                    &app.form,
                    &app.list_state,
                    w,
                    cx,
                );
                if finish.persisted {
                    NorelRoot::push_toast(ToastLevel::Success, "Parameters applied", label, w, cx);
                } else if let SaveOutcome::Failed(ref msg) = finish.outcome {
                    NorelRoot::push_toast(ToastLevel::Error, "Commit failed", msg.clone(), w, cx);
                }
                if finish.close_approved {
                    force_close_window(w, cx);
                    return;
                }
                if finish.navigated {
                    app.on_device_changed(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn toggle_fault(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(active_id) = self.coordinator.active_list_key() else {
            return;
        };
        let mut next_records = self.coordinator.records().to_vec();
        if let Some(rec) = next_records.iter_mut().find(|d| d.id == active_id) {
            rec.status = match rec.status {
                DeviceStatus::Fault => DeviceStatus::Online,
                DeviceStatus::Online | DeviceStatus::Offline => DeviceStatus::Fault,
            };
        }
        let _ =
            self.coordinator
                .refresh_with_form(next_records, &self.form, &self.list_state, w, cx);
        self.tick_telemetry(cx);
        cx.notify();
    }

    fn set_filter(&mut self, filter: StatusFilter, w: &mut Window, cx: &mut Context<Self>) {
        self.status_filter.set(filter);
        sync_filtered_list(
            &self.list_state,
            self.coordinator.records().to_vec(),
            self.coordinator.active_list_key(),
            w,
            cx,
        );
        cx.notify();
    }
    fn render_master_header(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        v_flex()
            .w_full()
            .gap(px(8.0))
            .child(
                h_flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(Icon::new(IconName::Cpu).small())
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("Fleet ({})", self.coordinator.records().len())),
                    ),
            )
            .child(
                NorelSegmentedControl::new(
                    "dev-status-filter",
                    vec![
                        NorelSegmentItem::new("all", "All"),
                        NorelSegmentItem::new("online", "Online"),
                        NorelSegmentItem::new("fault", "Fault"),
                        NorelSegmentItem::new("offline", "Offline"),
                    ],
                    self.status_filter.get().slug(),
                )
                .size(NorelSegmentSize::Small)
                .on_change(cx.listener(|a, slug: &SharedString, w, cx| {
                    a.set_filter(StatusFilter::from_slug(slug.as_ref()), w, cx);
                })),
            )
    }
}

impl Render for DeviceMonitorApp {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dirty_bar = NorelDirtyBar::from_form(
            "dev-dirty-bar",
            &self.form,
            cx.listener(|a, _, w, cx| a.save_params(false, w, cx)),
            cx,
        );
        let weak = cx.weak_entity();
        let controls = h_flex()
            .items_center()
            .gap(px(8.0))
            .child(
                NorelButton::new("dev-stream-toggle")
                    .ghost()
                    .xsmall()
                    .icon(if self.streaming {
                        IconName::Pause
                    } else {
                        IconName::Play
                    })
                    .label(if self.streaming { "Pause" } else { "Resume" })
                    .on_click(cx.listener(|a, _, _, cx| {
                        a.streaming = !a.streaming;
                        cx.notify();
                    })),
            )
            .child(
                NorelButton::new("dev-fault-btn")
                    .outline()
                    .xsmall()
                    .label("Toggle Fault")
                    .on_click(cx.listener(|a, _, w, cx| a.toggle_fault(w, cx))),
            )
            .child(
                NorelSwitch::new("dev-sim-err")
                    .label("Simulate NACK")
                    .checked(self.simulate_save_error)
                    .on_change(move |on, _, _, cx| {
                        let _ = weak.update(cx, |a, cx| {
                            a.simulate_save_error = on;
                            cx.notify();
                        });
                    }),
            );

        let master_hdr = self.render_master_header(cx);

        let detail_title = self
            .active_device()
            .map(|d| format!("{} ({})", d.label, d.id))
            .unwrap_or_else(|| "No Device Selected".into());
        let detail_split = NorelSplitLayout::horizontal(
            "dev-detail-split",
            render_telemetry_pane(self, cx),
            render_params_pane(self, cx),
        )
        .primary_min(px(320.0))
        .secondary_min(px(280.0))
        .size_full();

        v_flex()
            .size_full()
            .child(NorelTitlebar::new("Norel Device Monitor (Simulated)").trailing(controls))
            .child(
                div().flex_1().min_h(px(0.0)).child(
                    NorelMasterDetail::new()
                        .narrow(is_narrow_stage(f32::from(w.viewport_size().width)))
                        .has_selection(self.coordinator.has_detail())
                        .master_header(master_hdr)
                        .master_content(List::new(&self.list_state).p(px(6.0)))
                        .detail_header(div().font_weight(FontWeight::SEMIBOLD).child(detail_title))
                        .detail_content(detail_split)
                        .detail_footer(dirty_bar)
                        .on_back(cx.listener(|a, _, w, cx| {
                            let _ = a.request_nav(RecordNav::BackToList, w, cx);
                        })),
                ),
            )
    }
}

fn main() {
    NorelApp::new("Norel Device Monitor")
        .preset(PresetId::Terminal)
        .persist_window_state("NorelDeviceMonitorExample")
        .follow_system_theme(SystemThemePolicy::Manual)
        .run(DeviceMonitorApp::new);
}
