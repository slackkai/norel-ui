//! Centered optimal-measure (`680px`) Read / Edit document canvas, Callout, Markdown
//! renderer, and interactive Checklist progress card for [`super::KnowledgePattern`].

use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::Textarea;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::{
    AnyElement, App, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, SharedString, StatefulInteractiveElement as _, Styled as _, div,
    prelude::FluentBuilder as _, px, relative,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfaceLevel;

use super::knowledge::KnowledgePattern;
use super::knowledge_data::{
    CalloutTone, KnowledgeDoc, KnowledgeMode, MarkdownBlock, parse_markdown_blocks,
};
use crate::stable_slot::NorelStableSlot;
use crate::surface::NorelSurface;
use crate::theme_bridge::{color_with_alpha, density_control_size, norel_mono_font, rgba_to_hsla};

pub(super) use super::knowledge_panels::{open_notes_sheet, render_notebook_sidebar};
pub(super) use super::knowledge_toc::render_toc_panel;

/// Centered optimal-measure (`max_w(px(680.0))`) Read / Edit document canvas.
pub(super) fn render_document_stage(
    pattern: &KnowledgePattern,
    preset: &DesignPreset,
    narrow: bool,
    cx: &mut Context<KnowledgePattern>,
) -> AnyElement {
    let pad_x = if narrow { px(12.0) } else { px(24.0) };
    let Some(doc) = pattern.model().active_doc() else {
        return div()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .into_any_element();
    };
    if pattern.active_mode() == KnowledgeMode::Edit {
        return render_edit_canvas(pattern, doc, preset, pad_x, cx);
    }

    let mono = norel_mono_font(cx);
    let body_blocks: Vec<AnyElement> = parse_markdown_blocks(&doc.markdown)
        .into_iter()
        .map(|b| render_markdown_block(b, preset, &mono))
        .collect();
    let checklist_card =
        render_checklist_card(doc, pattern.model().checklist_progress(), preset, cx);

    div()
        .relative()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .overflow_hidden()
        .child(
            div()
                .id("know-read-scroll")
                .size_full()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .overflow_y_scroll()
                .track_scroll(pattern.content_scroll())
                .px(pad_x)
                .py(px(18.0))
                .child(
                    div()
                        .w_full()
                        .max_w(px(680.0))
                        .mx_auto()
                        .flex()
                        .flex_col()
                        .gap(px(14.0))
                        .child(render_doc_header(doc, preset, &mono))
                        .child(render_callout(doc, preset))
                        .child(div().flex().flex_col().gap(px(10.0)).children(body_blocks))
                        .child(checklist_card),
                ),
        )
        .child(Scrollbar::vertical(pattern.content_scroll()))
        .into_any_element()
}

fn render_edit_canvas(
    pattern: &KnowledgePattern,
    doc: &KnowledgeDoc,
    preset: &DesignPreset,
    pad_x: Pixels,
    cx: &App,
) -> AnyElement {
    let colors = &preset.style.colors;
    let ctrl_size = density_control_size(preset.style.density);
    let mono = norel_mono_font(cx);
    let (words, minutes) = pattern.model().reading_stats();

    div().flex_1().min_w(px(0.0)).min_h(px(0.0)).px(pad_x).py(px(14.0)).flex().flex_col()
        .child(
            div().w_full().max_w(px(680.0)).mx_auto().flex_1().min_h(px(0.0)).flex().flex_col().gap(px(10.0))
                .child(
                    div().flex().flex_wrap().items_center().justify_between().gap(px(8.0))
                        .child(div().text_size(px(preset.style.typography.subheading_px)).font_weight(FontWeight::SEMIBOLD).text_color(rgba_to_hsla(colors.on_surface)).child(doc.title.clone()))
                        .child(
                            NorelStableSlot::label(format!("{words} words · ~{minutes} min"), ["99999 words · ~99 min"])
                                .end().font_family(mono).text_size(px(11.0)).text_color(rgba_to_hsla(colors.on_surface_muted)),
                        ),
                )
                .child(div().flex_1().min_h(px(180.0)).w_full().child(Textarea::new(pattern.editor_state()).with_size(ctrl_size).h(relative(1.0))))
                .child(div().text_size(px(11.5)).text_color(rgba_to_hsla(colors.on_surface_muted)).child("Live Markdown editor: switch back to Read to inspect updated headings, stats, and TOC.")),
        )
        .into_any_element()
}

fn render_doc_header(doc: &KnowledgeDoc, preset: &DesignPreset, mono: &SharedString) -> AnyElement {
    let colors = &preset.style.colors;
    let tags = doc.tags.iter().map(|tag| {
        div()
            .px(px(8.0))
            .py(px(2.0))
            .rounded(px(preset.style.radius.sm))
            .bg(rgba_to_hsla(colors.secondary_container))
            .text_color(rgba_to_hsla(colors.on_secondary_container))
            .text_size(px(11.0))
            .font_weight(FontWeight::MEDIUM)
            .child(*tag)
    });

    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .text_size(px(preset.style.typography.heading_px))
                .font_weight(FontWeight::BOLD)
                .text_color(rgba_to_hsla(colors.on_surface))
                .child(doc.title.clone()),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.0))
                .children(tags)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .pl(px(4.0))
                        .child(
                            Icon::new(IconName::Calendar)
                                .xsmall()
                                .text_color(rgba_to_hsla(colors.on_surface_muted)),
                        )
                        .child(
                            div()
                                .font_family(mono.clone())
                                .text_size(px(11.0))
                                .text_color(rgba_to_hsla(colors.on_surface_muted))
                                .child(doc.updated_at),
                        ),
                ),
        )
        .into_any_element()
}

fn render_callout(doc: &KnowledgeDoc, preset: &DesignPreset) -> AnyElement {
    let colors = &preset.style.colors;
    let (bg, fg, accent, icon) = match doc.callout_tone {
        CalloutTone::Info => (
            colors.primary_container,
            colors.on_primary_container,
            colors.primary,
            IconName::Info,
        ),
        CalloutTone::Tip => (
            colors.success_container,
            colors.on_success_container,
            colors.success,
            IconName::Star,
        ),
        CalloutTone::Warning => (
            colors.warning_container,
            colors.on_warning_container,
            colors.warning,
            IconName::Asterisk,
        ),
    };

    div()
        .w_full()
        .min_w(px(0.0))
        .p(px(12.0))
        .rounded(px(preset.style.radius.md))
        .bg(color_with_alpha(bg, 0.85))
        .border_l_4()
        .border_color(rgba_to_hsla(accent))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(Icon::new(icon).small().text_color(rgba_to_hsla(accent)))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba_to_hsla(fg))
                        .child(doc.callout_title.clone()),
                ),
        )
        .child(
            div()
                .text_size(px(12.5))
                .text_color(rgba_to_hsla(fg))
                .child(doc.callout_body.clone()),
        )
        .into_any_element()
}

fn render_markdown_block(
    block: MarkdownBlock,
    preset: &DesignPreset,
    mono: &SharedString,
) -> AnyElement {
    let colors = &preset.style.colors;
    let fg = rgba_to_hsla(colors.on_surface);
    match block {
        MarkdownBlock::Heading { level, text } => {
            let size = match level {
                1 => preset.style.typography.subheading_px + 2.0,
                2 => preset.style.typography.subheading_px,
                _ => preset.style.typography.body_px + 1.0,
            };
            div()
                .pt(px(6.0))
                .text_size(px(size))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(fg)
                .child(text)
                .into_any_element()
        }
        MarkdownBlock::Paragraph(text) => div()
            .text_size(px(preset.style.typography.body_px))
            .text_color(fg)
            .child(text)
            .into_any_element(),
        MarkdownBlock::Bullet(text) => div()
            .flex()
            .items_start()
            .gap(px(8.0))
            .pl(px(6.0))
            .child(
                div()
                    .text_color(rgba_to_hsla(colors.primary))
                    .font_weight(FontWeight::BOLD)
                    .child("•"),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .text_size(px(preset.style.typography.body_px))
                    .text_color(fg)
                    .child(text),
            )
            .into_any_element(),
        MarkdownBlock::Code(code) => NorelSurface::new(SurfaceLevel::Lowest)
            .w_full()
            .p(px(10.0))
            .rounded(px(preset.style.radius.md))
            .border_1()
            .border_color(rgba_to_hsla(colors.outline_variant))
            .font_family(mono.clone())
            .text_size(px(preset.style.typography.mono_px))
            .text_color(fg)
            .child(code)
            .into_any_element(),
    }
}

fn render_checklist_card(
    doc: &KnowledgeDoc,
    progress: (usize, usize),
    preset: &DesignPreset,
    cx: &mut Context<KnowledgePattern>,
) -> AnyElement {
    let colors = &preset.style.colors;
    let ctrl_size = density_control_size(preset.style.density);
    let mono = norel_mono_font(cx);
    let (done, total) = progress;
    let ratio = if total == 0 {
        0.0
    } else {
        done as f32 / total as f32
    };
    let items = doc.checklist.iter().map(|item| {
        let item_id = item.id;
        Checkbox::new(("know-check", item_id))
            .with_size(ctrl_size)
            .checked(item.done)
            .label(item.label.clone())
            .on_change(cx.listener(move |this, _: &bool, _, cx| this.toggle_check(item_id, cx)))
    });

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .w_full()
        .min_w(px(0.0))
        .p(px(14.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            Icon::new(IconName::CircleCheck)
                                .small()
                                .text_color(rgba_to_hsla(colors.success)),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba_to_hsla(colors.on_surface))
                                .child("Action Checklist"),
                        ),
                )
                .child(
                    NorelStableSlot::label(format!("{done} / {total}"), ["99 / 99"])
                        .end()
                        .font_family(mono)
                        .text_size(px(11.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba_to_hsla(colors.primary)),
                ),
        )
        .child(
            div()
                .w_full()
                .h(px(6.0))
                .rounded(px(3.0))
                .bg(rgba_to_hsla(colors.surfaces.surface_container_highest))
                .when(done > 0, |this| {
                    this.child(
                        div()
                            .h_full()
                            .w(relative(ratio.clamp(0.0, 1.0)))
                            .rounded(px(3.0))
                            .bg(rgba_to_hsla(colors.primary)),
                    )
                }),
        )
        .child(div().flex().flex_col().gap(px(8.0)).children(items))
        .into_any_element()
}
