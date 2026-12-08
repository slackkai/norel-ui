//! Collapsible right-hand preview pane and narrow-stage `NorelRoot` Sheet preview
//! for [`super::FileBrowserPattern`].

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Icon, IconName, Placement, Sizable as _};
use gpui_kit::{
    App, ClipboardItem, Context, FontWeight, Hsla, IntoElement, ParentElement as _, SharedString,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::pane::ToastLevel;
use norel_design::preset::DesignPreset;
use norel_design::spec::{CardStyle, SurfaceLevel};

use super::file_browser::FileBrowserPattern;
use super::file_browser_data::{FileKind, FileNode};
use super::pattern_chrome::{
    PatternChromeMetrics, PatternCorners, apply_corner_radii, wrap_content_fade,
};
use crate::root::NorelRoot;
use crate::smooth_scroll::NorelSmoothScroll;
use crate::surface::NorelSurface;
use crate::theme_bridge::{
    active_design_preset, color_with_alpha, density_control_size, norel_mono_font, rgba_to_hsla,
};

/// Resolves a verified Lucide `IconName` for a file kind and expansion state.
#[must_use]
pub(super) fn file_icon(kind: FileKind, expanded: bool) -> IconName {
    match kind {
        FileKind::Folder if expanded => IconName::FolderOpen,
        FileKind::Folder => IconName::FolderClosed,
        FileKind::Svg | FileKind::Shader => IconName::File,
        FileKind::Rust | FileKind::Markdown | FileKind::Toml | FileKind::Json | FileKind::Text => {
            IconName::FileText
        }
    }
}

/// Renders the collapsible right-hand metadata and snippet preview card (`>= 680px`).
pub(super) fn render_preview_pane(
    selected: Option<&FileNode>,
    preset: &DesignPreset,
    chrome: &PatternChromeMetrics,
    preview_fade_gen: u64,
    cx: &mut Context<FileBrowserPattern>,
) -> impl IntoElement + use<> {
    let mono = norel_mono_font(cx);
    let body = match selected {
        Some(node) => render_node_preview(node, true, preset, &mono, Some(cx)).into_any_element(),
        None => render_empty_preview(preset).into_any_element(),
    };
    let faded_body = wrap_content_fade(
        "fb-preview",
        preview_fade_gen,
        cx.reduce_motion(),
        div().w_full().min_w(px(0.0)).child(body),
    );

    let card_r = if chrome.panel_gap > 0.0 {
        chrome.corner_radius
    } else {
        preset.style.radius.card
    };
    let pad_y = if card_r >= 12.0 { 8.0 } else { 6.0 };
    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .when(chrome.panel_gap > 0.0, |s| {
            apply_corner_radii(s.rounded_none(), PatternCorners::ALL, chrome.corner_radius)
        })
        .w(px(300.0))
        .flex_shrink_0()
        .h_full()
        .min_h(px(0.0))
        .flex()
        .flex_col()
        .py(px(pad_y))
        .child(
            NorelSmoothScroll::new("fb-preview-scroll")
                .flex_1()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .px(px(14.0))
                .py(px(6.0))
                .child(faded_body),
        )
}

/// Opens the narrow-stage `< 680px` preview drawer via `NorelRoot::open_sheet`.
pub(super) fn open_file_preview_sheet(
    selected: Option<FileNode>,
    window: &mut Window,
    cx: &mut App,
) {
    let title = selected
        .as_ref()
        .map(|n| format!("Preview · {}", n.name))
        .unwrap_or_else(|| "File Preview".to_string());
    let copy_path = selected.as_ref().map(|n| n.full_path.clone());

    NorelRoot::open_sheet(Placement::Right, window, cx, move |sheet, _, cx| {
        let preset = active_design_preset(cx);
        let mono = norel_mono_font(cx);
        let ctrl_size = density_control_size(preset.style.density);
        let body = match &selected {
            Some(node) => render_node_preview(node, false, &preset, &mono, None).into_any_element(),
            None => render_empty_preview(&preset).into_any_element(),
        };
        let path_for_btn = copy_path.clone();

        sheet
            .size(px(360.0))
            .title(title.clone())
            .child(div().pb(px(16.0)).child(body))
            .footer(
                div()
                    .flex()
                    .justify_end()
                    .w_full()
                    .gap(px(8.0))
                    .when_some(path_for_btn, |this, path| {
                        this.child(
                            Button::new("fb-sheet-copy")
                                .with_size(ctrl_size)
                                .outline()
                                .icon(IconName::Copy)
                                .label("Copy Path")
                                .on_click(move |_, window, cx| copy_node_path(&path, window, cx)),
                        )
                    })
                    .child(
                        Button::new("fb-sheet-close")
                            .with_size(ctrl_size)
                            .primary()
                            .label("Done")
                            .on_click(|_, window, cx| NorelRoot::close_sheet(window, cx)),
                    ),
            )
    });
}

fn render_empty_preview(preset: &DesignPreset) -> impl IntoElement + use<> {
    let c = &preset.style.colors;
    div()
        .py(px(24.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .child(
            Icon::new(IconName::Info)
                .size(px(20.0))
                .text_color(rgba_to_hsla(c.on_surface_muted)),
        )
        .child(
            div()
                .text_size(px(preset.style.typography.body_px))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_to_hsla(c.on_surface))
                .child("No file selected"),
        )
        .child(
            div()
                .text_size(px(preset.style.typography.caption_px))
                .text_color(rgba_to_hsla(c.on_surface_muted))
                .child("Select any file or directory to inspect metadata and source."),
        )
}

fn render_node_preview(
    node: &FileNode,
    show_inline_actions: bool,
    preset: &DesignPreset,
    mono: &SharedString,
    cx: Option<&mut Context<FileBrowserPattern>>,
) -> impl IntoElement + use<> {
    let muted = rgba_to_hsla(preset.style.colors.on_surface_muted);
    let ctrl_size = density_control_size(preset.style.density);
    let node_id = node.id;
    let full_path = node.full_path.clone();
    let detail_metric = if node.is_dir {
        format!("{} direct entries", node.child_count)
    } else {
        format!("{} lines", node.line_count)
    };

    let actions = show_inline_actions.then(|| {
        let mut row = div().flex().flex_wrap().items_center().gap(px(6.0)).child(
            Button::new("fb-preview-copy")
                .with_size(ctrl_size)
                .outline()
                .icon(IconName::Copy)
                .label("Copy Path")
                .on_click(move |_, window, cx| copy_node_path(&full_path, window, cx)),
        );
        if node.is_dir
            && let Some(cx) = cx
        {
            row = row.child(
                Button::new("fb-preview-open-dir")
                    .with_size(ctrl_size)
                    .primary()
                    .icon(IconName::FolderOpen)
                    .label("Open Folder")
                    .on_click(cx.listener(move |this, _, _, cx| this.navigate_to(node_id, cx))),
            );
        }
        row
    });

    div()
        .w_full()
        .min_w(px(0.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(render_preview_header(node, preset))
        .when_some(actions, |this, bar| this.child(bar))
        .child(render_metadata_block(node, &detail_metric, preset, mono))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .min_w(px(0.0))
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(muted)
                        .child(if node.is_dir {
                            "DIRECTORY NOTES"
                        } else {
                            "SOURCE PREVIEW"
                        }),
                )
                .child(render_snippet_block(node.snippet.as_ref(), preset, mono)),
        )
}

fn render_preview_header(node: &FileNode, preset: &DesignPreset) -> impl IntoElement + use<> {
    let c = &preset.style.colors;
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .min_w(px(0.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .min_w(px(0.0))
                .child(
                    Icon::new(file_icon(node.kind, true))
                        .size(px(16.0))
                        .text_color(rgba_to_hsla(c.primary)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .text_size(px(preset.style.typography.subheading_px))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba_to_hsla(c.on_surface))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(node.name.clone()),
                ),
        )
        .child(
            div()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(preset.style.radius.sm))
                .bg(rgba_to_hsla(c.secondary_container))
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_to_hsla(c.on_secondary_container))
                .whitespace_nowrap()
                .child(node.kind.label()),
        )
}

fn split_path_segments(full_path: &str) -> Vec<String> {
    let parts: Vec<&str> = full_path.split('/').collect();
    let last = parts.len().saturating_sub(1);
    parts
        .into_iter()
        .enumerate()
        .map(|(i, p)| if i < last { format!("{p}/") } else { p.into() })
        .collect()
}

fn render_path_value(full_path: &str, mono: &SharedString, fg: Hsla) -> impl IntoElement + use<> {
    let segments = split_path_segments(full_path);
    div()
        .w_full()
        .min_w(px(0.0))
        .flex()
        .flex_wrap()
        .items_center()
        .font_family(mono.clone())
        .text_size(px(11.5))
        .text_color(fg)
        .children(segments.into_iter().map(|seg| {
            div()
                .max_w_full()
                .overflow_x_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(seg)
        }))
}

fn render_metadata_block(
    node: &FileNode,
    detail_metric: &str,
    preset: &DesignPreset,
    mono: &SharedString,
) -> impl IntoElement + use<> {
    let c = &preset.style.colors;
    let div_alpha = if preset.style.card_style == CardStyle::BorderlessTonal {
        0.26
    } else {
        0.45
    };
    let divider = color_with_alpha(c.outline_variant, div_alpha);
    let fg = rgba_to_hsla(c.on_surface);
    let muted = rgba_to_hsla(c.on_surface_muted);
    let rows: [(&str, SharedString, bool); 4] = [
        ("Kind", SharedString::from(node.kind.label()), false),
        ("Size", node.size_label.clone(), true),
        ("Modified", node.modified_label.clone(), true),
        (
            if node.is_dir { "Entries" } else { "Lines" },
            SharedString::from(detail_metric.to_owned()),
            true,
        ),
    ];

    let mut stack = div().flex().flex_col().gap(px(6.0)).child(
        div()
            .flex()
            .flex_col()
            .gap(px(3.0))
            .min_w(px(0.0))
            .child(div().text_size(px(11.0)).text_color(muted).child("Path"))
            .child(render_path_value(node.full_path.as_ref(), mono, fg)),
    );
    for (label, value, use_mono) in rows {
        stack = stack.child(div().h(px(1.0)).w_full().bg(divider)).child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .min_w(px(0.0))
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(11.0))
                        .text_color(muted)
                        .child(label),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .text_right()
                        .text_size(px(11.5))
                        .text_color(fg)
                        .when(use_mono, |this| this.font_family(mono.clone()))
                        .child(value),
                ),
        );
    }

    NorelSurface::new(SurfaceLevel::Low)
        .w_full()
        .p(px(10.0))
        .child(stack)
}

fn render_snippet_block(
    snippet: &str,
    preset: &DesignPreset,
    mono: &SharedString,
) -> impl IntoElement + use<> {
    let c = &preset.style.colors;
    let fg = rgba_to_hsla(c.on_surface);
    let muted = rgba_to_hsla(c.on_surface_muted);
    let mut lines = div().flex().flex_col().gap(px(2.0)).min_w(px(0.0));

    for (ix, line) in snippet.lines().enumerate() {
        lines = lines.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .min_w(px(0.0))
                .child(
                    div()
                        .flex_shrink_0()
                        .font_family(mono.clone())
                        .text_size(px(10.5))
                        .text_color(muted)
                        .whitespace_nowrap()
                        .child(format!("{:>2}", ix + 1)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_x_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .font_family(mono.clone())
                        .text_size(px(preset.style.typography.mono_px))
                        .text_color(fg)
                        .child(line.to_string()),
                ),
        );
    }

    NorelSurface::new(SurfaceLevel::Lowest)
        .w_full()
        .p(px(10.0))
        .when(preset.style.card_style != CardStyle::BorderlessTonal, |s| {
            s.border_1().border_color(rgba_to_hsla(c.outline_variant))
        })
        .child(lines)
}

fn copy_node_path(path: &SharedString, window: &mut Window, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(path.to_string()));
    NorelRoot::push_toast(ToastLevel::Info, "Path Copied", path.clone(), window, cx);
}

#[cfg(test)]
mod tests {
    #[test]
    fn path_segments_preserve_slash_boundaries_for_clean_left_wrap() {
        let got = super::split_path_segments("foundation/norel-ui/src/settings.rs");
        assert_eq!(got, ["foundation/", "norel-ui/", "src/", "settings.rs"]);
        assert_eq!(super::split_path_segments("Cargo.toml"), ["Cargo.toml"]);
    }
}
