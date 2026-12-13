use std::fs;

use gpui_kit::{Bounds, Pixels, WindowBounds, point, px, size};

use super::{
    WINDOW_STATE_SCHEMA_VERSION, WindowPlacement, WindowStateError, WindowStateSnapshot,
    WindowStateStore,
};

fn display(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
    Bounds {
        origin: point(px(x), px(y)),
        size: size(px(w), px(h)),
    }
}

#[test]
fn snapshot_json_roundtrip_and_validation() {
    let bounds = WindowBounds::Maximized(display(120.0, 80.0, 1400.0, 900.0));
    let snap = WindowStateSnapshot::from_window_bounds(bounds);
    assert_eq!(snap.placement, WindowPlacement::Maximized);
    assert!(snap.is_plausible_live_capture());

    let json = snap.to_json().ok().unwrap_or_default();
    let parsed = WindowStateSnapshot::from_json(&json);
    assert_eq!(parsed.ok(), Some(snap));

    assert!(matches!(
        WindowStateSnapshot::from_json(
            r#"{"schema_version":99,"placement":"windowed","x":0,"y":0,"width":800,"height":600}"#
        ),
        Err(WindowStateError::UnsupportedVersion(99))
    ));
    assert!(matches!(
        WindowStateSnapshot::from_json(
            r#"{"schema_version":1,"placement":"windowed","x":0,"y":0,"width":0,"height":600}"#
        ),
        Err(WindowStateError::InvalidGeometry)
    ));

    let minimized = WindowStateSnapshot {
        schema_version: WINDOW_STATE_SCHEMA_VERSION,
        placement: WindowPlacement::Windowed,
        x: -32_000.0,
        y: -32_000.0,
        width: 160.0,
        height: 28.0,
    };
    assert!(!minimized.is_plausible_live_capture());
}

#[test]
fn resolve_window_bounds_clamps_and_recovers_disconnected_monitor() {
    let primary = display(0.0, 0.0, 1920.0, 1040.0);
    let secondary = display(1920.0, 0.0, 2560.0, 1400.0);
    let min_sz = size(px(720.0), px(520.0));

    // Saved on secondary monitor -> kept while secondary is connected.
    let on_second = WindowStateSnapshot {
        schema_version: WINDOW_STATE_SCHEMA_VERSION,
        placement: WindowPlacement::Windowed,
        x: 2100.0,
        y: 120.0,
        width: 1200.0,
        height: 800.0,
    };
    let kept = on_second.resolve_window_bounds(min_sz, &[primary, secondary]);
    assert_eq!(
        kept,
        WindowBounds::Windowed(display(2100.0, 120.0, 1200.0, 800.0))
    );

    // Secondary unplugged -> centered cleanly on primary display.
    let recovered = on_second.resolve_window_bounds(min_sz, &[primary]);
    assert_eq!(
        recovered,
        WindowBounds::Windowed(display(360.0, 120.0, 1200.0, 800.0))
    );

    // Smaller than min_size + Maximized placement preserved.
    let tiny_max = WindowStateSnapshot {
        schema_version: WINDOW_STATE_SCHEMA_VERSION,
        placement: WindowPlacement::Maximized,
        x: 100.0,
        y: 100.0,
        width: 300.0,
        height: 200.0,
    };
    let clamped = tiny_max.resolve_window_bounds(min_sz, &[primary]);
    assert_eq!(
        clamped,
        WindowBounds::Maximized(display(100.0, 100.0, 720.0, 520.0))
    );

    // Titlebar pushed above top of screen -> recovered onto primary.
    let off_top = WindowStateSnapshot {
        schema_version: WINDOW_STATE_SCHEMA_VERSION,
        placement: WindowPlacement::Windowed,
        x: 200.0,
        y: -120.0,
        width: 1000.0,
        height: 700.0,
    };
    let safe_top = off_top.resolve_window_bounds(min_sz, &[primary]);
    assert_eq!(
        safe_top,
        WindowBounds::Windowed(display(460.0, 170.0, 1000.0, 700.0))
    );
}

#[test]
fn store_loads_none_when_missing_and_roundtrips_on_disk() {
    let unique = format!(
        "norel-window-state-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );
    let dir = std::env::temp_dir().join(unique);
    let store = WindowStateStore::at_path(dir.join("nested").join("window-state.json"));

    assert_eq!(store.load().ok(), Some(None));

    let snap = WindowStateSnapshot::from_window_bounds(WindowBounds::Windowed(display(
        64.0, 48.0, 1280.0, 760.0,
    )));
    assert!(store.save(&snap).is_ok());
    assert_eq!(store.load().ok(), Some(Some(snap)));

    let _ = fs::remove_dir_all(&dir);
}
