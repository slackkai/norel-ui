//! Components / Overlays & Feedback page showcasing six-language `NorelDialog`, `NorelSheet`,
//! `NorelPopover`, `NorelDropdownMenu`, `NorelTooltip`, toast notifications, and `NorelCallout`.

use gpui_kit::component::notification::NotificationType;
use gpui_kit::component::{IconName, Placement, h_flex, v_flex};
use gpui_kit::{
    Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _, px,
    uniform_list,
};
use norel_design::{DesignPreset, SurfaceLevel, ToastLevel};
use norel_ui::{
    NorelBadge, NorelBadgeVariant, NorelButton, NorelButtonVariant, NorelDropdownMenu,
    NorelMenuItem, NorelPopover, NorelRoot, NorelStableSlot, NorelSurface, NorelTooltip,
    OpenCommandPalette, ScrollbarVisibility, norel_slim_scrollbar,
};

use super::overlays_kit::{render_callouts_card, render_dividers_card, render_hover_card_section};
use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{color_with_alpha, render_page_header, render_section_label, rgba_hsla};

/// Renders the `Components / Overlays & Feedback` page with six-language overlay wrappers.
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
            "Adaptive modal dialogs, edge drawers, anchored popovers, dropdown menus, tooltips, toast notifications, and callout banners.",
            preset,
        ))
        .child(render_callouts_card(preset, state, on_action.clone()))
        .child(render_dividers_card(preset))
        .child(render_overlay_triggers_card(preset, state, on_action.clone()))
        .child(render_hover_card_section(preset))
        .child(render_notifications_card(preset, on_action))
        .child(render_scroll_bleed_stage(preset, state, mono_font))
}

fn render_demo_popover(preset: &DesignPreset) -> NorelPopover {
    let colors = &preset.style.colors;
    let fg = rgba_hsla(colors.on_surface);
    let muted = rgba_hsla(colors.on_surface_muted);
    let name: SharedString = preset.display_name().to_string().into();

    NorelPopover::new("studio-overlays-popover")
        .trigger(
            NorelButton::new("studio-popover-trigger")
                .outline()
                .icon(IconName::Info)
                .label("Inspect Popover"),
        )
        .content(move |_, _, _| {
            v_flex()
                .w(px(236.0))
                .gap(px(6.0))
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child("Anchored Popover"),
                        )
                        .child(
                            NorelBadge::new(name.clone())
                                .small()
                                .variant(NorelBadgeVariant::Primary),
                        ),
                )
                .child(div().text_size(px(12.0)).text_color(muted).child(
                    "Surface chrome, borders, and elevation morph live with the active language.",
                ))
        })
}

fn render_demo_dropdown_menu(
    state: &StudioDemoState,
    on_action: DemoActionHandler,
) -> NorelDropdownMenu {
    let show_callout = !state.overlays_callout_dismissed;
    let (h_callout, h_dialog) = (on_action.clone(), on_action.clone());
    let (h_sheet, h_danger) = (on_action.clone(), on_action);

    NorelDropdownMenu::new("studio-overlays-dropdown-menu")
        .trigger(
            NorelButton::new("studio-overlays-menu-btn")
                .outline()
                .icon(IconName::Menu)
                .trailing_icon(IconName::ChevronDown)
                .label("Overlay Menu"),
        )
        .items([
            NorelMenuItem::section("Workspace Overlays"),
            NorelMenuItem::action("Show Callout Banner")
                .checked(show_callout)
                .shortcut("Ctrl+B")
                .on_click(move |w, cx| {
                    h_callout(DemoAction::SetOverlaysCalloutDismissed(show_callout), w, cx)
                }),
            NorelMenuItem::action("Open Modal Dialog")
                .icon(IconName::Frame)
                .shortcut("Ctrl+D")
                .on_click(move |w, cx| h_dialog(DemoAction::OpenStudioDialog, w, cx)),
            NorelMenuItem::action("Open Right Sheet")
                .icon(IconName::PanelRightOpen)
                .shortcut("Ctrl+Shift+R")
                .on_click(move |w, cx| {
                    h_sheet(DemoAction::OpenStudioSheet(Placement::Right), w, cx)
                }),
            NorelMenuItem::separator(),
            NorelMenuItem::section("Destructive"),
            NorelMenuItem::action("Dismiss Active Banner")
                .icon(IconName::CircleX)
                .danger(true)
                .shortcut("Shift+Del")
                .on_click(move |w, cx| {
                    h_danger(DemoAction::SetOverlaysCalloutDismissed(true), w, cx);
                    NorelRoot::push_toast(
                        ToastLevel::Warning,
                        "Banner Dismissed",
                        "Dismissible callout banner hidden via dropdown menu.",
                        w,
                        cx,
                    );
                }),
        ])
}

fn render_demo_tooltip_trigger(on_action: DemoActionHandler) -> impl IntoElement {
    div()
        .id("studio-overlays-tooltip-trigger")
        .tooltip(|window, cx| {
            NorelTooltip::new("Adaptive tooltip styled in the active design language")
                .action(&OpenCommandPalette, None)
                .build(window, cx)
        })
        .child(
            NorelButton::new("studio-overlays-tooltip-btn")
                .ghost()
                .icon(IconName::Eye)
                .label("Hover Tooltip")
                .on_click(move |_, w, cx| {
                    on_action(DemoAction::PushNotification(NotificationType::Info), w, cx)
                }),
        )
}

fn render_overlay_triggers_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let (h_dlg, h_sr, h_sl) = (on_action.clone(), on_action.clone(), on_action.clone());
    let (h_menu, h_tip) = (on_action.clone(), on_action);

    let triggers = h_flex()
        .w_full()
        .flex_wrap()
        .gap(px(8.0))
        .items_center()
        .child(
            NorelButton::new("overlay-open-dialog")
                .primary()
                .icon(IconName::Frame)
                .label("Open Dialog")
                .on_click(move |_, w, cx| h_dlg(DemoAction::OpenStudioDialog, w, cx)),
        )
        .child(
            NorelButton::new("overlay-open-sheet-right")
                .secondary()
                .icon(IconName::PanelRightOpen)
                .label("Open Right Sheet")
                .on_click(move |_, w, cx| {
                    h_sr(DemoAction::OpenStudioSheet(Placement::Right), w, cx)
                }),
        )
        .child(
            NorelButton::new("overlay-open-sheet-left")
                .outline()
                .icon(IconName::PanelLeftOpen)
                .label("Open Left Sheet")
                .on_click(move |_, w, cx| {
                    h_sl(DemoAction::OpenStudioSheet(Placement::Left), w, cx)
                }),
        )
        .child(render_demo_popover(preset))
        .child(render_demo_dropdown_menu(state, h_menu))
        .child(render_demo_tooltip_trigger(h_tip));

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label(
            "Dialogs, Sheets, Popovers, Menus & Tooltips",
            preset,
        ))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    v_flex().gap(px(12.0)).min_w(px(0.0)).child(triggers).child(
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
    let specs = [
        (
            "notif-info",
            "Info Toast",
            NotificationType::Info,
            NorelButtonVariant::Secondary,
        ),
        (
            "notif-success",
            "Success Toast",
            NotificationType::Success,
            NorelButtonVariant::Success,
        ),
        (
            "notif-warning",
            "Warning Toast",
            NotificationType::Warning,
            NorelButtonVariant::Warning,
        ),
        (
            "notif-error",
            "Error Toast",
            NotificationType::Error,
            NorelButtonVariant::Danger,
        ),
    ];

    let row = h_flex()
        .w_full()
        .flex_wrap()
        .gap(px(8.0))
        .items_center()
        .children(specs.into_iter().map(|(id, label, kind, variant)| {
            let handler = on_action.clone();
            NorelButton::new(id)
                .variant(variant)
                .icon(IconName::Bell)
                .label(label)
                .on_click(move |_, w, cx| handler(DemoAction::PushNotification(kind), w, cx))
        }));

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label("Toast Notifications", preset))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(row),
        )
}

const OVERLAY_STAGE_ROW_COUNT: usize = 48;

fn render_scroll_bleed_rows(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
) -> impl IntoElement {
    let colors = &preset.style.colors;
    let row_h = px(preset.style.spacing.list_row_height);
    let mono_px = px(preset.style.typography.mono_px);
    let body_px = px(preset.style.typography.body_px);
    let (muted, fg) = (
        rgba_hsla(colors.on_surface_muted),
        rgba_hsla(colors.on_surface),
    );
    let divider = color_with_alpha(colors.outline_variant, 0.4);
    let row_mono = mono_font.clone();

    uniform_list(
        "overlay-scroll-bleed-list",
        OVERLAY_STAGE_ROW_COUNT,
        move |range, _, _| {
            range
                .map(|ix| {
                    let n = ix + 1;
                    let content = h_flex()
                        .flex_1()
                        .w_full()
                        .min_w(px(0.0))
                        .px(px(12.0))
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            NorelStableSlot::label(format!("ROW-{n:03}"), ["ROW-000"])
                                .start()
                                .text_size(mono_px)
                                .font_family(row_mono.clone())
                                .text_color(muted),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .text_size(body_px)
                                .text_color(fg)
                                .truncate()
                                .child("Scrollable workspace feed — stays anchored beneath active modals and drawers"),
                        );
                    let mut row = v_flex().w_full().h(row_h).min_w(px(0.0)).child(content);
                    if n < OVERLAY_STAGE_ROW_COUNT {
                        row = row.child(div().mx(px(12.0)).h(px(1.0)).bg(divider));
                    }
                    row
                })
                .collect()
        },
    )
    .w_full()
    .h(px(210.0))
    .track_scroll(&state.overlay_scroll)
}

fn render_scroll_bleed_stage(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
) -> Div {
    let colors = &preset.style.colors;
    let inner_r = (preset.style.radius.card - 8.0).clamp(4.0, 12.0);
    let well_pad_y = if inner_r >= 10.0 { 8.0 } else { 4.0 };
    let rows = render_scroll_bleed_rows(preset, state, mono_font);
    let slim_sb = norel_slim_scrollbar(
        &state.overlay_scroll,
        ScrollbarVisibility::Auto,
        &preset.style,
    );
    let scroll_clip = div().w_full().min_w(px(0.0)).overflow_hidden().child(
        div()
            .relative()
            .w_full()
            .h(px(210.0))
            .min_w(px(0.0))
            .child(rows)
            .when_some(slim_sb, |this, sb| {
                this.child(
                    div().absolute().inset_0().child(
                        sb.id("overlay-scroll-bleed-scrollbar")
                            .viewport_from_layout(),
                    ),
                )
            }),
    );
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
        .child(render_section_label("Scrollable Underlay Stage", preset))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(8.0))
                .child(scroll_well),
        )
}
