//! Production desktop application infrastructure for `norel-ui`:
//!
//! - [`window_state`]: multi-monitor-safe window geometry & placement persistence (`Windowed`,
//!   `Maximized`, `Fullscreen`) with zero resize disk I/O and reliable save across all close paths.
//! - [`system_theme`]: live OS appearance following (`Manual`, `FollowSystem`,
//!   `FollowSystemPreferOled`) with automatic Windows Mica/High-Contrast/Reduce-Motion
//!   reconciliation.
//! - [`file_dialogs`]: native OS file/folder open & save prompts and file-manager reveal.
//! - [`file_drop`]: token-driven external file drag-and-drop container (`NorelFileDropZone`).

pub mod file_dialogs;
pub mod file_drop;
pub mod system_theme;
pub mod window_state;

pub use file_dialogs::{FileDialogError, NorelFileDialog};
pub use file_drop::{NorelFileDropZone, filter_dropped_paths};
pub use system_theme::{
    SystemThemePolicy, apply_system_appearance, resolve_mode_for_appearance,
    resolve_preset_for_appearance, watch_system_theme, watch_system_theme_with,
};
pub use window_state::{
    WINDOW_STATE_SCHEMA_VERSION, WindowPlacement, WindowStateError, WindowStateSnapshot,
    WindowStateStore, collect_display_bounds, track_window_state,
};
