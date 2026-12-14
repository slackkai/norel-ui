//! Production desktop application infrastructure for `norel-ui`:
//!
//! - [`window_state`]: multi-monitor-safe window geometry & placement persistence (`Windowed`,
//!   `Maximized`, `Fullscreen`) with zero resize disk I/O and leak-free cleanup.
//! - [`window_close`]: unified OS + frameless-titlebar unsaved window close guard.
//! - [`window_manager`]: multi-window launcher & named window registry (`NorelWindowSpec`,
//!   `open_norel_window`, `NorelWindowRegistry`).
//! - [`system_theme`]: live OS appearance following (`Manual`, `FollowSystem`,
//!   `FollowSystemPreferOled`) with automatic Windows Mica/High-Contrast/Reduce-Motion
//!   reconciliation.
//! - [`file_dialogs`]: native OS file/folder open & save prompts and file-manager reveal.
//! - [`file_drop`]: token-driven external file drag-and-drop container (`NorelFileDropZone`).
//! - [`i18n`]: upstream locale bridge and localized Norel UI string tables.

pub mod file_dialogs;
pub mod file_drop;
pub mod i18n;
pub mod system_theme;
pub mod window_close;
pub mod window_manager;
pub mod window_state;

pub use file_dialogs::{FileDialogError, NorelFileDialog};
pub use file_drop::{NorelFileDropZone, filter_dropped_paths};
pub use i18n::{NorelLocaleStrings, set_ui_locale, ui_locale};
pub use system_theme::{
    SystemThemePolicy, apply_system_appearance, resolve_mode_for_appearance,
    resolve_preset_for_appearance, watch_system_theme, watch_system_theme_with,
};
pub use window_close::{
    clear_window_close_guard, confirm_window_close_if_dirty, force_close_window,
    install_window_close_guard, request_window_close,
};
pub use window_manager::{NorelWindowRegistry, NorelWindowSpec, open_norel_window};
pub use window_state::{
    WINDOW_STATE_SCHEMA_VERSION, WindowPlacement, WindowStateError, WindowStateSnapshot,
    WindowStateStore, collect_display_bounds, track_window_state,
};
