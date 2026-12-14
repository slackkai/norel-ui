//! Multi-monitor-safe desktop window geometry and placement persistence.
//!
//! Tracks window bounds in memory via `Context::observe_window_bounds` (zero disk I/O during
//! interactive drag/resize) and persists once when the window closes via `App::on_window_closed`
//! (covering titlebar close buttons, `Alt+F4`, `WM_CLOSE`, and programmatic `remove_window()`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui_kit::{
    App, AppContext as _, BorrowAppContext as _, Bounds, DisplayId, Entity, Global, Pixels, Size,
    Subscription, Window, WindowBounds, WindowId, point, px, size,
};
use norel_design::paths::{AppPaths as _, PalError, StandardAppPaths};
use serde::{Deserialize, Serialize};

/// Current JSON schema version written by [`WindowStateStore`].
pub const WINDOW_STATE_SCHEMA_VERSION: u32 = 1;

const WINDOW_STATE_FILENAME: &str = "window-state.json";
const MIN_VISIBLE_GRAB_WIDTH_PX: f32 = 80.0;
const MIN_VISIBLE_GRAB_HEIGHT_PX: f32 = 48.0;
const MIN_VISIBLE_TITLE_OVERLAP_PX: f32 = 16.0;
const MIN_PLAUSIBLE_WIDTH_PX: f32 = 120.0;
const MIN_PLAUSIBLE_HEIGHT_PX: f32 = 80.0;
const MINIMIZED_SENTINEL_COORD_PX: f32 = -16_000.0;

/// Serialized window placement state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WindowPlacement {
    #[default]
    Windowed,
    Maximized,
    Fullscreen,
}

impl WindowPlacement {
    #[must_use]
    const fn to_window_bounds(self, bounds: Bounds<Pixels>) -> WindowBounds {
        match self {
            Self::Windowed => WindowBounds::Windowed(bounds),
            Self::Maximized => WindowBounds::Maximized(bounds),
            Self::Fullscreen => WindowBounds::Fullscreen(bounds),
        }
    }
}

/// Errors produced when resolving, reading, validating, or saving persisted window state.
#[derive(Debug)]
pub enum WindowStateError {
    /// Failed to resolve a platform application config directory.
    Path(PalError),
    /// Filesystem read/write failure.
    Io(io::Error),
    /// JSON serialization or parsing failure.
    Json(serde_json::Error),
    /// Persisted schema version is unsupported by this build.
    UnsupportedVersion(u32),
    /// Persisted coordinates or dimensions are non-finite or non-positive.
    InvalidGeometry,
}

impl fmt::Display for WindowStateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path(err) => write!(f, "window state path error: {err}"),
            Self::Io(err) => write!(f, "window state I/O error: {err}"),
            Self::Json(err) => write!(f, "window state JSON error: {err}"),
            Self::UnsupportedVersion(v) => {
                write!(f, "unsupported window state schema version {v}")
            }
            Self::InvalidGeometry => write!(f, "window state contains invalid geometry"),
        }
    }
}

impl std::error::Error for WindowStateError {}

impl From<PalError> for WindowStateError {
    fn from(err: PalError) -> Self {
        Self::Path(err)
    }
}
impl From<io::Error> for WindowStateError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}
impl From<serde_json::Error> for WindowStateError {
    fn from(err: serde_json::Error) -> Self {
        Self::Json(err)
    }
}

/// Versioned snapshot of desktop window placement and logical restore bounds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowStateSnapshot {
    /// Schema version (`WINDOW_STATE_SCHEMA_VERSION`).
    pub schema_version: u32,
    /// Placement mode (`windowed`, `maximized`, or `fullscreen`).
    pub placement: WindowPlacement,
    /// Restore origin X in logical pixels.
    pub x: f32,
    /// Restore origin Y in logical pixels.
    pub y: f32,
    /// Restore width in logical pixels.
    pub width: f32,
    /// Restore height in logical pixels.
    pub height: f32,
}

impl WindowStateSnapshot {
    /// Builds a snapshot from GPUI [`WindowBounds`] (preserving restore geometry for maximized
    /// and fullscreen windows).
    #[must_use]
    pub fn from_window_bounds(bounds: WindowBounds) -> Self {
        let (placement, rect) = match bounds {
            WindowBounds::Windowed(rect) => (WindowPlacement::Windowed, rect),
            WindowBounds::Maximized(rect) => (WindowPlacement::Maximized, rect),
            WindowBounds::Fullscreen(rect) => (WindowPlacement::Fullscreen, rect),
        };
        Self {
            schema_version: WINDOW_STATE_SCHEMA_VERSION,
            placement,
            x: f32::from(rect.origin.x),
            y: f32::from(rect.origin.y),
            width: f32::from(rect.size.width),
            height: f32::from(rect.size.height),
        }
    }

    /// Captures the live window's current placement and restore geometry.
    #[must_use]
    pub fn capture(window: &Window) -> Self {
        Self::from_window_bounds(window.window_bounds())
    }

    /// Validates schema version and numeric geometry invariants.
    pub fn validate(&self) -> Result<(), WindowStateError> {
        if self.schema_version != WINDOW_STATE_SCHEMA_VERSION {
            return Err(WindowStateError::UnsupportedVersion(self.schema_version));
        }
        let finite = self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite();
        if !finite || self.width <= 0.0 || self.height <= 0.0 {
            return Err(WindowStateError::InvalidGeometry);
        }
        Ok(())
    }

    /// Returns `false` for Windows minimized sentinel rects (e.g. `-32000,-32000` or tiny icons)
    /// so minimizing before exit never overwrites valid restore geometry.
    #[must_use]
    pub fn is_plausible_live_capture(&self) -> bool {
        self.validate().is_ok()
            && self.width >= MIN_PLAUSIBLE_WIDTH_PX
            && self.height >= MIN_PLAUSIBLE_HEIGHT_PX
            && self.x > MINIMIZED_SENTINEL_COORD_PX
            && self.y > MINIMIZED_SENTINEL_COORD_PX
    }

    /// Serializes this snapshot to pretty-printed JSON after validation.
    pub fn to_json(&self) -> Result<String, WindowStateError> {
        self.validate()?;
        Ok(serde_json::to_string_pretty(self)?)
    }

    /// Parses and validates a JSON snapshot string.
    pub fn from_json(raw: &str) -> Result<Self, WindowStateError> {
        let snapshot: Self = serde_json::from_str(raw)?;
        snapshot.validate()?;
        Ok(snapshot)
    }

    /// Resolves safe GPUI [`WindowBounds`] clamped to `min_size` and verified against connected
    /// display work areas (`displays`, primary display first).
    ///
    /// If the saved titlebar grab region no longer intersects any connected display (for example,
    /// an external monitor was unplugged), centers and clamps the window inside `displays[0]`.
    #[must_use]
    pub fn resolve_window_bounds(
        &self,
        min_size: Size<Pixels>,
        displays: &[Bounds<Pixels>],
    ) -> WindowBounds {
        let min_w = f32::from(min_size.width).max(1.0);
        let min_h = f32::from(min_size.height).max(1.0);
        let width = self.width.max(min_w);
        let height = self.height.max(min_h);
        let rect = Bounds {
            origin: point(px(self.x), px(self.y)),
            size: size(px(width), px(height)),
        };

        let Some(&primary) = displays.first() else {
            return self.placement.to_window_bounds(rect);
        };

        if displays.iter().any(|d| is_titlebar_grabbable(rect, *d)) {
            return self.placement.to_window_bounds(rect);
        }

        let primary_w = f32::from(primary.size.width).max(1.0);
        let primary_h = f32::from(primary.size.height).max(1.0);
        let safe_w = width.min(primary_w).max(min_w.min(primary_w));
        let safe_h = height.min(primary_h).max(min_h.min(primary_h));
        let safe_x = f32::from(primary.origin.x) + ((primary_w - safe_w) * 0.5).max(0.0);
        let safe_y = f32::from(primary.origin.y) + ((primary_h - safe_h) * 0.5).max(0.0);

        self.placement.to_window_bounds(Bounds {
            origin: point(px(safe_x), px(safe_y)),
            size: size(px(safe_w), px(safe_h)),
        })
    }

    /// Resolves safe [`WindowBounds`] AND the matching connected [`DisplayId`] (important on
    /// multi-monitor and mixed-DPI setups so secondary-monitor placement is preserved).
    #[must_use]
    pub fn resolve_window_bounds_and_display(
        &self,
        min_size: Size<Pixels>,
        cx: &App,
    ) -> (WindowBounds, Option<DisplayId>) {
        let entries = collect_displays_with_ids(cx);
        let bounds_list: Vec<Bounds<Pixels>> = entries.iter().map(|(_, b)| *b).collect();
        let resolved = self.resolve_window_bounds(min_size, &bounds_list);
        let target_rect = match resolved {
            WindowBounds::Windowed(b)
            | WindowBounds::Maximized(b)
            | WindowBounds::Fullscreen(b) => b,
        };
        let primary_id = entries.first().map(|(id, _)| *id);
        let display_id = entries
            .iter()
            .find(|(_, b)| is_titlebar_grabbable(target_rect, *b))
            .map(|(id, _)| *id)
            .or(primary_id);
        (resolved, display_id)
    }
}

fn is_titlebar_grabbable(rect: Bounds<Pixels>, display: Bounds<Pixels>) -> bool {
    let rx0 = f32::from(rect.origin.x);
    let ry0 = f32::from(rect.origin.y);
    let rw = f32::from(rect.size.width);
    let rh = f32::from(rect.size.height);
    let rx1 = rx0 + rw;
    let title_y1 = ry0 + rh.min(MIN_VISIBLE_GRAB_HEIGHT_PX);

    let dx0 = f32::from(display.origin.x);
    let dy0 = f32::from(display.origin.y);
    let dx1 = dx0 + f32::from(display.size.width);
    let dy1 = dy0 + f32::from(display.size.height);

    let overlap_x = (rx1.min(dx1) - rx0.max(dx0)).max(0.0);
    let overlap_y = (title_y1.min(dy1) - ry0.max(dy0)).max(0.0);

    overlap_x >= MIN_VISIBLE_GRAB_WIDTH_PX.min(rw)
        && overlap_y >= MIN_VISIBLE_TITLE_OVERLAP_PX.min(rh)
}

fn collect_displays_with_ids(cx: &App) -> Vec<(DisplayId, Bounds<Pixels>)> {
    let primary = cx.primary_display();
    let primary_id = primary.as_ref().map(|d| d.id());
    let mut entries = Vec::new();
    if let Some(display) = primary {
        entries.push((display.id(), display.visible_bounds()));
    }
    for display in cx.displays() {
        if primary_id != Some(display.id()) {
            entries.push((display.id(), display.visible_bounds()));
        }
    }
    entries
}

/// Collects connected display visible work areas (`visible_bounds`, excluding taskbars), placing
/// the primary display first when available.
#[must_use]
pub fn collect_display_bounds(cx: &App) -> Vec<Bounds<Pixels>> {
    collect_displays_with_ids(cx)
        .into_iter()
        .map(|(_, b)| b)
        .collect()
}

/// JSON file store for [`WindowStateSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowStateStore {
    path: PathBuf,
}

impl WindowStateStore {
    /// Resolves `%APPDATA%\<app_name>\config\window-state.json` on Windows (and platform
    /// equivalents via [`StandardAppPaths`]).
    pub fn for_app(app_name: impl AsRef<str>) -> Result<Self, WindowStateError> {
        let dir = StandardAppPaths::current().config_dir(app_name.as_ref())?;
        Ok(Self {
            path: dir.join(WINDOW_STATE_FILENAME),
        })
    }

    /// Creates a store targeting an explicit JSON file path.
    #[must_use]
    pub fn at_path(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Returns the backing file path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Loads and validates the saved snapshot, returning `Ok(None)` when the file does not exist.
    pub fn load(&self) -> Result<Option<WindowStateSnapshot>, WindowStateError> {
        let raw = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(err.into()),
        };
        WindowStateSnapshot::from_json(&raw).map(Some)
    }

    /// Atomically persists `snapshot` to disk, creating parent directories when needed.
    pub fn save(&self, snapshot: &WindowStateSnapshot) -> Result<(), WindowStateError> {
        let json = snapshot.to_json()?;
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let temp_path = temp_sibling_path(&self.path);
        fs::write(&temp_path, json.as_bytes())?;
        if fs::rename(&temp_path, &self.path).is_err() {
            let write_result = fs::write(&self.path, json.as_bytes());
            let _ = fs::remove_file(&temp_path);
            write_result?;
        }
        Ok(())
    }
}

fn temp_sibling_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_else(|| WINDOW_STATE_FILENAME.into());
    name.push(format!(".tmp.{}", std::process::id()));
    path.with_file_name(name)
}

struct WindowBoundsObserver {
    _bounds_sub: Subscription,
}

struct TrackedWindowEntry {
    store: WindowStateStore,
    latest: Rc<RefCell<Option<WindowStateSnapshot>>>,
    _observer: Entity<WindowBoundsObserver>,
}

#[derive(Default)]
struct WindowStateRegistry {
    tracked: HashMap<WindowId, TrackedWindowEntry>,
    cleanup_installed: bool,
}

impl Global for WindowStateRegistry {}

fn ensure_tracker_cleanup(cx: &mut App) {
    let needs = cx
        .try_global::<WindowStateRegistry>()
        .is_none_or(|reg| !reg.cleanup_installed);
    if !needs {
        return;
    }
    if cx.try_global::<WindowStateRegistry>().is_none() {
        cx.set_global(WindowStateRegistry::default());
    }
    cx.update_global::<WindowStateRegistry, _>(|reg, _| reg.cleanup_installed = true);
    cx.on_window_closed(|cx, closed_id| {
        let removed = if cx.try_global::<WindowStateRegistry>().is_some() {
            cx.update_global::<WindowStateRegistry, _>(|reg, _| reg.tracked.remove(&closed_id))
        } else {
            None
        };
        if let Some(entry) = removed
            && let Some(snapshot) = entry.latest.borrow().as_ref()
        {
            let _ = entry.store.save(snapshot);
        }
    })
    .detach();
}

/// Tracks `window` bounds in memory via `observe_window_bounds` (zero disk I/O during resize) and
/// persists the latest plausible snapshot once when `window` closes via a single leak-free
/// app-wide registry (safe across unbounded multi-window open/close cycles).
pub fn track_window_state(
    store: WindowStateStore,
    window: &mut Window,
    cx: &mut App,
) -> Subscription {
    ensure_tracker_cleanup(cx);
    let target_id = window.window_handle().window_id();
    let initial = WindowStateSnapshot::capture(window);
    let latest = Rc::new(RefCell::new(
        initial.is_plausible_live_capture().then_some(initial),
    ));

    let latest_for_bounds = Rc::clone(&latest);
    let observer = cx.new(|cx| {
        let bounds_sub = cx.observe_window_bounds(window, move |_, window, _cx| {
            let snap = WindowStateSnapshot::capture(window);
            if snap.is_plausible_live_capture() {
                *latest_for_bounds.borrow_mut() = Some(snap);
            }
        });
        WindowBoundsObserver {
            _bounds_sub: bounds_sub,
        }
    });

    cx.update_global::<WindowStateRegistry, _>(|reg, _| {
        reg.tracked.insert(
            target_id,
            TrackedWindowEntry {
                store,
                latest,
                _observer: observer,
            },
        );
    });

    Subscription::new(move || {})
}

#[cfg(test)]
#[path = "window_state_tests.rs"]
mod tests;
