//! Multi-window desktop lifecycle helpers ([`NorelWindowSpec`], [`open_norel_window`],
//! [`NorelWindowRegistry`]).
//!
//! Gives independent apps the exact same frameless chrome, [`NorelRoot::wrap`], multi-monitor
//! geometry recall, and live OS appearance sync for secondary and named windows as [`crate::NorelApp`]
//! provides for the primary window.

use std::collections::HashMap;
use std::path::PathBuf;

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, BorrowAppContext as _, Context, Global, Pixels, Render,
    SharedString, Size, Task, Window, WindowHandle, WindowOptions, px, size,
};

use crate::app::{
    DEFAULT_MIN_WINDOW_HEIGHT_PX, DEFAULT_MIN_WINDOW_WIDTH_PX, DEFAULT_WINDOW_HEIGHT_PX,
    DEFAULT_WINDOW_WIDTH_PX,
};
use crate::desktop::system_theme::{
    SystemThemePolicy, apply_system_appearance, watch_system_theme,
};
use crate::desktop::window_state::{WindowStateStore, track_window_state};
use crate::root::NorelRoot;
use crate::theme_bridge::active_design_preset;
use crate::titlebar::frameless_window_options;

/// Configuration for opening a Norel-managed desktop window.
#[derive(Clone, Debug)]
pub struct NorelWindowSpec {
    pub title: SharedString,
    pub size: Size<Pixels>,
    pub min_size: Option<Size<Pixels>>,
    pub persist_app_id: Option<String>,
    pub persist_path: Option<PathBuf>,
    pub system_theme_policy: SystemThemePolicy,
}

impl NorelWindowSpec {
    /// Creates a default window specification with `title`.
    #[must_use]
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            size: size(px(DEFAULT_WINDOW_WIDTH_PX), px(DEFAULT_WINDOW_HEIGHT_PX)),
            min_size: None,
            persist_app_id: None,
            persist_path: None,
            system_theme_policy: SystemThemePolicy::Manual,
        }
    }

    #[must_use]
    pub fn window_size(mut self, width: Pixels, height: Pixels) -> Self {
        self.size = size(width.max(px(1.0)), height.max(px(1.0)));
        self
    }

    #[must_use]
    pub fn min_size(mut self, width: Pixels, height: Pixels) -> Self {
        self.min_size = Some(size(width.max(px(1.0)), height.max(px(1.0))));
        self
    }

    #[must_use]
    pub fn persist_window_state(mut self, app_id: impl Into<String>) -> Self {
        self.persist_app_id = Some(app_id.into());
        self.persist_path = None;
        self
    }

    #[must_use]
    pub fn persist_window_state_at(mut self, path: impl Into<PathBuf>) -> Self {
        self.persist_path = Some(path.into());
        self.persist_app_id = None;
        self
    }

    #[must_use]
    pub const fn follow_system_theme(mut self, policy: SystemThemePolicy) -> Self {
        self.system_theme_policy = policy;
        self
    }

    #[must_use]
    pub fn effective_min_size(&self) -> Size<Pixels> {
        let def = size(
            px(DEFAULT_MIN_WINDOW_WIDTH_PX).min(self.size.width),
            px(DEFAULT_MIN_WINDOW_HEIGHT_PX).min(self.size.height),
        );
        self.min_size.unwrap_or(def)
    }

    pub(crate) fn resolve_store(&self) -> Option<WindowStateStore> {
        if let Some(path) = &self.persist_path {
            Some(WindowStateStore::at_path(path.clone()))
        } else if let Some(app_id) = &self.persist_app_id {
            WindowStateStore::for_app(app_id).ok()
        } else {
            None
        }
    }

    pub(crate) fn build_options(
        &self,
        store: Option<&WindowStateStore>,
        cx: &App,
    ) -> WindowOptions {
        let preset = active_design_preset(cx);
        let min_size = self.effective_min_size();
        let mut opts = frameless_window_options(self.title.clone(), &preset, self.size, cx);
        opts.window_min_size = Some(min_size);
        if let Some(store) = store
            && let Ok(Some(snapshot)) = store.load()
        {
            let (bounds, display_id) = snapshot.resolve_window_bounds_and_display(min_size, cx);
            opts.window_bounds = Some(bounds);
            opts.display_id = display_id;
        }
        opts
    }
}

/// Opens a full-chrome Norel desktop window wrapped in [`NorelRoot::wrap`] with optional bounds
/// persistence, multi-monitor `DisplayId` restoration, and live system-theme tracking.
pub fn open_norel_window<V, F>(
    spec: NorelWindowSpec,
    cx: &mut App,
    build_root: F,
) -> Task<Result<WindowHandle<gpui_kit::base::Root>, String>>
where
    V: Render + 'static,
    F: FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
{
    let store = spec.resolve_store();
    let policy = spec.system_theme_policy;
    let opts = spec.build_options(store.as_ref(), cx);
    let open_task = cx.open_window(opts, move |window, cx| {
        let view = cx.new(|cx| build_root(window, cx));
        NorelRoot::wrap(view, window, cx)
    });
    cx.spawn(async move |cx| {
        let handle = open_task.await.map_err(|err| err.to_string())?;
        cx.update(|cx| {
            let _ = handle.update(cx, |_, window, cx| {
                if let Some(store) = store {
                    track_window_state(store, window, cx).detach();
                }
                watch_system_theme(window, policy).detach();
                window.defer(cx, move |window, cx| {
                    let _ = apply_system_appearance(policy, window, cx);
                });
            });
            cx.activate(true);
        });
        Ok(handle)
    })
}

#[derive(Default)]
struct NamedWindowsGlobal {
    windows: HashMap<SharedString, AnyWindowHandle>,
    cleanup_installed: bool,
}

impl Global for NamedWindowsGlobal {}

fn ensure_registry_cleanup(cx: &mut App) {
    let needs = cx
        .try_global::<NamedWindowsGlobal>()
        .is_none_or(|g| !g.cleanup_installed);
    if !needs {
        return;
    }
    if cx.try_global::<NamedWindowsGlobal>().is_none() {
        cx.set_global(NamedWindowsGlobal::default());
    }
    cx.update_global::<NamedWindowsGlobal, _>(|g, _| g.cleanup_installed = true);
    cx.on_window_closed(|cx, closed_id| {
        if cx.try_global::<NamedWindowsGlobal>().is_some() {
            cx.update_global::<NamedWindowsGlobal, _>(|g, _| {
                g.windows
                    .retain(|_, handle| handle.window_id() != closed_id);
            });
        }
    })
    .detach();
}

/// Optional named multi-window manager supporting focus-existing-or-open semantics with automatic
/// cleanup when windows close.
pub struct NorelWindowRegistry;

impl NorelWindowRegistry {
    /// Focuses an existing window registered under `key`, or opens and registers a new one.
    pub fn open_or_focus<V, F>(
        key: impl Into<SharedString>,
        spec: NorelWindowSpec,
        cx: &mut App,
        build_root: F,
    ) where
        V: Render + 'static,
        F: FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
    {
        ensure_registry_cleanup(cx);
        let key = key.into();
        if Self::focus(key.as_ref(), cx) {
            return;
        }
        let task = open_norel_window(spec, cx, build_root);
        cx.spawn(async move |cx| {
            if let Ok(handle) = task.await {
                cx.update(|cx| {
                    ensure_registry_cleanup(cx);
                    cx.update_global::<NamedWindowsGlobal, _>(|g, _| {
                        g.windows.insert(key, handle.into());
                    });
                });
            }
        })
        .detach();
    }

    /// Activates and focuses the named window `key` if it is currently open.
    pub fn focus(key: &str, cx: &mut App) -> bool {
        let handle = cx
            .try_global::<NamedWindowsGlobal>()
            .and_then(|g| g.windows.get(key).copied());
        let Some(handle) = handle else {
            return false;
        };
        let focused = handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok();
        if !focused && cx.try_global::<NamedWindowsGlobal>().is_some() {
            cx.update_global::<NamedWindowsGlobal, _>(|g, _| {
                let _ = g.windows.remove(key);
            });
        }
        focused
    }

    /// Requests closing the named window `key` (routing through its [`super::window_close`] guard).
    pub fn close(key: &str, cx: &mut App) -> bool {
        let handle = cx
            .try_global::<NamedWindowsGlobal>()
            .and_then(|g| g.windows.get(key).copied());
        let Some(handle) = handle else {
            return false;
        };
        handle
            .update(cx, |_, window, cx| {
                super::window_close::request_window_close(window, cx)
            })
            .unwrap_or(false)
    }

    #[must_use]
    pub fn is_open(key: &str, cx: &App) -> bool {
        cx.try_global::<NamedWindowsGlobal>()
            .is_some_and(|g| g.windows.contains_key(key))
    }

    #[must_use]
    pub fn open_count(cx: &App) -> usize {
        cx.try_global::<NamedWindowsGlobal>()
            .map_or(0, |g| g.windows.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_spec_clamps_sizes_and_resolves_explicit_store() {
        let spec = NorelWindowSpec::new("Inspector")
            .window_size(px(480.0), px(320.0))
            .persist_window_state_at("inspector.json")
            .follow_system_theme(SystemThemePolicy::FollowSystem);
        assert_eq!(spec.effective_min_size(), size(px(480.0), px(320.0)));
        assert_eq!(
            spec.resolve_store(),
            Some(WindowStateStore::at_path("inspector.json"))
        );
        assert_eq!(spec.system_theme_policy, SystemThemePolicy::FollowSystem);
    }
}
