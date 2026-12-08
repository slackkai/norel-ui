//! Collapsible right TOC + reading stats panel (`>= 960px`) for [`super::KnowledgePattern`].

use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::{
    AnyElement, App, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, div, px,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfaceLevel;

use super::knowledge::KnowledgePattern;
use crate::surface::NorelSurface;
use crate::theme_bridge::{norel_mono_font, rgba_to_hsla};

/// Right collapsible TOC + reading stats panel (`>= 960px`).
pub(super) fn render_toc_panel(
    pattern: &KnowledgePattern,
    preset: &DesignPreset,
    cx: &App,
) -> impl IntoElement + use<> {
    let colors = &preset.style.colors;
    let mono = norel_mono_font(cx);
    let toc_rows = build_toc_rows(pattern, preset);
    let stats_card = render_stats_card(pattern, preset, &mono);

    NorelSurface::new(SurfaceLevel::Low)
        .rounded_none()
        .w(px(228.0))
        .h_full()
        .flex_shrink_0()
        .border_l_1()
        .border_color(rgba_to_hsla(colors.outline_variant))
        .child(
            div()
                .relative()
                .size_full()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .overflow_hidden()
                .child(
                    div()
                        .id("know-toc-scroll")
                        .size_full()
                        .min_w(px(0.0))
                        .min_h(px(0.0))
                        .overflow_y_scroll()
                        .track_scroll(pattern.toc_scroll())
                        .p(px(12.0))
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
                )
                .child(Scrollbar::vertical(pattern.toc_scroll())),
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
