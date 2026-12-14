//! Unified window close protection ([`install_window_close_guard`], [`request_window_close`],
//! [`force_close_window`], [`confirm_window_close_if_dirty`]).
//!
//! Coordinates BOTH native OS close triggers (Alt+F4, Win32 `WM_CLOSE`, macOS traffic light via
//! `Window::on_window_should_close`) AND frameless [`crate::NorelTitlebar`] close clicks through a
//! single per-window guard registry that cleans up automatically when windows close (zero leaks).

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::{App, BorrowAppContext as _, Global, Window, WindowId};

use crate::business::{UnsavedDialogOptions, open_unsaved_changes_dialog};

type CloseGuardFn = Rc<dyn Fn(&mut Window, &mut App) -> bool>;

#[derive(Clone)]
struct CloseGuardEntry {
    guard: CloseGuardFn,
    bypass_once: Rc<Cell<bool>>,
}

#[derive(Default)]
struct WindowCloseRegistry {
    guards: HashMap<WindowId, CloseGuardEntry>,
    cleanup_installed: bool,
}

impl Global for WindowCloseRegistry {}

fn ensure_cleanup(cx: &mut App) {
    let needs_install = cx
        .try_global::<WindowCloseRegistry>()
        .is_none_or(|reg| !reg.cleanup_installed);
    if !needs_install {
        return;
    }
    if cx.try_global::<WindowCloseRegistry>().is_none() {
        cx.set_global(WindowCloseRegistry::default());
    }
    cx.update_global::<WindowCloseRegistry, _>(|reg, _| reg.cleanup_installed = true);
    cx.on_window_closed(|cx, closed_id| {
        if cx.try_global::<WindowCloseRegistry>().is_some() {
            cx.update_global::<WindowCloseRegistry, _>(|reg, _| {
                let _ = reg.guards.remove(&closed_id);
            });
        }
    })
    .detach();
}

/// Registers a unified close guard for `window` covering both OS close requests
/// (`on_window_should_close`) and frameless [`crate::NorelTitlebar`] close clicks.
///
/// Return `true` to allow closing immediately, or `false` to keep the window open (for example
/// while showing an unsaved-changes confirmation modal or waiting on an in-flight save).
pub fn install_window_close_guard(
    window: &mut Window,
    cx: &mut App,
    should_close: impl Fn(&mut Window, &mut App) -> bool + 'static,
) {
    ensure_cleanup(cx);
    let win_id = window.window_handle().window_id();
    let guard: CloseGuardFn = Rc::new(should_close);
    let bypass_once = Rc::new(Cell::new(false));
    let entry = CloseGuardEntry {
        guard: Rc::clone(&guard),
        bypass_once: Rc::clone(&bypass_once),
    };
    cx.update_global::<WindowCloseRegistry, _>(|reg, _| {
        reg.guards.insert(win_id, entry);
    });
    window.on_window_should_close(cx, move |window, cx| {
        if bypass_once.replace(false) {
            return true;
        }
        guard(window, cx)
    });
}

/// Removes any close guard registered on `window` so subsequent close requests proceed immediately.
pub fn clear_window_close_guard(window: &mut Window, cx: &mut App) {
    let win_id = window.window_handle().window_id();
    if cx.try_global::<WindowCloseRegistry>().is_some() {
        cx.update_global::<WindowCloseRegistry, _>(|reg, _| {
            let _ = reg.guards.remove(&win_id);
        });
    }
    window.on_window_should_close(cx, |_, _| true);
}

/// Requests closing `window` through its registered close guard (if any).
///
/// Returns `true` if the window was closed, or `false` if the close guard vetoed closing.
pub fn request_window_close(window: &mut Window, cx: &mut App) -> bool {
    let win_id = window.window_handle().window_id();
    let entry = cx
        .try_global::<WindowCloseRegistry>()
        .and_then(|reg| reg.guards.get(&win_id).cloned());
    if let Some(entry) = entry
        && !entry.bypass_once.replace(false)
        && !(entry.guard)(window, cx)
    {
        return false;
    }
    window.remove_window();
    true
}

/// Closes `window` immediately, bypassing any installed unsaved-changes close guard (used after
/// the user confirms "Discard" or after "Save & Close" commits cleanly).
pub fn force_close_window(window: &mut Window, cx: &mut App) {
    let win_id = window.window_handle().window_id();
    if cx.try_global::<WindowCloseRegistry>().is_some() {
        cx.update_global::<WindowCloseRegistry, _>(|reg, _| {
            if let Some(entry) = reg.guards.get(&win_id) {
                entry.bypass_once.set(true);
            }
        });
    }
    window.remove_window();
}

/// Convenience helper for close guards: returns `true` immediately when `!is_dirty`; otherwise
/// opens an 8-language confirmation modal with Save & Close / Discard / Cancel and returns `false`.
pub fn confirm_window_close_if_dirty(
    is_dirty: bool,
    options: UnsavedDialogOptions,
    on_save_and_close: impl Fn(&mut Window, &mut App) + 'static,
    on_cancel: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    if !is_dirty {
        return true;
    }
    open_unsaved_changes_dialog(
        options,
        on_save_and_close,
        force_close_window,
        on_cancel,
        window,
        cx,
    );
    false
}

/// Evaluates whether a close attempt should proceed under pure guard + bypass state.
#[cfg(test)]
fn evaluate_close_decision(bypass: &Cell<bool>, guard_allows: impl FnOnce() -> bool) -> bool {
    if bypass.replace(false) {
        true
    } else {
        guard_allows()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bypass_latch_allows_one_forced_close_and_resets_afterward() {
        let bypass = Cell::new(false);
        assert!(!evaluate_close_decision(&bypass, || false));
        assert!(evaluate_close_decision(&bypass, || true));

        bypass.set(true);
        assert!(evaluate_close_decision(&bypass, || false));
        // Bypass is one-shot; subsequent close checks guard again.
        assert!(!evaluate_close_decision(&bypass, || false));
    }
}
