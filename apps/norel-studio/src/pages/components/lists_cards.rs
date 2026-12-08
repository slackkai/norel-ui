//! `NorelKbd` cross-platform keycap showcase and `NorelEmptyState` preview cards
//! for `Components / Lists & Data Views`.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::{
    Div, FontWeight, InteractiveElement as _, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use norel_design::{DesignPreset, KeyChord, PlatformKind, SurfaceLevel};
use norel_ui::{NorelEmptyState, NorelKbd, NorelSkeleton, NorelStableSlot, NorelSurface};

use super::lists_data::{LISTS_COLUMNS, sort_indicator};
use crate::pages::{DemoAction, DemoActionHandler, StudioDemoState};
use crate::theme_ext::{
    button_radius, color_with_alpha, control_size, render_section_label, rgba_hsla,
};

/// Renders the clickable sortable column header bar with fixed-slot sort arrows.
pub(super) fn render_table_header(
    preset: &DesignPreset,
    sort_col: usize,
    ascending: bool,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let colors = &preset.style.colors;
    let caption_px = px(preset.style.typography.caption_px);
    let hover_bg = color_with_alpha(colors.on_surface, preset.feedback.hover_opacity.max(0.06));

    let mut row = h_flex()
        .w_full()
        .min_w(px(0.0))
        .px(px(12.0))
        .py(px(8.0))
        .gap(px(8.0))
        .items_center();

    for (col_idx, title) in LISTS_COLUMNS.into_iter().enumerate() {
        let is_active = sort_col == col_idx;
        let indicator = sort_indicator(sort_col, col_idx, ascending);
        let handler = on_action.clone();
        let fg = if is_active {
            rgba_hsla(colors.primary)
        } else {
            rgba_hsla(colors.on_surface_muted)
        };

        let mut header_cell = h_flex()
            .id(("lists-sort-col", col_idx))
            .min_w(px(0.0))
            .px(px(6.0))
            .py(px(3.0))
            .gap(px(4.0))
            .items_center()
            .rounded(px(preset.style.radius.sm))
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .on_click(move |_, window, cx| handler(DemoAction::CycleListsSort(col_idx), window, cx))
            .child(
                div()
                    .text_size(caption_px)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .truncate()
                    .child(title),
            )
            .child(
                NorelStableSlot::label(indicator, ["↑", "↓", "·"])
                    .center()
                    .text_size(caption_px)
                    .font_family(mono_font.clone())
                    .text_color(fg),
            );

        header_cell = match col_idx {
            0 => header_cell.flex_1(),
            1 => header_cell.w(px(78.0)).flex_shrink_0(),
            2 => header_cell.w(px(70.0)).flex_shrink_0(),
            _ => header_cell.w(px(76.0)).flex_shrink_0().justify_end(),
        };
        row = row.child(header_cell);
    }

    row
}

/// Renders the empty-result body inside `NorelInsetFrame`.
pub(super) fn render_table_empty_body(
    preset: &DesignPreset,
    force_empty: bool,
    on_action: DemoActionHandler,
) -> Div {
    let size = control_size(preset.style.density);
    let radius = button_radius(preset);
    let desc = if force_empty {
        "Empty state preview is toggled on. Disable the toggle or click Restore Rows."
    } else {
        "No components matched the active category or search filter."
    };

    let mut empty = NorelEmptyState::new("No matching components")
        .description(desc)
        .icon(IconName::Inbox)
        .compact(true)
        .framed(false);

    if force_empty {
        empty = empty.action(
            Button::new("lists-restore-rows-btn")
                .primary()
                .with_size(size)
                .rounded(radius)
                .icon(IconName::RefreshCw)
                .label("Restore Rows")
                .on_click(move |_, window, cx| {
                    on_action(DemoAction::ToggleListsEmptyDemo(false), window, cx)
                }),
        );
    }

    div().w_full().min_w(px(0.0)).py(px(12.0)).child(empty)
}

/// Renders the summary and last-action status bar inside `NorelInsetFrame::footer`.
pub(super) fn render_table_footer(
    preset: &DesignPreset,
    summary: String,
    last_action: SharedString,
    mono_font: &SharedString,
) -> Div {
    let colors = &preset.style.colors;
    let caption_px = px(preset.style.typography.caption_px);

    h_flex()
        .w_full()
        .min_w(px(0.0))
        .flex_wrap()
        .justify_between()
        .items_center()
        .gap(px(8.0))
        .px(px(12.0))
        .py(px(7.0))
        .child(
            div()
                .text_size(caption_px)
                .font_family(mono_font.clone())
                .text_color(rgba_hsla(colors.on_surface_muted))
                .truncate()
                .child(summary),
        )
        .child(
            div()
                .min_w(px(0.0))
                .text_size(caption_px)
                .text_color(rgba_hsla(colors.primary))
                .truncate()
                .child(last_action),
        )
}

/// Renders the `NorelKbd` cross-platform showcase and `NorelEmptyState` preview side by side.
pub(super) fn render_kbd_and_empty_row(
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
        .child(render_kbd_showcase_card(preset, mono_font))
        .child(render_empty_state_showcase_card(preset, state, on_action))
}

fn render_kbd_showcase_card(preset: &DesignPreset, mono_font: &SharedString) -> NorelSurface {
    let colors = &preset.style.colors;
    let chords = [
        ("Command Palette", KeyChord::primary('k')),
        ("Cycle Preset", KeyChord::primary_shift('p')),
        ("Cycle Theme Mode", KeyChord::primary_shift('t')),
        ("Toggle Inspector", KeyChord::primary('i')),
    ];

    let mut rows = v_flex().w_full().min_w(px(0.0)).gap(px(6.0));
    for (label, chord) in chords {
        rows = rows.child(
            h_flex()
                .w_full()
                .min_w(px(0.0))
                .flex_wrap()
                .justify_between()
                .items_center()
                .gap(px(8.0))
                .py(px(4.0))
                .border_b_1()
                .border_color(color_with_alpha(colors.outline_variant, 0.4))
                .child(
                    div()
                        .text_size(px(preset.style.typography.body_px))
                        .text_color(rgba_hsla(colors.on_surface))
                        .truncate()
                        .child(label),
                )
                .child(
                    h_flex()
                        .flex_shrink_0()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            NorelKbd::chord(chord)
                                .platform(PlatformKind::MacOs)
                                .compact(true),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .font_family(mono_font.clone())
                                .text_color(rgba_hsla(colors.on_surface_muted))
                                .child("/"),
                        )
                        .child(
                            NorelKbd::chord(chord)
                                .platform(PlatformKind::Windows)
                                .compact(true),
                        ),
                ),
        );
    }

    rows = rows.child(
        h_flex()
            .w_full()
            .min_w(px(0.0))
            .justify_between()
            .items_center()
            .pt(px(4.0))
            .child(
                div()
                    .text_size(px(preset.style.typography.caption_px))
                    .text_color(rgba_hsla(colors.on_surface_muted))
                    .child("Literal keycaps"),
            )
            .child(
                h_flex()
                    .gap(px(6.0))
                    .child(NorelKbd::label("Esc").compact(true))
                    .child(NorelKbd::label("Shift+F10").compact(true)),
            ),
    );

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(270.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(10.0))
                .child(render_section_label(
                    "NorelKbd Cross-Platform Keycaps (macOS / Win·Linux)",
                    preset,
                ))
                .child(rows),
        )
}

fn render_empty_state_showcase_card(
    preset: &DesignPreset,
    state: &StudioDemoState,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let size = control_size(preset.style.density);
    let radius = button_radius(preset);
    let next_empty = !state.lists_empty_demo;

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .min_w(px(270.0))
        .flex_1()
        .p(px(14.0))
        .child(
            v_flex()
                .w_full()
                .min_w(px(0.0))
                .gap(px(10.0))
                .child(render_section_label("NorelEmptyState Primitive", preset))
                .child(
                    NorelEmptyState::new("Inbox Zero")
                        .description(
                            "Adapts emblem, spacing, and borders across all six Norel design languages.",
                        )
                        .icon(IconName::Inbox)
                        .compact(true)
                        .action(
                            Button::new("lists-toggle-table-empty-btn")
                                .outline()
                                .with_size(size)
                                .rounded(radius)
                                .label(if state.lists_empty_demo {
                                    "Show Dataset Rows"
                                } else {
                                    "Preview Empty Table"
                                })
                                .on_click(move |_, window, cx| {
                                    on_action(
                                        DemoAction::ToggleListsEmptyDemo(next_empty),
                                        window,
                                        cx,
                                    )
                                }),
                        ),
                ),
        )
}

/// Renders the zero-CPU default `NorelSkeleton` placeholder showcase card.
pub(super) fn render_skeleton_card(
    preset: &DesignPreset,
    animated: bool,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> NorelSurface {
    let colors = &preset.style.colors;
    let size = control_size(preset.style.density);
    let badge = if animated {
        "Pulse opt-in (blur/motion safe)"
    } else {
        "Static default · 0.00% CPU"
    };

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
                .child(
                    h_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .flex_wrap()
                        .justify_between()
                        .items_center()
                        .gap(px(8.0))
                        .child(render_section_label("NorelSkeleton", preset))
                        .child(
                            NorelStableSlot::label(
                                badge,
                                [
                                    "Static default · 0.00% CPU",
                                    "Pulse opt-in (blur/motion safe)",
                                ],
                            )
                            .end()
                            .text_size(px(11.0))
                            .font_family(mono_font.clone())
                            .text_color(rgba_hsla(if animated {
                                colors.primary
                            } else {
                                colors.success
                            })),
                        ),
                )
                .child(
                    h_flex()
                        .w_full()
                        .min_w(px(0.0))
                        .items_center()
                        .gap(px(10.0))
                        .child(NorelSkeleton::circle(px(36.0)).animate(animated))
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w(px(0.0))
                                .gap(px(6.0))
                                .child(NorelSkeleton::line().w(px(140.0)).animate(animated))
                                .child(NorelSkeleton::line().animate(animated)),
                        ),
                )
                .child(NorelSkeleton::card(px(44.0)).animate(animated))
                .child(
                    Switch::new("lists-skeleton-pulse-switch")
                        .with_size(size)
                        .checked(animated)
                        .label("Enable opt-in pulse animation")
                        .on_change(move |v, window, cx| {
                            on_action(DemoAction::ToggleListsSkeleton(*v), window, cx)
                        }),
                ),
        )
}
