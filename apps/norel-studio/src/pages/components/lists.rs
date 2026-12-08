//! Components / Lists & Data Views page showcasing six-language `NorelSelect`, `NorelCombobox`,
//! `NorelInputFrame`, `NorelDropdownMenu`, `NorelTableFrame` (`DataTable`), `NorelTreeFrame`
//! (`Tree`), `NorelChartCard` (`AreaChart` / `BarChart` / `CandlestickChart`), `NorelSwitch`,
//! `NorelTooltip`, `NorelBadge`, `NorelChip`, `NorelProgress`, `NorelAvatar`, `NorelListRow`,
//! `NorelSkeleton`, `NorelEmptyState`, `NorelKbd`, and virtualized rows.

use gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    Div, Entity, InteractiveElement as _, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use norel_design::{DesignPreset, SurfaceLevel};
use norel_ui::upstream::DiffState;
use norel_ui::{
    NorelButton, NorelButtonVariant, NorelDivider, NorelDropdownMenu, NorelInputFrame,
    NorelMenuItem, NorelProgress, NorelProgressTone, NorelSelect, NorelSurface, NorelSwitch,
    NorelTooltip, OpenCommandPalette,
};

use super::lists_cards::{render_kbd_and_empty_row, render_skeleton_card};
use super::lists_charts::render_charts_section;
use super::lists_desktop::render_lists_desktop_section;
use super::lists_kit::{render_avatars_and_list_rows_card, render_badges_and_chips_card};
use super::lists_superset::render_superset_data_and_tree_section;
use super::lists_table::LiveStructuredDataList;
use crate::pages::{DemoAction, DemoActionHandler, ListsEntities, StudioDemoState};
use crate::theme_ext::{control_size, render_page_header, render_section_label, rgba_hsla};

/// Renders the `Components / Lists & Data Views` page.
pub fn render_lists_and_data(
    preset: &DesignPreset,
    state: &StudioDemoState,
    entities: &ListsEntities,
    diff: &Entity<DiffState>,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let spacing = &preset.style.spacing;
    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(spacing.xl))
        .child(render_page_header(
            "Lists & Data Views",
            "Adaptive pickers, sortable data tables, expandable trees, pagination, code diffs, accordions, HCT data charts, virtualized rows, and keycaps.",
            preset,
        ))
        .child(render_superset_data_and_tree_section(
            preset, entities, mono_font,
        ))
        .child(render_lists_desktop_section(
            preset,
            state,
            diff,
            mono_font,
            on_action.clone(),
        ))
        .child(NorelDivider::horizontal().label("HCT Data Visualization"))
        .child(render_charts_section(preset))
        .child(NorelDivider::horizontal().label("Filterable Dataset & Virtualized Rows"))
        .child(render_data_toolbar_and_list(
            preset,
            state,
            entities,
            mono_font,
            on_action.clone(),
        ))
        .child(NorelDivider::horizontal().label("Badges, Chips, Avatars & List Rows"))
        .child(render_badges_and_chips_card(
            preset,
            state,
            on_action.clone(),
        ))
        .child(render_avatars_and_list_rows_card(
            preset,
            state,
            mono_font,
            on_action.clone(),
        ))
        .child(NorelDivider::horizontal().label("Progress, Placeholders & Keycaps"))
        .child(render_progress_and_skeleton_row(
            preset,
            state,
            mono_font,
            on_action.clone(),
        ))
        .child(render_kbd_and_empty_row(preset, state, mono_font, on_action))
}

fn render_data_toolbar_and_list(
    preset: &DesignPreset,
    state: &StudioDemoState,
    entities: &ListsEntities,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let size = control_size(preset.style.density);
    let h_empty = on_action.clone();

    let toolbar = h_flex()
        .w_full()
        .min_w(px(0.0))
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .child(
            div().w(px(192.0)).max_w_full().flex_shrink_0().child(
                NorelSelect::new(&entities.category_select)
                    .with_size(size)
                    .cleanable(true)
                    .highlight_matches(true)
                    .placeholder("All Categories")
                    .search_placeholder("Search category..."),
            ),
        )
        .child(
            div().flex_1().min_w(px(160.0)).child(
                NorelInputFrame::new(&entities.filter_input)
                    .with_size(size)
                    .prefix(
                        Icon::new(IconName::Search)
                            .small()
                            .text_color(rgba_hsla(colors.on_surface_muted)),
                    )
                    .cleanable(true),
            ),
        )
        .child(render_quick_actions_dropdown(
            state.lists_empty_demo,
            on_action.clone(),
        ))
        .child(
            NorelSwitch::new("lists-empty-preview-toggle")
                .checked(state.lists_empty_demo)
                .label("Empty")
                .on_change(move |v, _, window, cx| {
                    h_empty(DemoAction::ToggleListsEmptyDemo(v), window, cx)
                }),
        )
        .child(render_context_hint_chip(preset));

    let table = LiveStructuredDataList {
        preset: preset.clone(),
        entities: entities.clone(),
        sort_column: state.lists_sort_column,
        sort_ascending: state.lists_sort_ascending,
        force_empty: state.lists_empty_demo,
        last_action: state.lists_last_action.clone(),
        scroll: state.lists_scroll.clone(),
        mono_font: mono_font.clone(),
        on_action,
    };

    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(10.0))
        .child(render_section_label(
            "Searchable Select, Filter & Virtualized Sortable Data List",
            preset,
        ))
        .child(toolbar)
        .child(table)
}

fn render_quick_actions_dropdown(
    empty_demo: bool,
    on_action: DemoActionHandler,
) -> impl gpui_kit::IntoElement {
    let h_sync = on_action.clone();
    let h_toggle = on_action.clone();
    let h_copy = on_action.clone();
    let h_sort = on_action;

    NorelDropdownMenu::new("lists-quick-actions-menu")
        .trigger(
            NorelButton::new("lists-quick-actions-btn")
                .outline()
                .icon(IconName::Menu)
                .trailing_icon(IconName::ChevronDown)
                .label("Actions"),
        )
        .items([
            NorelMenuItem::section("Dataset Quick Actions"),
            NorelMenuItem::action("Mark Sync 100%")
                .icon(IconName::CircleCheck)
                .shortcut("Ctrl+1")
                .on_click(move |window, cx| {
                    h_sync(DemoAction::SetListsProgress(100.0), window, cx)
                }),
            NorelMenuItem::action("Preview Empty State")
                .icon(IconName::Inbox)
                .checked(empty_demo)
                .on_click(move |window, cx| {
                    h_toggle(DemoAction::ToggleListsEmptyDemo(!empty_demo), window, cx)
                }),
            NorelMenuItem::separator(),
            NorelMenuItem::action("Copy Filtered Snapshot")
                .icon(IconName::Copy)
                .shortcut("Ctrl+C")
                .on_click(move |window, cx| {
                    h_copy(
                        DemoAction::ListsRowAction("Quick Actions: copied snapshot".into()),
                        window,
                        cx,
                    )
                }),
            NorelMenuItem::action("Sort by Budget")
                .icon(IconName::SortAscending)
                .on_click(move |window, cx| h_sort(DemoAction::CycleListsSort(3), window, cx)),
        ])
}

fn render_context_hint_chip(preset: &DesignPreset) -> impl gpui_kit::IntoElement {
    let colors = &preset.style.colors;
    h_flex()
        .id("lists-context-hint-chip")
        .flex_shrink_0()
        .items_center()
        .gap(px(5.0))
        .px(px(8.0))
        .py(px(4.0))
        .rounded(px(preset.style.radius.sm))
        .bg(rgba_hsla(colors.surfaces.surface_container_high))
        .tooltip(|window, cx| {
            NorelTooltip::new("Right-click any row or press Shift+F10 to open its context menu.")
                .build(window, cx)
        })
        .child(
            Icon::new(IconName::Info)
                .xsmall()
                .text_color(rgba_hsla(colors.on_surface_muted)),
        )
        .child(
            div()
                .text_size(px(preset.style.typography.caption_px))
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child("Right-click rows"),
        )
}

fn render_progress_and_skeleton_row(
    preset: &DesignPreset,
    state: &StudioDemoState,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap(px(12.0))
        .w_full()
        .min_w(px(0.0))
        .child(render_progress_card(
            preset,
            state.lists_progress,
            state.lists_progress_indeterminate,
            on_action.clone(),
        ))
        .child(render_skeleton_card(
            preset,
            state.lists_skeleton_animated,
            mono_font,
            on_action,
        ))
}

fn render_progress_steps(progress_val: f32, on_action: DemoActionHandler) -> Div {
    let mut steps = h_flex().w_full().flex_wrap().gap(px(6.0)).items_center();

    for (idx, pct) in [0.0_f32, 35.0, 68.0, 100.0].into_iter().enumerate() {
        let selected = (progress_val - pct).abs() < 0.5;
        let handler = on_action.clone();
        steps = steps.child(
            NorelButton::new(("lists-progress-step", idx))
                .small()
                .variant(if selected {
                    NorelButtonVariant::Primary
                } else {
                    NorelButtonVariant::Outline
                })
                .label(format!("{pct:.0}%"))
                .on_click(move |_, window, cx| {
                    handler(DemoAction::SetListsProgress(pct), window, cx)
                }),
        );
    }

    steps.child(
        div()
            .id("lists-palette-tooltip-wrap")
            .tooltip(|window, cx| {
                NorelTooltip::new("Open Command Palette")
                    .action(&OpenCommandPalette, None)
                    .build(window, cx)
            })
            .child(
                NorelButton::new("lists-palette-tooltip-btn")
                    .ghost()
                    .small()
                    .icon(IconName::Search)
                    .on_click(move |_, window, cx| {
                        on_action(
                            DemoAction::ListsRowAction(
                                "Command palette shortcut hint inspected".into(),
                            ),
                            window,
                            cx,
                        )
                    }),
            ),
    )
}

fn render_progress_rings(normalized: f32, indeterminate: bool) -> Div {
    h_flex()
        .w_full()
        .flex_wrap()
        .items_center()
        .gap(px(14.0))
        .child(
            NorelProgress::circular(normalized)
                .indeterminate(indeterminate)
                .tone(NorelProgressTone::Primary)
                .diameter(42.0)
                .thickness(4.5)
                .label("Live")
                .show_value(true),
        )
        .child(
            NorelProgress::circular(1.0)
                .tone(NorelProgressTone::Success)
                .diameter(34.0)
                .thickness(4.0)
                .label("Sync"),
        )
        .child(
            NorelProgress::circular(0.72)
                .tone(NorelProgressTone::Warning)
                .diameter(34.0)
                .thickness(4.0)
                .label("Quota"),
        )
        .child(
            NorelProgress::circular(0.28)
                .tone(NorelProgressTone::Danger)
                .diameter(34.0)
                .thickness(4.0)
                .label("Alert"),
        )
}

fn render_progress_card(
    preset: &DesignPreset,
    progress_val: f32,
    indeterminate: bool,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let normalized = (progress_val / 100.0).clamp(0.0, 1.0);
    let h_indet = on_action.clone();

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(270.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(12.0))
                .child(render_section_label(
                    "NorelProgress (Linear & Circular Ring)",
                    preset,
                ))
                .child(
                    NorelProgress::linear(normalized)
                        .indeterminate(indeterminate)
                        .tone(NorelProgressTone::Primary)
                        .label("Workspace Token Sync")
                        .show_value(true),
                )
                .child(render_progress_rings(normalized, indeterminate))
                .child(render_progress_steps(progress_val, on_action))
                .child(
                    NorelSwitch::new("lists-progress-indeterminate-switch")
                        .checked(indeterminate)
                        .label("Opt-in indeterminate motion (static by default)")
                        .on_change(move |v, _, window, cx| {
                            h_indet(DemoAction::ToggleListsProgressIndeterminate(v), window, cx)
                        }),
                )
                .child(
                    div()
                        .text_size(px(preset.style.typography.caption_px))
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .child("Static determinate by default; opt-in motion pauses on blur or reduced motion."),
                ),
        )
}
