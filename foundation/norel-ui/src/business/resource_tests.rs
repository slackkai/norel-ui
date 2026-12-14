use super::super::paged_resource::{PageSlice, PagedResource};
use super::{AsyncResource, ResourceOutcome, ResourceStatus};

#[test]
fn async_resource_handles_lifecycle_latest_wins_stale_refresh_and_mutation_consistency() {
    let mut res: AsyncResource<Vec<String>, String> =
        AsyncResource::new().with_empty_check(Vec::is_empty);
    assert_eq!(res.status(), ResourceStatus::Idle);
    assert_eq!(res.data(), None);

    // Out-of-order responses: t1 superseded by t2 -> t1 must be ignored.
    let t1 = res.begin_load();
    assert_eq!(res.status(), ResourceStatus::Loading);
    let t2 = res.begin_load();
    assert_eq!(
        res.complete(t1, Ok(vec!["stale".into()])),
        ResourceOutcome::IgnoredStale
    );
    assert_eq!(res.status(), ResourceStatus::Loading);

    // Empty result transitions cleanly to Empty.
    assert_eq!(
        res.complete(t2, Ok(Vec::new())),
        ResourceOutcome::AppliedEmpty
    );
    assert_eq!(res.status(), ResourceStatus::Empty);

    // Ready state.
    let t3 = res.begin_load();
    assert_eq!(
        res.complete(t3, Ok(vec!["alpha".into(), "beta".into()])),
        ResourceOutcome::Applied
    );
    assert_eq!(res.status(), ResourceStatus::Ready);
    assert_eq!(res.data().map(Vec::len), Some(2));

    // Background refresh keeps previous data visible even when refresh fails.
    let t4 = res.begin_refresh();
    assert!(res.is_refreshing());
    assert_eq!(res.status(), ResourceStatus::Ready);
    assert_eq!(res.data().map(Vec::len), Some(2));
    assert_eq!(
        res.complete(t4, Err("504 timeout".into())),
        ResourceOutcome::Failed
    );
    assert!(!res.is_refreshing());
    assert_eq!(res.status(), ResourceStatus::Ready);
    assert_eq!(res.error().map(String::as_str), Some("504 timeout"));
    assert_eq!(res.data().map(Vec::len), Some(2));

    // Save <-> query consistency: an in-flight refresh started BEFORE a local mutation is discarded!
    let t5 = res.begin_refresh();
    assert!(res.mutate(|items| items.push("gamma".into())));
    assert_eq!(res.data().map(Vec::len), Some(3));
    assert_eq!(
        res.complete(t5, Ok(vec!["old-server-snapshot".into()])),
        ResourceOutcome::IgnoredStale
    );
    assert_eq!(res.data().map(Vec::len), Some(3));

    // Cancellation discards eventual response.
    let t6 = res.begin_refresh();
    res.cancel();
    assert!(!res.is_busy());
    assert_eq!(
        res.complete(t6, Ok(vec!["after-cancel".into()])),
        ResourceOutcome::IgnoredStale
    );
    assert_eq!(res.data().map(Vec::len), Some(3));
}

#[test]
fn paged_resource_supports_incremental_pages_reload_and_stale_discard() {
    let mut paged: PagedResource<u32, usize, String> = PagedResource::new();
    assert_eq!(paged.status(), ResourceStatus::Idle);
    assert!(!paged.has_more());

    let t1 = paged.begin_reload(false);
    assert!(paged.is_loading());
    assert_eq!(
        paged.complete_page(t1, Ok(PageSlice::new(vec![1, 2], Some(2)))),
        ResourceOutcome::Applied
    );
    assert_eq!(paged.items(), &[1, 2]);
    assert!(paged.has_more());

    // Load page 2.
    let (t2, cursor) = match paged.begin_load_more() {
        Some(pair) => pair,
        None => panic!("expected load_more cursor"),
    };
    assert_eq!(cursor, 2);
    assert!(paged.is_loading_more());
    // Concurrent load_more is gated while in flight.
    assert!(paged.begin_load_more().is_none());

    assert_eq!(
        paged.complete_page(t2, Ok(PageSlice::new(vec![3, 4], None))),
        ResourceOutcome::Applied
    );
    assert_eq!(paged.items(), &[1, 2, 3, 4]);
    assert!(!paged.has_more());

    // Reload keeping previous items + local mutation invalidating reload.
    let t3 = paged.begin_reload(true);
    assert!(paged.is_refreshing());
    assert_eq!(paged.items(), &[1, 2, 3, 4]);
    paged.mutate_items(|items| items.push(5));
    assert_eq!(
        paged.complete_page(t3, Ok(PageSlice::new(vec![99], None))),
        ResourceOutcome::IgnoredStale
    );
    assert_eq!(paged.items(), &[1, 2, 3, 4, 5]);
}
