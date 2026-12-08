//! Interactive `NorelTabs` (all 5 `TabStyle`s), `NorelBreadcrumb`, `NorelToolbar`, and
//! `NorelStatusBar` showcase cards for `Components / Navigation & Tabs`.

use gpui_kit::component::{IconName, h_flex, v_flex};
use gpui_kit::{Div, FontWeight, ParentElement as _, SharedString, Styled as _, div, px};
use norel_design::{DesignPreset, SurfaceLevel};
use norel_ui::{
    NorelBadge, NorelBreadcrumb, NorelBreadcrumbItem, NorelButton, NorelDivider, NorelStableSlot,
    NorelStatusBar, NorelSurface, NorelTabItem, NorelTabs, NorelToolbar, TabStyle,
};

use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{render_section_label, rgba_hsla};

/// Renders all five [`TabStyle`] variants of [`NorelTabs`] with icons, badges, and live selection.
pub(super) fn render_norel_tabs_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let mut rows = v_flex().w_full().min_w(px(0.0)).gap(px(14.0));

    for (slot_idx, tab_style) in TabStyle::ALL.into_iter().enumerate() {
        let active_id = state.nav_norel_tabs[slot_idx].clone();
        rows = rows.child(render_tab_style_row(
            slot_idx,
            tab_style,
            active_id,
            preset,
            mono_font,
            on_action.clone(),
        ));
    }

    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .justify_between()
                .items_center()
                .gap(px(8.0))
                .child(render_section_label("NorelTabs (All 5 TabStyles)", preset))
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(format!("Auto -> {}", preset.style.card_style.label())),
                ),
        )
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(rows),
        )
}

fn tab_items_for_style(style: TabStyle) -> Vec<NorelTabItem> {
    match style {
        TabStyle::Auto => vec![
            NorelTabItem::new("overview", "Overview").icon(IconName::LayoutDashboard),
            NorelTabItem::new("tokens", "Tokens")
                .icon(IconName::Palette)
                .badge("6"),
            NorelTabItem::new("motion", "Motion").icon(IconName::Play),
            NorelTabItem::new("locked", "Locked").disabled(true),
        ],
        TabStyle::Underline => vec![
            NorelTabItem::new("design", "Design").icon(IconName::Palette),
            NorelTabItem::new("components", "Components")
                .icon(IconName::Frame)
                .badge("24"),
            NorelTabItem::new("patterns", "Patterns")
                .icon(IconName::LayoutDashboard)
                .badge("5"),
        ],
        TabStyle::Pill => vec![
            NorelTabItem::new("all", "All").badge("18"),
            NorelTabItem::new("active", "Active")
                .icon(IconName::CircleCheck)
                .badge("12"),
            NorelTabItem::new("archived", "Archived").badge("6"),
        ],
        TabStyle::Segmented => vec![
            NorelTabItem::new("code", "Code").icon(IconName::SquareTerminal),
            NorelTabItem::new("preview", "Preview").icon(IconName::Eye),
            NorelTabItem::new("inspect", "Inspect").icon(IconName::Settings2),
        ],
        TabStyle::Editorial => vec![
            NorelTabItem::new("essay", "Essay").icon(IconName::BookOpen),
            NorelTabItem::new("notes", "Margin Notes").badge("4"),
            NorelTabItem::new("colophon", "Colophon"),
        ],
    }
}

fn render_tab_style_row(
    slot_idx: usize,
    tab_style: TabStyle,
    active_id: SharedString,
    preset: &DesignPreset,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let items = tab_items_for_style(tab_style);
    let label_text = if tab_style == TabStyle::Auto {
        "Auto (Follows Active Language)"
    } else {
        tab_style.label()
    };

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(6.0))
        .child(
            h_flex()
                .w_full()
                .min_w(px(0.0))
                .flex_wrap()
                .justify_between()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba_hsla(colors.on_surface))
                        .child(label_text),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.primary))
                        .child(format!("active: {active_id}")),
                ),
        )
        .child(
            NorelTabs::new(("nav-norel-tabs", slot_idx), items, active_id)
                .tab_style(tab_style)
                .on_select(move |id, window, cx| {
                    on_action(DemoAction::SetNavNorelTab(slot_idx, id.clone()), window, cx)
                }),
        )
}

/// Renders interactive [`NorelBreadcrumb`], [`NorelToolbar`], and [`NorelStatusBar`] examples.
pub(super) fn render_breadcrumb_and_bars_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    v_flex()
        .gap(px(10.0))
        .min_w(px(0.0))
        .child(render_section_label(
            "NorelBreadcrumb, NorelToolbar & NorelStatusBar",
            preset,
        ))
        .child(
            NorelSurface::new(SurfaceLevel::Default)
                .card()
                .w_full()
                .p(px(14.0))
                .child(
                    v_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .gap(px(12.0))
                        .child(render_breadcrumb_section(
                            preset,
                            state.nav_breadcrumb_depth,
                            mono_font,
                            on_action.clone(),
                        ))
                        .child(NorelDivider::horizontal())
                        .child(render_toolbar_section(preset, on_action))
                        .child(render_status_bar_section(preset, mono_font)),
                ),
        )
}

fn render_breadcrumb_section(
    preset: &DesignPreset,
    depth: usize,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let clamped = depth.clamp(1, 4);
    let all_crumbs = [
        NorelBreadcrumbItem::new("1", "Workspace").icon(IconName::Folder),
        NorelBreadcrumbItem::new("2", "Design System"),
        NorelBreadcrumbItem::new("3", "Navigation Kit"),
        NorelBreadcrumbItem::new("4", "Active Surface"),
    ];
    let visible_crumbs: Vec<NorelBreadcrumbItem> = all_crumbs.into_iter().take(clamped).collect();
    let select_handler = on_action.clone();

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(6.0))
        .child(
            h_flex()
                .w_full()
                .min_w(px(0.0))
                .flex_wrap()
                .justify_between()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba_hsla(colors.on_surface))
                        .child("Interactive NorelBreadcrumb (click any ancestor to jump)"),
                )
                .child(
                    h_flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            NorelStableSlot::label(
                                format!("Depth {clamped}/4"),
                                ["Depth 1/4", "Depth 4/4"],
                            )
                            .end()
                            .text_size(px(11.0))
                            .font_family(mono_font.clone())
                            .text_color(rgba_hsla(colors.on_surface_muted)),
                        )
                        .child(
                            NorelButton::new("nav-breadcrumb-reset")
                                .outline()
                                .xsmall()
                                .disabled(clamped == 4)
                                .icon(IconName::RefreshCw)
                                .label("Reset Path")
                                .on_click(move |_, window, cx| {
                                    on_action(DemoAction::SetNavBreadcrumbDepth(4), window, cx)
                                }),
                        ),
                ),
        )
        .child(
            NorelBreadcrumb::new("nav-kit-breadcrumb", visible_crumbs).on_select(
                move |id, window, cx| {
                    let next_depth = match id.as_ref() {
                        "1" => 1,
                        "2" => 2,
                        "3" => 3,
                        _ => 4,
                    };
                    select_handler(DemoAction::SetNavBreadcrumbDepth(next_depth), window, cx);
                },
            ),
        )
}

fn render_toolbar_section(preset: &DesignPreset, on_action: DemoActionHandler) -> Div {
    let colors = &preset.style.colors;
    let h_new = on_action.clone();
    let h_filter = on_action.clone();

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(6.0))
        .child(
            div()
                .text_size(px(preset.style.typography.caption_px))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_hsla(colors.on_surface))
                .child("NorelToolbar (Adaptive Action Bar)"),
        )
        .child(
            NorelToolbar::new()
                .leading(
                    NorelButton::new("nav-toolbar-new")
                        .primary()
                        .small()
                        .icon(IconName::Plus)
                        .label("New View")
                        .on_click(move |_, window, cx| {
                            h_new(
                                DemoAction::ControlTriggered("NorelToolbar: New View".into()),
                                window,
                                cx,
                            )
                        }),
                )
                .leading(
                    NorelButton::new("nav-toolbar-filter")
                        .outline()
                        .small()
                        .icon(IconName::Search)
                        .label("Filter")
                        .on_click(move |_, window, cx| {
                            h_filter(
                                DemoAction::ControlTriggered("NorelToolbar: Filter".into()),
                                window,
                                cx,
                            )
                        }),
                )
                .center(NorelBadge::new(preset.style.card_style.label()).primary())
                .trailing(
                    NorelButton::new("nav-toolbar-settings")
                        .ghost()
                        .small()
                        .icon(IconName::Settings)
                        .label("Layout")
                        .on_click(move |_, window, cx| {
                            on_action(
                                DemoAction::ControlTriggered("NorelToolbar: Layout".into()),
                                window,
                                cx,
                            )
                        }),
                ),
        )
}

fn render_status_bar_section(preset: &DesignPreset, mono_font: &SharedString) -> Div {
    let colors = &preset.style.colors;
    let caption_px = px(preset.style.typography.caption_px);

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(6.0))
        .child(
            div()
                .text_size(caption_px)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_hsla(colors.on_surface))
                .child("NorelStatusBar (Compact Footer Strip)"),
        )
        .child(
            NorelStatusBar::new()
                .leading(NorelBadge::new("Ready").success().small().dot(true))
                .leading(
                    div()
                        .text_size(px(11.0))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(format!(
                            "{} · {}",
                            preset.id.label(),
                            preset.interaction.nav_style.label()
                        )),
                )
                .trailing(
                    div()
                        .text_size(px(11.0))
                        .font_family(mono_font.clone())
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child(format!("{} Density · UTF-8", preset.style.density.label())),
                )
                .trailing(NorelBadge::new("WCAG AAA").outline().small()),
        )
}
