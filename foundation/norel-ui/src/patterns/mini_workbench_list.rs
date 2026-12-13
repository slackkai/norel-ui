//! Virtualized 10,000-row stream pane for [`super::MiniWorkbench`].

use std::ops::Range;

use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, SharedString, Styled as _, div, prelude::FluentBuilder as _, px,
    uniform_list,
};
use norel_design::preset::DesignPreset;

use super::mini_workbench::MiniWorkbench;
use super::mini_workbench_data::DiagnosticEntry;
use super::mini_workbench_inspector::severity_colors;
use super::pattern_chrome::{
    PatternChromeMetrics, PatternCorners, PatternEdge, PatternSurface, apply_chrome_divider,
    apply_corner_radii, pattern_chrome_bg,
};
use crate::smooth_scroll::{ScrollbarVisibility, norel_slim_scrollbar};
use crate::theme_bridge::{
    active_backdrop_status, color_with_alpha, norel_mono_font, rgba_to_hsla,
};

pub(super) fn render_list_pane(
    wb: &MiniWorkbench,
    preset: &DesignPreset,
    chrome: &PatternChromeMetrics,
    cx: &mut Context<MiniWorkbench>,
) -> impl IntoElement + use<> {
    let colors = &preset.style.colors;
    let mono_font = norel_mono_font(cx);
    let row_h = preset.style.spacing.list_row_height;
    let preset_snapshot = preset.clone();
    let chrome_snapshot = *chrome;

    let list = uniform_list(
        "wb-virtual-events",
        wb.filtered_len(),
        cx.processor(move |this, range: Range<usize>, _, cx| {
            let mut rows = Vec::with_capacity(range.len());
            for visible_ix in range {
                let entry_ix = this.filtered_index_at(visible_ix);
                let Some(entry) = this.entry_at(entry_ix) else {
                    continue;
                };
                let selected = this.is_entry_selected(entry_ix);
                rows.push(render_virtual_row(
                    visible_ix,
                    entry_ix,
                    entry,
                    this.labels_for(entry),
                    selected,
                    row_h,
                    &preset_snapshot,
                    &chrome_snapshot,
                    &mono_font,
                    cx,
                ));
            }
            rows
        }),
    )
    .size_full()
    .track_scroll(wb.list_scroll_handle());

    let muted = rgba_to_hsla(colors.on_surface_muted);
    let header_bg = pattern_chrome_bg(PatternSurface::Chrome, chrome, &preset.style, cx);
    let list_bg = pattern_chrome_bg(PatternSurface::Content, chrome, &preset.style, cx);
    let slim_sb = norel_slim_scrollbar(
        wb.list_scroll_handle(),
        ScrollbarVisibility::Auto,
        &preset.style,
    );

    div()
        .relative()
        .size_full()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .flex()
        .flex_col()
        .bg(list_bg)
        .on_scroll(cx.listener(|this, _, _, cx| {
            this.record_background_scroll(cx);
        }))
        .child(render_list_header(header_bg, muted, preset, chrome))
        .child(
            div()
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .min_w(px(0.0))
                .overflow_hidden()
                .child(list)
                .when_some(slim_sb, |this, sb| {
                    this.child(
                        div()
                            .absolute()
                            .inset_0()
                            .child(sb.id("wb-list-scrollbar").viewport_from_layout()),
                    )
                }),
        )
}

fn render_list_header(
    bg: gpui_kit::Hsla,
    muted: gpui_kit::Hsla,
    preset: &DesignPreset,
    chrome: &PatternChromeMetrics,
) -> impl IntoElement {
    let hdr = apply_corner_radii(
        div().bg(bg),
        PatternCorners::ALL.when(chrome.panel_gap > 0.0),
        chrome.corner_radius.min(preset.style.radius.md),
    );
    apply_chrome_divider(hdr, PatternEdge::Bottom, chrome, &preset.style)
        .h(px(28.0))
        .flex_shrink_0()
        .px(px(10.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .text_size(px(11.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(muted)
        .child(
            div()
                .w(px(56.0))
                .flex_shrink_0()
                .whitespace_nowrap()
                .child("SEQ"),
        )
        .child(
            div()
                .w(px(46.0))
                .flex_shrink_0()
                .whitespace_nowrap()
                .child("LVL"),
        )
        .child(
            div()
                .w(px(88.0))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .child("MODULE"),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_x_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child("DIAGNOSTIC STREAM"),
        )
        .child(
            div()
                .w(px(52.0))
                .flex_shrink_0()
                .text_right()
                .whitespace_nowrap()
                .child("LAT"),
        )
}

#[allow(clippy::too_many_arguments)]
fn render_virtual_row(
    visible_ix: usize,
    entry_ix: usize,
    entry: DiagnosticEntry,
    labels: super::DiagnosticLabels,
    selected: bool,
    row_height: f32,
    preset: &DesignPreset,
    chrome: &PatternChromeMetrics,
    mono_font: &SharedString,
    cx: &mut Context<MiniWorkbench>,
) -> AnyElement {
    let colors = &preset.style.colors;
    let soft_surface = chrome.transparent_root || active_backdrop_status(cx).0.is_translucent();
    let base_bg = virtual_row_base_bg(visible_ix, selected, soft_surface, preset);
    let hover_bg = color_with_alpha(colors.on_surface, preset.feedback.hover_opacity);
    let fg = if selected {
        rgba_to_hsla(colors.on_secondary_container)
    } else {
        rgba_to_hsla(colors.on_surface)
    };
    let muted = rgba_to_hsla(colors.on_surface_muted);
    let border_alpha = if chrome.show_chrome_dividers {
        0.45
    } else {
        0.30
    };
    let border = color_with_alpha(colors.outline_variant, border_alpha);
    let (sev_bg, sev_fg) = severity_colors(entry.severity, preset);

    div()
        .id(("wb-row", entry_ix))
        .h(px(row_height))
        .w_full()
        .min_w(px(0.0))
        .overflow_hidden()
        .px(px(10.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .when_some(base_bg, |this, bg| this.bg(bg))
        .border_b_1()
        .border_color(border)
        .cursor_pointer()
        .when(!selected, |this| this.hover(move |s| s.bg(hover_bg)))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, window, cx| {
                this.select_entry(entry_ix, window, cx);
            }),
        )
        .child(render_mono_cell(
            56.0,
            mono_font.clone(),
            muted,
            format!("#{:05}", entry.seq),
            MonoCellStyle::Plain,
        ))
        .child(render_severity_pill(
            entry.severity.tag(),
            sev_bg,
            sev_fg,
            preset.style.radius.sm,
        ))
        .child(render_mono_cell(
            88.0,
            mono_font.clone(),
            muted,
            labels.module,
            MonoCellStyle::Clipped,
        ))
        .child(render_message_cell(labels.message, fg))
        .child(render_mono_cell(
            52.0,
            mono_font.clone(),
            muted,
            format!("{}ms", entry.latency_ms),
            MonoCellStyle::RightAligned,
        ))
        .into_any_element()
}

fn virtual_row_base_bg(
    visible_ix: usize,
    selected: bool,
    is_translucent: bool,
    preset: &DesignPreset,
) -> Option<gpui_kit::Hsla> {
    let colors = &preset.style.colors;
    if selected {
        Some(rgba_to_hsla(colors.secondary_container))
    } else if is_translucent {
        (!visible_ix.is_multiple_of(2)).then(|| color_with_alpha(colors.on_surface, 0.03))
    } else if visible_ix.is_multiple_of(2) {
        Some(rgba_to_hsla(colors.surfaces.surface))
    } else {
        Some(rgba_to_hsla(colors.surfaces.surface_container_lowest))
    }
}

#[derive(Clone, Copy)]
enum MonoCellStyle {
    Plain,
    Clipped,
    RightAligned,
}

fn render_mono_cell(
    width: f32,
    mono_font: SharedString,
    color: gpui_kit::Hsla,
    text: impl IntoElement,
    style: MonoCellStyle,
) -> impl IntoElement {
    let cell = div()
        .w(px(width))
        .flex_shrink_0()
        .font_family(mono_font)
        .text_size(px(11.0))
        .text_color(color);
    let cell = match style {
        MonoCellStyle::Plain => cell,
        MonoCellStyle::Clipped => cell.overflow_x_hidden().text_ellipsis(),
        MonoCellStyle::RightAligned => cell.text_right(),
    };
    cell.whitespace_nowrap().child(text)
}

fn render_message_cell(message: SharedString, fg: gpui_kit::Hsla) -> impl IntoElement {
    div()
        .flex_1()
        .min_w(px(0.0))
        .text_size(px(12.0))
        .text_color(fg)
        .overflow_x_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .child(message)
}

fn render_severity_pill(
    tag: &'static str,
    bg: gpui_kit::Hsla,
    fg: gpui_kit::Hsla,
    radius: f32,
) -> impl IntoElement {
    div()
        .w(px(46.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .child(
            div()
                .px(px(5.0))
                .py(px(1.0))
                .rounded(px(radius))
                .bg(bg)
                .text_color(fg)
                .text_size(px(10.0))
                .font_weight(FontWeight::SEMIBOLD)
                .whitespace_nowrap()
                .child(tag),
        )
}
