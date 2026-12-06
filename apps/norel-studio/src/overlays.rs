//! Studio-owned `NorelRoot` Dialog and Sheet builders used by the Overlays page and CLI hooks.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{IconName, Placement, Sizable as _, h_flex, v_flex};
use gpui_kit::{App, FontWeight, ParentElement as _, Styled as _, Window, div, px};
use norel_ui::{NorelRoot, active_design_preset};

use crate::theme_ext::{button_radius, rgba_hsla};

/// Opens a managed Studio confirmation dialog via [`NorelRoot::open_dialog`].
pub fn open_studio_dialog(window: &mut Window, cx: &mut App) {
    let preset = active_design_preset(cx);
    let colors = preset.style.colors;
    let body_px = preset.style.typography.body_px;
    let caption_px = preset.style.typography.caption_px;
    let btn_rad = button_radius(&preset);
    let preset_name = preset.id.label();
    let mode_name = preset.style.mode.label();
    let seed_name = preset.config.seed.label();

    NorelRoot::open_dialog(window, cx, move |dialog, _window, _cx| {
        dialog
            .title("NorelRoot Managed Dialog")
            .child(
                v_flex()
                    .gap(px(10.0))
                    .py(px(6.0))
                    .child(
                        div()
                            .text_size(px(body_px))
                            .text_color(rgba_hsla(colors.on_surface))
                            .child(format!(
                                "Active language: {preset_name} · {mode_name} · {seed_name}."
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(caption_px))
                            .text_color(rgba_hsla(colors.on_surface_muted))
                            .child(
                                "Hosted by gpui_base::Root with FocusTrap, Presence motion, \
                                 backdrop occlusion, and scroll bleed-through protection.",
                            ),
                    ),
            )
            .footer(
                h_flex()
                    .w_full()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("studio-dlg-cancel")
                            .outline()
                            .small()
                            .rounded(btn_rad)
                            .label("Cancel")
                            .on_click(|_, window, cx| {
                                NorelRoot::close_dialog(window, cx);
                            }),
                    )
                    .child(
                        Button::new("studio-dlg-confirm")
                            .primary()
                            .small()
                            .rounded(btn_rad)
                            .icon(IconName::Check)
                            .label("Confirm")
                            .on_click(|_, window, cx| {
                                NorelRoot::close_dialog(window, cx);
                                NorelRoot::push_notification(
                                    Notification::success("Confirmed Studio dialog action.")
                                        .title("Dialog Confirmed"),
                                    window,
                                    cx,
                                );
                            }),
                    ),
            )
    });
}

/// Opens a managed Studio drawer sheet via [`NorelRoot::open_sheet`] with scroll-bleed guard.
pub fn open_studio_sheet(placement: Placement, window: &mut Window, cx: &mut App) {
    let preset = active_design_preset(cx);
    let colors = preset.style.colors;
    let body_px = preset.style.typography.body_px;
    let caption_px = preset.style.typography.caption_px;
    let btn_rad = button_radius(&preset);
    let side_label = match placement {
        Placement::Left => "Left Sheet",
        Placement::Right => "Right Sheet",
        Placement::Top => "Top Sheet",
        Placement::Bottom => "Bottom Sheet",
    };

    NorelRoot::open_sheet(placement, window, cx, move |sheet, _window, _cx| {
        let mut items = v_flex().gap(px(8.0)).py(px(6.0));
        for idx in 1..=12usize {
            items = items.child(
                div()
                    .w_full()
                    .p(px(10.0))
                    .rounded(px(preset.style.radius.md))
                    .bg(rgba_hsla(colors.surfaces.surface_container_high))
                    .child(
                        v_flex()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(px(body_px))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgba_hsla(colors.on_surface))
                                    .child(format!("Configuration Channel {idx:02}")),
                            )
                            .child(
                                div()
                                    .text_size(px(caption_px))
                                    .text_color(rgba_hsla(colors.on_surface_muted))
                                    .child("Wheel events inside or beside this sheet never bleed to the underlay."),
                            ),
                    ),
            );
        }

        sheet
            .size(px(340.0))
            .title(format!("NorelRoot {side_label}"))
            .child(items)
            .footer(
                h_flex().w_full().justify_end().gap(px(8.0)).child(
                    Button::new("studio-sheet-close")
                        .primary()
                        .small()
                        .rounded(btn_rad)
                        .label("Done")
                        .on_click(|_, window, cx| {
                            NorelRoot::close_sheet(window, cx);
                        }),
                ),
            )
    });
}
