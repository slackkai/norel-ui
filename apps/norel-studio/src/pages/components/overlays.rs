//! Components / Overlays & Feedback page with `NorelRoot` triggers and scroll-bleed stage.

use gpui_kit::component::button::{Button, ButtonVariant, ButtonVariants as _};
use gpui_kit::component::notification::NotificationType;
use gpui_kit::component::popover::Popover;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{IconName, Placement, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px, uniform_list,
};
use norel_design::{DesignPreset, SurfaceLevel};
use norel_ui::{NorelStableSlot, NorelSurface};

use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{
    button_radius, color_with_alpha, control_size, render_page_header, render_section_label,
    rgba_hsla,
};

/// Renders the `Components / Overlays & Feedback` page with real `NorelRoot` triggers.
pub fn render_overlays_and_feedback(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let spacing = &preset.style.spacing;
    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(spacing.xl))
        .child(render_page_header(
            "Overlays & Feedback",
            "Managed gpui_base::Root Dialog, scroll-guarded Sheet, Popover, and NotificationList.",
            preset,
        ))
        .child(render_overlay_triggers_card(
            preset,
            state,
            on_action.clone(),
        ))
        .child(render_notifications_card(preset, on_action))
        .child(render_scroll_bleed_stage(preset, state, mono_font))
}

fn render_demo_popover(preset: &DesignPreset) -> Popover {
    let colors = &preset.style.colors;
    let size = control_size(preset.style.density);
    let radius = button_radius(preset);
    let popover_fg = rgba_hsla(colors.on_surface);
    let popover_muted = rgba_hsla(colors.on_surface_muted);

    Popover::new("studio-overlays-popover")
        .trigger(
            Button::new("studio-popover-trigger")
                .outline()
                .with_size(size)
                .rounded(radius)
                .icon(IconName::Info)
                .label("Inspect Popover"),
        )
        .content(move |_, _, _| {
            v_flex()
                .w(px(236.0))
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(popover_fg)
                        .child("Managed Popover Surface"),
                )
                .child(
                    div().text_size(px(12.0)).text_color(popover_muted).child(
                        "Anchored via gpui-base Positioner and styled by Theme popover tokens.",
                    ),
                )
        })
}

fn render_overlay_triggers_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let size = control_size(preset.style.density);
    let radius = button_radius(preset);
    let h_dlg = on_action.clone();
    let h_sheet_r = on_action.clone();
    let h_sheet_l = on_action;

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label("Modal & Sheet Overlays", preset))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    v_flex()
                        .gap(px(12.0))
                        .min_w(px(0.0))
                        .child(
                            h_flex()
                                .w_full()
                                .flex_wrap()
                                .gap(px(8.0))
                                .items_center()
                                .child(
                                    Button::new("overlay-open-dialog")
                                        .primary()
                                        .with_size(size)
                                        .rounded(radius)
                                        .icon(IconName::Frame)
                                        .label("Open Dialog")
                                        .on_click(move |_, window, cx| {
                                            h_dlg(DemoAction::OpenStudioDialog, window, cx)
                                        }),
                                )
                                .child(
                                    Button::new("overlay-open-sheet-right")
                                        .secondary()
                                        .with_size(size)
                                        .rounded(radius)
                                        .icon(IconName::PanelRightOpen)
                                        .label("Open Right Sheet")
                                        .on_click(move |_, window, cx| {
                                            h_sheet_r(
                                                DemoAction::OpenStudioSheet(Placement::Right),
                                                window,
                                                cx,
                                            )
                                        }),
                                )
                                .child(
                                    Button::new("overlay-open-sheet-left")
                                        .outline()
                                        .with_size(size)
                                        .rounded(radius)
                                        .icon(IconName::PanelLeftOpen)
                                        .label("Open Left Sheet")
                                        .on_click(move |_, window, cx| {
                                            h_sheet_l(
                                                DemoAction::OpenStudioSheet(Placement::Left),
                                                window,
                                                cx,
                                            )
                                        }),
                                )
                                .child(render_demo_popover(preset)),
                        )
                        .child(
                            div()
                                .w_full()
                                .h(px(18.0))
                                .text_size(px(preset.style.typography.caption_px))
                                .text_color(rgba_hsla(colors.on_surface_muted))
                                .truncate()
                                .child(state.last_overlay_status.clone()),
                        ),
                ),
        )
}

fn render_notifications_card(preset: &DesignPreset, on_action: DemoActionHandler) -> Div {
    let size = control_size(preset.style.density);
    let radius = button_radius(preset);
    let specs = [
        (
            "notif-info",
            "Info Toast",
            NotificationType::Info,
            ButtonVariant::Default,
        ),
        (
            "notif-success",
            "Success Toast",
            NotificationType::Success,
            ButtonVariant::Success,
        ),
        (
            "notif-warning",
            "Warning Toast",
            NotificationType::Warning,
            ButtonVariant::Warning,
        ),
        (
            "notif-error",
            "Error Toast",
            NotificationType::Error,
            ButtonVariant::Danger,
        ),
    ];

    let mut row = h_flex().w_full().flex_wrap().gap(px(8.0)).items_center();
    for (id, label, kind, variant) in specs {
        let handler = on_action.clone();
        row = row.child(
            Button::new(id)
                .with_variant(variant)
                .with_size(size)
                .rounded(radius)
                .icon(IconName::Bell)
                .label(label)
                .on_click(move |_, window, cx| {
                    handler(DemoAction::PushNotification(kind), window, cx)
                }),
        );
    }

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label("Upstream NotificationList", preset))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(row),
        )
}

const OVERLAY_STAGE_ROW_COUNT: usize = 48;

fn render_scroll_bleed_stage(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
) -> Div {
    let colors = &preset.style.colors;
    let card_r = preset.style.radius.card;
    let inner_r = (card_r - 8.0).clamp(4.0, 12.0);
    let well_pad_y = if inner_r >= 10.0 { 8.0 } else { 4.0 };
    let row_height = px(preset.style.spacing.list_row_height);
    let mono_px = px(preset.style.typography.mono_px);
    let body_px = px(preset.style.typography.body_px);
    let muted_color = rgba_hsla(colors.on_surface_muted);
    let text_color = rgba_hsla(colors.on_surface);
    let divider_color = color_with_alpha(colors.outline_variant, 0.4);
    let row_mono_font = mono_font.clone();

    let rows = uniform_list(
        "overlay-scroll-bleed-list",
        OVERLAY_STAGE_ROW_COUNT,
        move |range, _, _| {
            range
                .map(|ix| {
                    let row_num = ix + 1;
                    let content = h_flex()
                        .flex_1()
                        .w_full()
                        .min_w(px(0.0))
                        .px(px(12.0))
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            NorelStableSlot::label(format!("ROW-{row_num:03}"), ["ROW-000"])
                                .start()
                                .text_size(mono_px)
                                .font_family(row_mono_font.clone())
                                .text_color(muted_color),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .text_size(body_px)
                                .text_color(text_color)
                                .truncate()
                                .child(
                                    "Scrollable underlay surface — stays stationary beneath Dialog and Sheet",
                                ),
                        );
                    let mut row = v_flex().w_full().h(row_height).min_w(px(0.0)).child(content);
                    if row_num < OVERLAY_STAGE_ROW_COUNT {
                        // Horizontally inset divider never touches the outer rounded well border.
                        row = row.child(div().mx(px(12.0)).h(px(1.0)).bg(divider_color));
                    }
                    row
                })
                .collect()
        },
    )
    .w_full()
    .h(px(210.0))
    .track_scroll(&state.overlay_scroll);

    let scroll_viewport = div()
        .relative()
        .w_full()
        .h(px(210.0))
        .min_w(px(0.0))
        .child(rows)
        .vertical_scrollbar(&state.overlay_scroll);

    // Structural inset framing: vertical well padding + horizontally inset dividers keep rows,
    // hairlines, and scrollbar cleanly clear of rounded corners on solid, gradient, or Mica
    // surfaces across both GPUI backends without fake opaque corner patches.
    let scroll_clip = div()
        .w_full()
        .min_w(px(0.0))
        .overflow_hidden()
        .child(scroll_viewport);
    let scroll_well = div()
        .w_full()
        .min_w(px(0.0))
        .py(px(well_pad_y))
        .rounded(px(inner_r))
        .bg(rgba_hsla(colors.surfaces.surface_container_low))
        .child(scroll_clip);

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label("Scroll-Bleed Occlusion Stage", preset))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(8.0))
                .child(scroll_well),
        )
}
