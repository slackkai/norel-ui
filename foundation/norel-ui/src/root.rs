//! Window root host and overlay presentation facade delegating to upstream `gpui-base::Root`
//! and `gpui-component` (`Dialog`, `Sheet`, `NotificationList`), reinforced with a window-level
//! scroll/click bleed-through guard for sheets and dialogs.

use gpui_kit::base::{Root, RootPlugin};
use gpui_kit::component::dialog::Dialog;
use gpui_kit::component::notification::{Notification, NotificationType};
use gpui_kit::component::sheet::Sheet;
use gpui_kit::component::{Placement, WindowExt as _};
use gpui_kit::{
    AnyView, App, AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, MouseButton, Render, SharedString, Styled as _, Subscription, Window, div, px,
};
use norel_design::keymap::{CommandId, CommandRegistry};
use norel_design::pane::ToastLevel;

use crate::overlays::{
    NorelDialog, NorelSheet, apply_norel_dialog_chrome, apply_norel_sheet_chrome,
    apply_norel_toast_chrome,
};
use crate::theme_bridge::with_active_design_state;

/// Window-scoped `RootPlugin` registered before `gpui-component::WindowState`.
///
/// Sits strictly above application content and strictly below `Sheet` / `Dialog` / `Notification`
/// layers so mouse clicks and wheel scroll events over a sheet backdrop or overscrolled sheet body
/// can never bleed through to background virtual lists or controls. Also hosts optional window
/// fallback focus recovery when an inline panel/drawer unmounts a focused control.
pub(crate) struct NorelOverlayScrollGuard {
    active: bool,
    sync_queued: bool,
    fallback_focus: Option<FocusHandle>,
    _focus_lost_sub: Subscription,
}

impl NorelOverlayScrollGuard {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let _focus_lost_sub = cx.on_focus_lost(window, |this, window, cx| {
            if window.has_active_dialog(cx) || window.has_active_sheet(cx) {
                return;
            }
            if let Some(fallback) = &this.fallback_focus {
                window.focus(fallback, cx);
                window.refresh();
            }
        });
        Self {
            active: false,
            sync_queued: false,
            fallback_focus: None,
            _focus_lost_sub,
        }
    }

    fn set_fallback_focus(handle: Option<FocusHandle>, window: &mut Window, cx: &mut App) {
        let guard = window
            .root::<Root>()
            .flatten()
            .and_then(|root| root.read(cx).plugin::<Self>());
        if let Some(guard) = guard {
            guard.update(cx, |this, _| this.fallback_focus = handle);
        }
    }

    fn sync_from_window(window: &mut Window, cx: &mut App) {
        let now_active = window.has_active_sheet(cx) || window.has_active_dialog(cx);
        let guard = window
            .root::<Root>()
            .flatten()
            .and_then(|root| root.read(cx).plugin::<Self>());

        if let Some(guard) = guard {
            guard.update(cx, |this, cx| {
                this.sync_queued = false;
                if this.active != now_active {
                    this.active = now_active;
                    cx.notify();
                }
            });
        }
    }
}

impl RootPlugin for NorelOverlayScrollGuard {
    fn prepare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // When an overlay is active, schedule one post-render check so closing via Escape,
        // backdrop click, or the upstream close button immediately disarms the shield.
        if self.active && !self.sync_queued {
            self.sync_queued = true;
            let weak = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                let now_active = window.has_active_sheet(cx) || window.has_active_dialog(cx);
                let _ = weak.update(cx, |this, cx| {
                    this.sync_queued = false;
                    if this.active != now_active {
                        this.active = now_active;
                        cx.notify();
                    }
                });
            });
        }
    }

    fn has_open_layers(&self, _cx: &App) -> bool {
        self.active
    }
}

impl Render for NorelOverlayScrollGuard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.active {
            return div().size_0().into_any_element();
        }

        let top_inset = with_active_design_state(cx, |p, _| p.style.spacing.titlebar_height);

        div()
            .id("norel-overlay-scroll-guard")
            .absolute()
            .top(px(top_inset))
            .left_0()
            .right_0()
            .bottom_0()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .into_any_element()
    }
}

pub(crate) fn register_overlay_guard_plugin(cx: &mut App) {
    Root::register_plugin::<NorelOverlayScrollGuard>(cx, NorelOverlayScrollGuard::new);
}

/// Canonical root mounting and overlay presentation facade for Norel desktop apps.
///
/// All windows must wrap their root view with [`NorelRoot::wrap`] so upstream `Dialog`,
/// `Sheet`, `NotificationList`, `FocusTrap`, and `NorelOverlayScrollGuard` layers are mounted.
pub struct NorelRoot;

impl NorelRoot {
    /// Wraps an application root view in `gpui_base::Root`, enabling all upstream overlays
    /// and Norel's scroll-bleed guard.
    pub fn wrap(view: impl Into<AnyView>, window: &mut Window, cx: &mut App) -> Entity<Root> {
        let view = view.into();
        cx.new(|cx| Root::new(view, window, cx))
    }

    /// Opens an upstream-managed modal [`Dialog`] (with automatic six-language chrome, `Presence`,
    /// `FocusTrap`, backdrop occlusion, and scroll bleed-through protection).
    pub fn open_dialog<F>(window: &mut Window, cx: &mut App, build: F)
    where
        F: Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static,
    {
        window.open_dialog(cx, move |dialog, window, cx| {
            let dialog = apply_norel_dialog_chrome(dialog, cx);
            build(dialog, window, cx)
        });
        NorelOverlayScrollGuard::sync_from_window(window, cx);
    }

    /// Opens a declarative six-language [`NorelDialog`] through [`Self::open_dialog`].
    pub fn open_norel_dialog(dialog: NorelDialog, window: &mut Window, cx: &mut App) {
        dialog.open(window, cx);
    }

    /// Opens an upstream-managed [`Sheet`] at `placement` with automatic six-language chrome and
    /// Norel's window-level scroll/click bleed-through shield.
    pub fn open_sheet<F>(placement: Placement, window: &mut Window, cx: &mut App, build: F)
    where
        F: Fn(Sheet, &mut Window, &mut App) -> Sheet + 'static,
    {
        window.open_sheet_at(placement, cx, move |sheet, window, cx| {
            let sheet = apply_norel_sheet_chrome(sheet, placement, cx);
            build(sheet, window, cx)
        });
        NorelOverlayScrollGuard::sync_from_window(window, cx);
    }

    /// Opens a declarative six-language [`NorelSheet`] through [`Self::open_sheet`].
    pub fn open_norel_sheet(sheet: NorelSheet, window: &mut Window, cx: &mut App) {
        sheet.open(window, cx);
    }

    /// Registers a window-level fallback [`FocusHandle`] restored whenever focus is lost outside
    /// active dialogs/sheets (for example when a focused inline drawer or tab unmounts), keeping
    /// global keyboard shortcuts such as `Ctrl/Cmd+K` responsive.
    pub fn set_fallback_focus(handle: Option<FocusHandle>, window: &mut Window, cx: &mut App) {
        NorelOverlayScrollGuard::set_fallback_focus(handle, window, cx);
    }

    /// Closes the topmost active [`Dialog`], if any.
    pub fn close_dialog(window: &mut Window, cx: &mut App) {
        window.close_dialog(cx);
        NorelOverlayScrollGuard::sync_from_window(window, cx);
    }

    /// Closes all active [`Dialog`]s on `window`.
    pub fn close_all_dialogs(window: &mut Window, cx: &mut App) {
        window.close_all_dialogs(cx);
        NorelOverlayScrollGuard::sync_from_window(window, cx);
    }

    /// Closes the active [`Sheet`], if any.
    pub fn close_sheet(window: &mut Window, cx: &mut App) {
        window.close_sheet(cx);
        NorelOverlayScrollGuard::sync_from_window(window, cx);
    }

    /// Returns `true` if at least one upstream [`Dialog`] is currently open.
    #[must_use]
    pub fn has_active_dialog(window: &mut Window, cx: &mut App) -> bool {
        window.has_active_dialog(cx)
    }

    /// Returns `true` if an upstream [`Sheet`] is currently open.
    #[must_use]
    pub fn has_active_sheet(window: &mut Window, cx: &mut App) -> bool {
        window.has_active_sheet(cx)
    }

    /// Pushes a [`Notification`] onto the window's upstream `NotificationList` with automatic
    /// 8-language toast chrome applied.
    pub fn push_notification(note: impl Into<Notification>, window: &mut Window, cx: &mut App) {
        let styled = apply_norel_toast_chrome(note.into(), cx);
        window.push_notification(styled, cx);
    }

    /// Clears all active toast notifications on `window`.
    pub fn clear_notifications(window: &mut Window, cx: &mut App) {
        window.clear_notifications(cx);
    }

    /// Opens a modal command palette backed by [`Self::open_dialog`] and borderless upstream
    /// `Command`, auto-focusing the search field and closing cleanly on selection or `Esc`.
    pub fn open_command_palette(
        registry: CommandRegistry,
        placeholder: impl Into<SharedString>,
        on_execute: impl Fn(&CommandId, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) {
        crate::command_palette::NorelCommandPalette::open(
            registry,
            placeholder,
            on_execute,
            window,
            cx,
        );
    }

    /// Maps a [`ToastLevel`] intent into an upstream [`Notification`] with automatic six-language
    /// toast chrome.
    pub fn push_toast(
        level: ToastLevel,
        title: impl Into<SharedString>,
        message: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let kind = match level {
            ToastLevel::Info => NotificationType::Info,
            ToastLevel::Success => NotificationType::Success,
            ToastLevel::Warning => NotificationType::Warning,
            ToastLevel::Error => NotificationType::Error,
        };
        let note = Notification::new()
            .title(title)
            .message(message)
            .with_type(kind);
        Self::push_notification(note, window, cx);
    }
}
