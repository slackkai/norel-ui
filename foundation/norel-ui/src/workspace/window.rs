//! Floating panels keep a controller handle until the host window is closed.
use super::{NorelWorkspace, Result, Windows, WorkspaceError};
use crate::theme_bridge::with_active_design_state;
use crate::upstream::PanelHandle;
use crate::{
    NorelButton, NorelRoot, NorelTitlebar, active_backdrop_status, active_design_preset,
    active_surface_bg, apply_window_backdrop, frameless_window_options, rgba_to_hsla,
};
use gpui_kit::component::v_flex;
use gpui_kit::{
    AnyView, AnyWindowHandle, App, AppContext as _, Context, IntoElement, ParentElement as _,
    Render, SharedString, Styled as _, Task, Window, WindowId, div, px, size,
};
use norel_design::{BackdropCapability, SurfaceLevel, ThemeMode};
use std::rc::Rc;

pub(super) enum FloatingWindow {
    Pending(u64, Task<()>),
    Open(AnyWindowHandle),
}

impl FloatingWindow {
    pub(super) fn matches_window(&self, id: WindowId) -> bool {
        matches!(self, Self::Open(handle) if handle.window_id() == id)
    }

    pub(super) fn close(self, cx: &mut App) {
        match self {
            Self::Pending(_, task) => drop(task),
            Self::Open(handle) => {
                let _ = handle.update(cx, |_, win, _| win.remove_window());
            }
        }
    }
}

struct FloatingView {
    _owner: NorelWorkspace,
    title: SharedString,
    view: AnyView,
    padded: bool,
    last_backdrop: (BackdropCapability, ThemeMode),
}
impl Render for FloatingView {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (sync, fg, pad_md, pad_sm) = with_active_design_state(cx, |preset, resolved| {
            (
                (resolved, preset.style.mode),
                rgba_to_hsla(preset.style.colors.on_surface),
                preset.style.spacing.md,
                preset.style.spacing.sm,
            )
        });
        if self.last_backdrop != sync {
            self.last_backdrop = sync;
            w.defer(cx, |w, cx| {
                let mut preset = active_design_preset(cx);
                preset.style.resolved_backdrop = active_backdrop_status(cx).0;
                let _ = apply_window_backdrop(&preset, w);
            });
        }
        v_flex()
            .size_full()
            .bg(rgba_to_hsla(active_surface_bg(SurfaceLevel::Canvas, cx)))
            .text_color(fg)
            .child(NorelTitlebar::new(self.title.clone()))
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .min_w(px(0.))
                    .min_h(px(0.))
                    .overflow_hidden()
                    .p(px(if self.padded { pad_md } else { 0. }))
                    .child(self.view.clone()),
            )
            .child(
                div().p(px(pad_sm)).child(
                    NorelButton::new("workspace-join")
                        .label("Return to workspace")
                        .on_click(|_, w, _| w.remove_window()),
                ),
            )
    }
}
impl NorelWorkspace {
    pub(super) fn spawn_open(&self, key: &str, cx: &mut App) -> Result<FloatingWindow> {
        let panel = self
            .0
            .panels
            .get(key)
            .ok_or_else(|| WorkspaceError::Unknown(key.into()))?;
        let title = PanelHandle::of(panel)
            .and_then(|h| h.panel().tab_name(cx))
            .unwrap_or_else(|| SharedString::from(key.to_owned()));
        let mut preset = active_design_preset(cx);
        let initial_backdrop = active_backdrop_status(cx).0;
        preset.style.resolved_backdrop = initial_backdrop;
        let initial_sync = (initial_backdrop, preset.style.mode);
        let mut options =
            frameless_window_options(title.clone(), &preset, size(px(800.), px(580.)), cx);
        options.window_min_size = Some(size(px(360.), px(260.)));
        let view = panel.view();
        let padded = PanelHandle::of(panel).is_none_or(|h| h.panel().inner_padding(cx));
        let owner = self.clone();
        let open_task = cx.open_window(options, move |w, cx| {
            let content = cx.new(|_| FloatingView {
                _owner: owner,
                title,
                view,
                padded,
                last_backdrop: initial_sync,
            });
            NorelRoot::wrap(content, w, cx)
        });
        let token = self.0.next_open_token.get().wrapping_add(1);
        self.0.next_open_token.set(token);
        let weak = Rc::downgrade(&self.0);
        let key_owned = key.to_owned();
        let task = cx.spawn(async move |cx| {
            let opened = open_task.await;
            cx.update(|cx| finish_open(&weak, &key_owned, token, opened, cx));
        });
        Ok(FloatingWindow::Pending(token, task))
    }
}

fn finish_open<E>(
    weak: &std::rc::Weak<super::Inner>,
    key: &str,
    token: u64,
    opened: std::result::Result<gpui_kit::WindowHandle<gpui_kit::base::Root>, E>,
    cx: &mut App,
) {
    let Some(inner) = weak.upgrade() else {
        if let Ok(handle) = opened {
            let _ = handle.update(cx, |_, win, _| win.remove_window());
        }
        return;
    };
    match opened {
        Ok(handle) => {
            let previous = {
                let mut windows = inner.windows.borrow_mut();
                if let Some((slot, _)) = windows.get_mut(key)
                    && matches!(slot, FloatingWindow::Pending(t, _) if *t == token)
                {
                    Some(std::mem::replace(slot, FloatingWindow::Open(handle.into())))
                } else {
                    None
                }
            };
            if previous.is_none() {
                let _ = handle.update(cx, |_, win, _| win.remove_window());
            }
        }
        Err(_) => {
            let removed = {
                let mut windows = inner.windows.borrow_mut();
                let matches = windows.get(key).is_some_and(
                    |(w, _)| matches!(w, FloatingWindow::Pending(t, _) if *t == token),
                );
                if matches { windows.remove(key) } else { None }
            };
            if let Some((_, origin)) = removed {
                let primary = inner.primary;
                let _ = primary.update(cx, |_, w, cx| {
                    if inner
                        .area
                        .read(cx)
                        .panel(inner.panels[key].panel_id(cx))
                        .is_none()
                    {
                        inner.insert(key, origin, w, cx);
                    }
                });
            }
        }
    }
}
pub(super) fn close(windows: Windows, cx: &mut App) {
    for (win, _) in windows.into_values() {
        win.close(cx);
    }
}
