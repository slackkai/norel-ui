//! Upstream `NorelRoot` Sheet and Dialog builders for [`super::MiniWorkbench`].

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::DialogButtonProps;
use gpui_kit::component::{Placement, Sizable as _};
use gpui_kit::{App, ParentElement as _, Styled as _, Window, div, px};
use norel_design::pane::ToastLevel;
use norel_design::spec::SurfaceLevel;

use super::mini_workbench_data::{DiagnosticEntry, ScopeDemoMode};
use crate::root::NorelRoot;
use crate::surface::NorelSurface;
use crate::theme_bridge::{active_design_preset, density_control_size, rgba_to_hsla};

pub(super) fn open_workbench_sheet(
    selected: Option<DiagnosticEntry>,
    scope_mode: ScopeDemoMode,
    bg_scrolls: usize,
    window: &mut Window,
    cx: &mut App,
) {
    let title = match selected {
        Some(item) => format!("Diagnostic Inspector · #{:05}", item.seq),
        None => "Workbench Settings Sheet".to_string(),
    };
    let summary = selected
        .map(|item| {
            format!(
                "[{}] {} @ {} ({} ms) — {}",
                item.severity.tag(),
                item.module(),
                item.timestamp_string(),
                item.latency_ms,
                item.summary_string()
            )
        })
        .unwrap_or_else(|| "Inspect active stream telemetry and verify scroll isolation.".into());
    let scope_label = scope_mode.label();

    NorelRoot::open_sheet(Placement::Right, window, cx, move |sheet, window, cx| {
        let preset = active_design_preset(cx);
        let muted = rgba_to_hsla(preset.style.colors.on_surface_muted);
        let fg = rgba_to_hsla(preset.style.colors.on_surface);
        let scope = scope_mode.to_scope(preset.style.colors.primary);
        let sheet_w = (f32::from(window.viewport_size().width) - 72.0).clamp(280.0, 400.0);

        let lines = (1..=26).map(|step| {
            NorelSurface::new(SurfaceLevel::Low).p(px(10.0)).child(
                div().text_size(px(12.0)).text_color(fg).child(format!(
                    "Trace frame #{step:02} · Scroll inside this Sheet or over the backdrop scrim"
                )),
            )
        });

        sheet
            .size(px(sheet_w))
            .title(title.clone())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .pb(px(16.0))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(muted)
                            .child(summary.clone()),
                    )
                    .child(
                        NorelSurface::new(SurfaceLevel::Default)
                            .card()
                            .scope(scope)
                            .p(px(10.0))
                            .child(div().text_size(px(12.0)).text_color(fg).child(format!(
                                "Local NorelScope: {scope_label} ({}) · Bg scrolls: {bg_scrolls}",
                                preset.style.surface_policy.label()
                            ))),
                    )
                    .child(
                        NorelSurface::new(SurfaceLevel::High)
                            .card()
                            .p(px(10.0))
                            .child(
                                div().text_size(px(12.0)).text_color(fg).child(
                                    "Scroll-Bleed Guard active: wheel input over the scrim or overscrolled sheet body will NOT scroll the 10,000-row VirtualList behind this Sheet.",
                                ),
                            ),
                    )
                    .children(lines),
            )
            .footer(
                div()
                    .flex()
                    .justify_end()
                    .w_full()
                    .gap(px(8.0))
                    .child(
                        Button::new("wb-sheet-notify")
                            .outline()
                            .label("Emit Toast")
                            .on_click(|_, window, cx| {
                                NorelRoot::push_toast(
                                    ToastLevel::Info,
                                    "Sheet Telemetry",
                                    "Notification dispatched while Sheet remained isolated.",
                                    window,
                                    cx,
                                );
                            }),
                    )
                    .child(
                        Button::new("wb-sheet-close")
                            .primary()
                            .label("Done")
                            .on_click(|_, window, cx| {
                                NorelRoot::close_sheet(window, cx);
                            }),
                    ),
            )
    });
}

pub(super) fn open_workbench_dialog(
    selected: Option<DiagnosticEntry>,
    window: &mut Window,
    cx: &mut App,
) {
    let summary = selected
        .map(|item| {
            format!(
                "Event #{:05} ({}) — {}",
                item.seq,
                item.module(),
                item.summary_string()
            )
        })
        .unwrap_or_else(|| "Create a new diagnostic triage task in the active workspace.".into());

    NorelRoot::open_dialog(window, cx, move |dialog, _, cx| {
        let preset = active_design_preset(cx);
        let muted = rgba_to_hsla(preset.style.colors.on_surface_muted);
        let fg = rgba_to_hsla(preset.style.colors.on_surface);
        let ctrl_size = density_control_size(preset.style.density);

        dialog
            .title("Create Diagnostic Task")
            .button_props(
                DialogButtonProps::default()
                    .ok_text("Dispatch Task")
                    .cancel_text("Cancel")
                    .show_cancel(true)
                    .on_ok(|_, window, cx| {
                        dispatch_task_toast(window, cx);
                        true
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(fg)
                            .child(summary.clone()),
                    )
                    .child(
                        div().text_size(px(12.0)).text_color(muted).child(
                            "Hosted by upstream gpui-component Dialog with Presence motion, FocusTrap, and scroll/click occlusion.",
                        ),
                    ),
            )
            .footer(
                div()
                    .flex()
                    .justify_end()
                    .w_full()
                    .gap(px(8.0))
                    .child(
                        Button::new("wb-dialog-cancel")
                            .with_size(ctrl_size)
                            .outline()
                            .label("Cancel")
                            .on_click(|_, window, cx| {
                                NorelRoot::close_dialog(window, cx);
                            }),
                    )
                    .child(
                        Button::new("wb-dialog-dispatch")
                            .with_size(ctrl_size)
                            .primary()
                            .label("Dispatch Task")
                            .on_click(|_, window, cx| {
                                dispatch_task_toast(window, cx);
                                NorelRoot::close_dialog(window, cx);
                            }),
                    ),
            )
    });
}

fn dispatch_task_toast(window: &mut Window, cx: &mut App) {
    NorelRoot::push_toast(
        ToastLevel::Success,
        "Task Dispatched",
        "Diagnostic triage task queued via NorelRoot NotificationList.",
        window,
        cx,
    );
}
