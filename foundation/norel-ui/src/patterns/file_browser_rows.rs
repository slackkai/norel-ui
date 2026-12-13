//! Breadcrumbs, sortable column headers, empty-filter state, and virtualized file row
//! renderers for [`super::FileBrowserPattern`].

use gpui_kit::component::button::Button;
use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::{
    AnyElement, ClickEvent, Context, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, SharedString, Styled as _, div, prelude::FluentBuilder as _,
    px,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::{CardStyle, SurfaceLevel};

use super::file_browser::FileBrowserPattern;
use super::file_browser_data::{
    FileBrowserModel, FileNode, FileSortKey, SortDirection, VisibleFileRow,
};
use super::file_browser_preview::file_icon;
use crate::feedback::NorelFeedbackLayer;
use crate::stable_slot::NorelStableSlot;
use crate::theme_bridge::{
    active_surface_bg, color_with_alpha, density_control_size, rgba_to_hsla,
};

pub(super) fn render_breadcrumbs(
    model: &FileBrowserModel,
    preset: &DesignPreset,
    cx: &mut Context<FileBrowserPattern>,
) -> impl IntoElement + use<> {
    let c = &preset.style.colors;
    let fg = rgba_to_hsla(c.on_surface);
    let muted = rgba_to_hsla(c.on_surface_muted);
    let radius = preset.style.radius.sm;
    let crumbs = model.breadcrumbs();
    let last_ix = crumbs.len().saturating_sub(1);

    let mut bar = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(2.0))
        .min_w(px(0.0));
    for (ix, (folder_id, label)) in crumbs.into_iter().enumerate() {
        if ix > 0 {
            bar = bar.child(
                Icon::new(IconName::ChevronRight)
                    .size(px(12.0))
                    .text_color(muted),
            );
        }
        let is_current = ix == last_ix;
        bar = bar.child(
            NorelFeedbackLayer::new(("fb-crumb", folder_id))
                .corner_radius(px(radius))
                .px(px(6.0))
                .py(px(3.0))
                .on_click(cx.listener(move |this, _, _, cx| this.navigate_to(folder_id, cx)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .when(ix == 0, |this| {
                            this.child(
                                Icon::new(IconName::HardDrive)
                                    .size(px(13.0))
                                    .text_color(muted),
                            )
                        })
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(if is_current {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::MEDIUM
                                })
                                .text_color(if is_current { fg } else { muted })
                                .whitespace_nowrap()
                                .child(label),
                        ),
                ),
        );
    }
    bar
}

/// Renders the empty-filter state inside the file table card.
pub(super) fn render_empty_filter(
    query: &str,
    preset: &DesignPreset,
    cx: &mut Context<FileBrowserPattern>,
) -> impl IntoElement + use<> {
    let c = &preset.style.colors;
    div()
        .flex_1()
        .w_full()
        .p(px(24.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .child(
            Icon::new(if query.trim().is_empty() {
                IconName::FolderOpen
            } else {
                IconName::Search
            })
            .size(px(20.0))
            .text_color(rgba_to_hsla(c.on_surface_muted)),
        )
        .child(
            div()
                .text_size(px(preset.style.typography.body_px))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_to_hsla(c.on_surface))
                .child(if query.trim().is_empty() {
                    "No files to display".to_owned()
                } else {
                    format!("No files matching \"{}\"", query.trim())
                }),
        )
        .when(!query.trim().is_empty(), |view| {
            view.child(
                Button::new("fb-clear-filter")
                    .with_size(density_control_size(preset.style.density))
                    .outline()
                    .icon(IconName::Close)
                    .label("Clear Filter")
                    .on_click(cx.listener(|this, _, window, cx| this.clear_filter(window, cx))),
            )
        })
}

pub(super) fn render_table_header(
    active_key: FileSortKey,
    active_dir: SortDirection,
    narrow: bool,
    inner_r: f32,
    preset: &DesignPreset,
    mono: &SharedString,
    cx: &mut Context<FileBrowserPattern>,
) -> impl IntoElement + use<> {
    let header_bg = rgba_to_hsla(active_surface_bg(SurfaceLevel::Low, cx));
    div()
        .h(px(32.0))
        .flex_shrink_0()
        .px(px(10.0))
        .mb(px(4.0))
        .rounded(px(inner_r))
        .bg(header_bg)
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(div().flex_1().min_w(px(0.0)).child(render_sort_header(
            FileSortKey::Name,
            active_key,
            active_dir,
            None,
            false,
            preset,
            mono,
            cx,
        )))
        .child(render_sort_header(
            FileSortKey::Kind,
            active_key,
            active_dir,
            Some(&["Markdown", "Kind ↑"]),
            false,
            preset,
            mono,
            cx,
        ))
        .when(!narrow, |this| {
            this.child(render_sort_header(
                FileSortKey::Size,
                active_key,
                active_dir,
                Some(&["999.9 KB", "Size ↑"]),
                true,
                preset,
                mono,
                cx,
            ))
            .child(render_sort_header(
                FileSortKey::Modified,
                active_key,
                active_dir,
                Some(&["2026-12-06 10:15", "Modified ↑"]),
                true,
                preset,
                mono,
                cx,
            ))
        })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_sort_header(
    key: FileSortKey,
    active_key: FileSortKey,
    active_dir: SortDirection,
    column_candidates: Option<&[&'static str]>,
    align_end: bool,
    preset: &DesignPreset,
    mono: &SharedString,
    cx: &mut Context<FileBrowserPattern>,
) -> AnyElement {
    let c = &preset.style.colors;
    let is_active = key == active_key;
    let fg = rgba_to_hsla(if is_active {
        c.primary
    } else {
        c.on_surface_muted
    });
    let hover_bg = color_with_alpha(c.on_surface, preset.feedback.hover_opacity);
    let hover_fg = rgba_to_hsla(if is_active { c.primary } else { c.on_surface });
    let hover_r = preset.style.radius.sm.min(4.0);
    let glyph = if is_active { active_dir.glyph() } else { " " };

    let inner = div()
        .id(("fb-sort", key as usize))
        .cursor_pointer()
        .px(px(4.0))
        .mx(px(-4.0))
        .py(px(2.0))
        .rounded(px(hover_r))
        .flex()
        .items_center()
        .gap(px(4.0))
        .when(align_end, |this| this.justify_end())
        .text_size(px(11.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(fg)
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| this.toggle_sort(key, cx)),
        )
        .child(div().whitespace_nowrap().child(key.label()))
        .child(
            NorelStableSlot::label(glyph, ["↑", "↓"])
                .center()
                .font_family(mono.clone())
                .text_size(px(11.0))
                .text_color(fg),
        );

    match column_candidates {
        Some(cands) => {
            let slot = NorelStableSlot::new(inner, cands.iter().copied())
                .font_family(mono.clone())
                .text_size(px(11.0));
            if align_end {
                slot.end().into_any_element()
            } else {
                slot.start().into_any_element()
            }
        }
        None => inner.into_any_element(),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_file_row(
    row: VisibleFileRow,
    node: &FileNode,
    selected: bool,
    narrow: bool,
    row_h: f32,
    row_r: f32,
    preset: &DesignPreset,
    mono: &SharedString,
    cx: &mut Context<FileBrowserPattern>,
) -> AnyElement {
    let c = &preset.style.colors;
    let base_bg = if selected {
        rgba_to_hsla(c.secondary_container)
    } else {
        Hsla::transparent_black()
    };
    let fg = rgba_to_hsla(if selected {
        c.on_secondary_container
    } else {
        c.on_surface
    });
    let muted = rgba_to_hsla(if selected {
        c.on_secondary_container
    } else {
        c.on_surface_muted
    });
    let icon_color = rgba_to_hsla(if node.is_dir {
        c.primary
    } else {
        c.on_surface_muted
    });
    let show_divider = !selected && preset.style.card_style != CardStyle::BorderlessTonal;
    let divider = color_with_alpha(c.outline_variant, 0.28);
    let indent_px = 10.0 + (row.depth.min(6) as f32) * 16.0;

    // Rounded interactive row sits cleanly inside card padding without `.overflow_hidden()`
    // on the rounded node itself (preserving zero static rounded overflow clipping).
    let content = NorelFeedbackLayer::new(("fb-row", node.id))
        .corner_radius(px(row_r))
        .flex_1()
        .w_full()
        .min_w(px(0.0))
        .pl(px(indent_px))
        .pr(px(10.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .bg(base_bg)
        .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
            this.on_row_click(row, ev.click_count(), window, cx);
        }))
        .child(render_name_cell(row, node, fg, muted, icon_color))
        .child(
            NorelStableSlot::label(node.kind.label(), ["Markdown", "Kind ↑"])
                .start()
                .font_family(mono.clone())
                .text_size(px(11.0))
                .text_color(muted),
        )
        .when(!narrow, |this| {
            this.child(
                NorelStableSlot::label(node.size_label.clone(), ["999.9 KB", "Size ↑"])
                    .end()
                    .font_family(mono.clone())
                    .text_size(px(11.0))
                    .text_color(muted),
            )
            .child(
                NorelStableSlot::label(
                    node.modified_label.clone(),
                    ["2026-12-06 10:15", "Modified ↑"],
                )
                .end()
                .font_family(mono.clone())
                .text_size(px(11.0))
                .text_color(muted),
            )
        });

    div()
        .h(px(row_h))
        .w_full()
        .min_w(px(0.0))
        .flex()
        .flex_col()
        .child(content)
        .when(show_divider, |this| {
            this.child(div().mx(px(10.0)).h(px(1.0)).flex_shrink_0().bg(divider))
        })
        .into_any_element()
}

fn render_name_cell(
    row: VisibleFileRow,
    node: &FileNode,
    fg: Hsla,
    muted: Hsla,
    icon_color: Hsla,
) -> impl IntoElement + use<> {
    let chevron = if node.is_dir {
        let icon = if row.is_expanded {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        };
        Icon::new(icon)
            .size(px(12.0))
            .text_color(muted)
            .into_any_element()
    } else {
        div()
            .w(px(12.0))
            .h(px(12.0))
            .flex_shrink_0()
            .into_any_element()
    };

    div()
        .flex_1()
        .min_w(px(0.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .overflow_hidden()
        .child(chevron)
        .child(
            Icon::new(file_icon(node.kind, row.is_expanded))
                .size(px(14.0))
                .text_color(icon_color),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_size(px(12.0))
                .font_weight(if node.is_dir {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .text_color(fg)
                .child(node.name.clone()),
        )
}
