//! Top breadcrumb/mode toolbar and collapsible right TOC + reading stats panel (`>= 960px`)
//! for [`super::KnowledgePattern`].

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::{
    AnyElement, App, Context, FontWeight, IntoElement, ParentElement as _, SharedString,
    Styled as _, div, prelude::FluentBuilder as _, px,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfaceLevel;

use super::knowledge::KnowledgePattern;
use super::knowledge_data::KnowledgeMode;
use super::knowledge_panels::open_notes_sheet;
use super::pattern_chrome::{
    PatternChromeMetrics, PatternCorners, PatternEdge, PatternSurface, apply_chrome_divider,
    apply_corner_radii, pattern_chrome_bg,
};
use crate::segmented::{NorelSegmentItem, NorelSegmentedControl};
use crate::smooth_scroll::NorelSmoothScroll;
use crate::surface::NorelSurface;
use crate::theme_bridge::{density_control_size, norel_mono_font, rgba_to_hsla};

/// Top breadcrumb and gliding `Read` / `Edit` segmented toolbar for [`KnowledgePattern`].
pub(super) fn render_knowledge_toolbar(
    pattern: &KnowledgePattern,
    preset: &DesignPreset,
    chrome: &PatternChromeMetrics,
    narrow: bool,
    wide_aux: bool,
    cx: &mut Context<KnowledgePattern>,
) -> impl IntoElement + use<> {
    let colors = &preset.style.colors;
    let ctrl_size = density_control_size(preset.style.density);
    let (notebook, title) = pattern
        .model()
        .active_doc()
        .map_or(("Notes".to_string(), "Untitled".to_string()), |d| {
            (d.notebook.clone(), d.title.clone())
        });

    let left_btn = if narrow {
        Button::new("know-open-notes-sheet")
            .with_size(ctrl_size)
            .outline()
            .icon(IconName::BookOpen)
            .label("Notes")
            .on_click(cx.listener(|_, _, window, cx| {
                let entity = cx.entity();
                open_notes_sheet(entity, window, cx);
            }))
    } else {
        let icon = if pattern.sidebar_open() {
            IconName::PanelLeftClose
        } else {
            IconName::PanelLeftOpen
        };
        Button::new("know-toggle-sidebar")
            .with_size(ctrl_size)
            .ghost()
            .icon(icon)
            .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)))
    };

    let sidebar_visible = !narrow && pattern.sidebar_open();
    let corners = if chrome.panel_gap > 0.0 {
        PatternCorners::ALL
    } else {
        PatternCorners::TOP_RIGHT.union(PatternCorners::TOP_LEFT.when(!sidebar_visible))
    };
    let bar = apply_corner_radii(
        div().bg(pattern_chrome_bg(
            PatternSurface::Chrome,
            chrome,
            &preset.style,
            cx,
        )),
        corners,
        chrome.corner_radius,
    );

    apply_chrome_divider(bar, PatternEdge::Bottom, chrome, &preset.style)
        .w_full()
        .px(px(12.0))
        .py(px(8.0))
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .min_w(px(0.0))
                .child(left_btn)
                .when(!narrow, |this| {
                    this.child(
                        div()
                            .text_size(px(11.5))
                            .text_color(rgba_to_hsla(colors.on_surface_muted))
                            .whitespace_nowrap()
                            .child(notebook),
                    )
                    .child(
                        Icon::new(IconName::ChevronRight)
                            .xsmall()
                            .text_color(rgba_to_hsla(colors.on_surface_muted)),
                    )
                })
                .child(
                    div()
                        .min_w(px(0.0))
                        .text_size(px(preset.style.typography.body_px))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba_to_hsla(colors.on_surface))
                        .child(title),
                ),
        )
        .child(render_toolbar_actions(pattern, preset, wide_aux, cx))
}

fn render_toolbar_actions(
    pattern: &KnowledgePattern,
    preset: &DesignPreset,
    wide_aux: bool,
    cx: &mut Context<KnowledgePattern>,
) -> impl IntoElement + use<> {
    let ctrl_size = density_control_size(preset.style.density);
    let selected_mode = match pattern.active_mode() {
        KnowledgeMode::Read => "read",
        KnowledgeMode::Edit => "edit",
    };
    let mode_items = vec![
        NorelSegmentItem::new("read", "Read").icon(IconName::Eye),
        NorelSegmentItem::new("edit", "Edit").icon(IconName::Replace),
    ];
    let mode_seg = NorelSegmentedControl::new("know-mode-seg", mode_items, selected_mode)
        .full_width(false)
        .on_change(cx.listener(|this, val: &SharedString, window, cx| {
            let next = if val.as_ref() == "edit" {
                KnowledgeMode::Edit
            } else {
                KnowledgeMode::Read
            };
            this.set_mode(next, window, cx);
        }));

    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.0))
        .child(mode_seg)
        .when(wide_aux, |this| {
            let toc_icon = if pattern.toc_open() {
                IconName::PanelRightClose
            } else {
                IconName::PanelRightOpen
            };
            this.child(
                Button::new("know-toggle-toc")
                    .with_size(ctrl_size)
                    .ghost()
                    .icon(toc_icon)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_toc(cx))),
            )
        })
}

/// Right collapsible TOC + reading stats panel (`>= 960px`).
pub(super) fn render_toc_panel(
    pattern: &KnowledgePattern,
    preset: &DesignPreset,
    chrome: &PatternChromeMetrics,
    cx: &App,
) -> impl IntoElement + use<> {
    let colors = &preset.style.colors;
    let mono = norel_mono_font(cx);
    let toc_rows = build_toc_rows(pattern, preset);
    let stats_card = render_stats_card(pattern, preset, &mono);
    let corners = if chrome.panel_gap > 0.0 {
        PatternCorners::ALL
    } else {
        PatternCorners::BOTTOM_RIGHT
    };
    let panel = apply_corner_radii(
        div().bg(pattern_chrome_bg(
            PatternSurface::Chrome,
            chrome,
            &preset.style,
            cx,
        )),
        corners,
        chrome.corner_radius,
    );

    apply_chrome_divider(panel, PatternEdge::Left, chrome, &preset.style)
        .w_full()
        .h_full()
        .flex_shrink_0()
        .child(
            NorelSmoothScroll::new("know-toc-scroll")
                .track_scroll(pattern.toc_scroll())
                .size_full()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .p(px(12.0))
                .child(
                    div()
                        .w_full()
                        .min_w(px(0.0))
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(stats_card)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgba_to_hsla(colors.on_surface_muted))
                                        .child("ON THIS PAGE"),
                                )
                                .children(toc_rows),
                        ),
                ),
        )
}

fn render_stats_card(
    pattern: &KnowledgePattern,
    preset: &DesignPreset,
    mono: &SharedString,
) -> AnyElement {
    let colors = &preset.style.colors;
    let (words, minutes) = pattern.model().reading_stats();
    let (done, total) = pattern.model().checklist_progress();
    let updated = pattern
        .model()
        .active_doc()
        .map_or("-", |d| d.updated_at.as_str());

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .p(px(12.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_to_hsla(colors.on_surface_muted))
                .child("READING STATS"),
        )
        .child(stat_row("Words", &words.to_string(), preset, mono))
        .child(stat_row(
            "Read Time",
            &format!("~{minutes} min"),
            preset,
            mono,
        ))
        .child(stat_row(
            "Checklist",
            &format!("{done} / {total}"),
            preset,
            mono,
        ))
        .child(stat_row("Updated", updated, preset, mono))
        .into_any_element()
}

fn build_toc_rows(pattern: &KnowledgePattern, preset: &DesignPreset) -> Vec<AnyElement> {
    let colors = &preset.style.colors;
    let headings = pattern.model().active_toc();
    if headings.is_empty() {
        return vec![
            div()
                .text_size(px(11.5))
                .text_color(rgba_to_hsla(colors.on_surface_muted))
                .child("Add # headings in Markdown to populate outline.")
                .into_any_element(),
        ];
    }
    headings
        .into_iter()
        .map(|h| {
            let indent = px(f32::from(h.level.saturating_sub(1)) * 12.0);
            div()
                .pl(indent)
                .py(px(3.0))
                .text_size(px(12.0))
                .font_weight(if h.level == 1 {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if h.level == 1 {
                    rgba_to_hsla(colors.on_surface)
                } else {
                    rgba_to_hsla(colors.on_surface_muted)
                })
                .child(h.text)
                .into_any_element()
        })
        .collect()
}

fn stat_row(
    label: &'static str,
    value: &str,
    preset: &DesignPreset,
    mono: &SharedString,
) -> AnyElement {
    let colors = &preset.style.colors;
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .child(
            div()
                .text_size(px(11.5))
                .text_color(rgba_to_hsla(colors.on_surface_muted))
                .child(label),
        )
        .child(
            div()
                .font_family(mono.clone())
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgba_to_hsla(colors.on_surface))
                .child(value.to_string()),
        )
        .into_any_element()
}
