use norel_ui::{
    AsyncResource, FormCore, NavDecision, PagedResource, RecordNav, ResourceOutcome,
    ResourceStatus, SaveOutcome, ValidationMode, WorkflowSaveStart,
};

use super::{
    DeviceStatus, PowerMode, SimulatedFleet, StatusFilter, build_device_coordinator,
    sample_devices, simulated_event_page,
};

#[test]
fn device_search_status_filter_and_conditional_threshold_validation_work() {
    let devices = sample_devices();
    assert_eq!(
        devices
            .iter()
            .filter(|d| d.matches_query("", StatusFilter::Fault))
            .count(),
        1
    );
    assert_eq!(
        devices
            .iter()
            .filter(|d| d.matches_query("perception", StatusFilter::Online))
            .count(),
        1
    );

    let (mut coord, initial) = build_device_coordinator(devices);
    let mut form = FormCore::new(initial)
        .with_form_validate()
        .with_validation_mode(ValidationMode::OnChange);

    // Cross-field validation: alert_threshold_c > max_temp_c fails when alerts_enabled == true.
    assert!(form.edit_field("alert_threshold_c", |d| d.alert_threshold_c = Some(82.0)));
    assert!(!form.is_valid());
    assert!(form.field_error("alert_threshold_c").is_some());
    assert!(matches!(
        coord.begin_save(false, &mut form),
        WorkflowSaveStart::ValidationFailed(_)
    ));

    // Disabling alerts hides/relaxes the threshold requirement cleanly.
    assert!(form.edit_field("alerts_enabled", |d| {
        d.alerts_enabled = false;
        d.alert_threshold_c = None;
    }));
    form.set_field_visible("alert_threshold_c", false);
    assert!(form.is_valid());
}

#[test]
fn telemetry_resource_rejects_stale_polls_and_preserves_save_consistency() {
    let devices = sample_devices();
    let mut sim = SimulatedFleet::new(&devices[0]);
    let mut telemetry: AsyncResource<super::TelemetrySnapshot, String> = AsyncResource::new();

    // Out-of-order polling: poll #1 returns AFTER poll #2 started -> poll #1 must be discarded.
    let p1 = telemetry.begin_load();
    let snap1 = sim.step(&devices[0]);
    let p2 = telemetry.begin_refresh();
    let snap2 = sim.step(&devices[0]);
    assert_eq!(
        telemetry.complete(p1, Ok(snap1)),
        ResourceOutcome::IgnoredStale
    );
    assert_eq!(
        telemetry.complete(p2, Ok(snap2.clone())),
        ResourceOutcome::Applied
    );
    assert_eq!(telemetry.data(), Some(&snap2));

    // Save <-> query consistency: background refresh started BEFORE a local status mutation
    // cannot overwrite the newer post-save telemetry snapshot.
    let stale_poll = telemetry.begin_refresh();
    let stale_snap = sim.step(&devices[0]);
    let mut faulted = devices[0].clone();
    faulted.status = DeviceStatus::Fault;
    let fault_snap = sim.step(&faulted);
    telemetry.set_data(fault_snap.clone());
    assert_eq!(
        telemetry.complete(stale_poll, Ok(stale_snap)),
        ResourceOutcome::IgnoredStale
    );
    assert_eq!(
        telemetry.data().map(|s| s.status),
        Some(DeviceStatus::Fault)
    );
}

#[test]
fn paged_event_log_loads_incrementally_and_handles_refresh_failure_keeping_items() {
    let mut events: PagedResource<super::DeviceLogEntry, usize, String> = PagedResource::new();
    let t0 = events.begin_reload(false);
    assert_eq!(
        events.complete_page(t0, Ok(simulated_event_page("arm-ctrl-01", 0))),
        ResourceOutcome::Applied
    );
    assert_eq!(events.items().len(), 6);
    assert!(events.has_more());

    let more = events.begin_load_more();
    assert!(more.is_some());
    if let Some((t1, cursor)) = more {
        assert_eq!(cursor, 1);
        assert_eq!(
            events.complete_page(t1, Ok(simulated_event_page("arm-ctrl-01", cursor))),
            ResourceOutcome::Applied
        );
    }
    assert_eq!(events.items().len(), 12);

    // Refresh failure keeping previous items leaves the 12 loaded rows visible.
    let tr = events.begin_reload(true);
    assert_eq!(
        events.complete_page(tr, Err("simulated bus timeout".into())),
        ResourceOutcome::Failed
    );
    assert_eq!(events.status(), ResourceStatus::Ready);
    assert_eq!(events.items().len(), 12);
    assert_eq!(
        events.error().map(String::as_str),
        Some("simulated bus timeout")
    );
}

#[test]
fn parameter_commit_failure_recovery_and_unsaved_device_switch_guard() {
    let (mut coord, initial) = build_device_coordinator(sample_devices());
    let mut form = FormCore::new(initial)
        .with_form_validate()
        .with_validation_mode(ValidationMode::OnChange);

    assert!(form.edit_field("power_mode", |d| d.power_mode = PowerMode::Performance));
    assert_eq!(
        coord.request_nav(RecordNav::Select("lidar-front-02".into()), &mut form),
        NavDecision::ConfirmUnsaved(RecordNav::Select("lidar-front-02".into()))
    );

    // Save & Continue fails -> stays on arm-ctrl-01, dirty draft preserved, pending switch cleared.
    let (t1, snap1) = match coord.begin_save(true, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let failed = coord.complete_save(t1, snap1, Err("simulated bus NACK".into()), &mut form);
    assert_eq!(
        failed.outcome,
        SaveOutcome::Failed("simulated bus NACK".into())
    );
    assert!(!failed.persisted && !failed.navigated);
    assert!(form.is_dirty());

    // Retry commits cleanly and updates record in place.
    let (t2, snap2) = match coord.begin_save(false, &mut form) {
        WorkflowSaveStart::Started { ticket, snapshot } => (ticket, snapshot),
        other => panic!("expected Started, got {other:?}"),
    };
    let ok = coord.complete_save(t2, snap2, Ok(()), &mut form);
    assert!(ok.persisted && !form.is_dirty());
    assert_eq!(coord.records()[0].power_mode, PowerMode::Performance);
}
