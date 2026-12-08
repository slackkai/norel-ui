//! Studio-owned `NorelDialog` and `NorelSheet` launchers used by the Overlays page and CLI hooks.

use gpui_kit::component::{IconName, Placement, h_flex, v_flex};
use gpui_kit::{
    App, FontWeight, IntoElement as _, ParentElement as _, Styled as _, Window, div, px,
};
use norel_design::{SurfaceLevel, ToastLevel};
use norel_ui::{
    NorelBadge, NorelBadgeVariant, NorelButton, NorelDialog, NorelRoot, NorelSheet, NorelSurface,
    active_design_preset, norel_dialog_footer,
};

use crate::theme_ext::rgba_hsla;

const SHEET_CHANNELS: [(&str, &str); 8] = [
    ("Surface Hierarchy", "Canvas and card layers adapt live."),
    ("Typography Scale", "Headings and mono text track density."),
    ("Color Contrast", "HCT roles preserve legible contrast."),
    ("Border Language", "Hairlines, bevels, and bold ink align."),
    ("Motion Cadence", "Springs settle and honor reduced motion."),
    (
        "Focus Indicators",
        "Keyboard rings highlight controls cleanly.",
    ),
    ("Data Palette", "Chart series hues stay distinct per mode."),
    ("Keymap Chords", "Shortcut badges adapt per platform."),
];

/// Opens a managed Studio confirmation dialog via [`NorelDialog`].
pub fn open_studio_dialog(window: &mut Window, cx: &mut App) {
    let init = active_design_preset(cx);
    let subtitle = format!(
        "{} · {} · {}",
        init.display_name(),
        init.style.mode.label(),
        init.config.seed.label()
    );

    NorelDialog::new("Confirm Workspace Action")
        .subtitle(subtitle)
        .body(|_window, cx| {
            let preset = active_design_preset(cx);
            let c = &preset.style.colors;
            let meta = format!(
                "Border: {} · Surface: {}",
                preset.style.border_style.label(),
                preset.style.card_style.label()
            );
            let meta_row = h_flex()
                .w_full()
                .flex_wrap()
                .justify_between()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(c.on_surface_muted))
                        .child(meta),
                )
                .child(
                    NorelBadge::new(preset.display_name().to_string())
                        .small()
                        .variant(NorelBadgeVariant::Primary),
                );
            v_flex()
                .gap(px(10.0))
                .py(px(4.0))
                .child(
                    div()
                        .text_size(px(preset.style.typography.body_px))
                        .text_color(rgba_hsla(c.on_surface))
                        .child(
                            "Apply the active design language across every open workspace \
                             surface, overlay, and data view.",
                        ),
                )
                .child(
                    NorelSurface::new(SurfaceLevel::High)
                        .w_full()
                        .p(px(10.0))
                        .rounded(px(preset.style.radius.md))
                        .child(meta_row),
                )
        })
        .footer(|_window, _cx| {
            norel_dialog_footer([
                NorelButton::new("studio-dlg-cancel")
                    .outline()
                    .small()
                    .label("Cancel")
                    .on_click(|_, w, cx| NorelRoot::close_dialog(w, cx))
                    .into_any_element(),
                NorelButton::new("studio-dlg-confirm")
                    .primary()
                    .small()
                    .icon(IconName::Check)
                    .label("Confirm")
                    .on_click(|_, w, cx| {
                        NorelRoot::close_dialog(w, cx);
                        NorelRoot::push_toast(
                            ToastLevel::Success,
                            "Action Confirmed",
                            "Workspace dialog confirmation completed.",
                            w,
                            cx,
                        );
                    })
                    .into_any_element(),
            ])
        })
        .open(window, cx);
}

/// Opens a managed Studio drawer sheet via [`NorelSheet`] with adaptive edge chrome.
pub fn open_studio_sheet(placement: Placement, window: &mut Window, cx: &mut App) {
    let side_label = match placement {
        Placement::Left => "Left Sheet",
        Placement::Right => "Right Sheet",
        Placement::Top => "Top Sheet",
        Placement::Bottom => "Bottom Sheet",
    };

    NorelSheet::new(format!("Workspace {side_label}"))
        .placement(placement)
        .size(px(340.0))
        .body(|_window, cx| {
            let preset = active_design_preset(cx);
            let c = &preset.style.colors;
            let body_px = px(preset.style.typography.body_px);
            let cap_px = px(preset.style.typography.caption_px);
            let (fg, muted) = (rgba_hsla(c.on_surface), rgba_hsla(c.on_surface_muted));

            let cards = SHEET_CHANNELS
                .into_iter()
                .enumerate()
                .map(|(i, (title, desc))| {
                    let title_el = div()
                        .text_size(body_px)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(fg)
                        .child(title);
                    let badge = NorelBadge::new(format!("{:02}", i + 1)).small();
                    let hdr = h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .gap(px(8.0))
                        .child(title_el)
                        .child(badge);
                    let body = v_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .gap(px(3.0))
                        .child(hdr)
                        .child(div().text_size(cap_px).text_color(muted).child(desc));
                    NorelSurface::new(SurfaceLevel::Default)
                        .card()
                        .w_full()
                        .p(px(10.0))
                        .child(body)
                });
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(8.0))
                .py(px(6.0))
                .children(cards)
        })
        .footer(|_window, _cx| {
            norel_dialog_footer([NorelButton::new("studio-sheet-close")
                .primary()
                .small()
                .label("Done")
                .on_click(|_, w, cx| NorelRoot::close_sheet(w, cx))
                .into_any_element()])
        })
        .open(window, cx);
}
