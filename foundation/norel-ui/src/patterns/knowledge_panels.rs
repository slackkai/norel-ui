//! Collapsible bilingual notebook sidebar and narrow-stage left Sheet drawer for
//! [`super::KnowledgePattern`].

use gpui_kit::component::button::Button;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::{Icon, IconName, Placement, Sizable as _};
use gpui_kit::{
    AnyElement, App, Context, Entity, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfaceLevel;

use super::knowledge::KnowledgePattern;
use super::knowledge_data::KnowledgeDoc;
use crate::feedback::NorelFeedbackLayer;
use crate::root::NorelRoot;
use crate::surface::NorelSurface;
use crate::theme_bridge::{active_design_preset, density_control_size, rgba_to_hsla};

/// Desktop left notebook/outline sidebar (`>= 680px`) with live bilingual search input.
pub(super) fn render_notebook_sidebar(
    pattern: &KnowledgePattern,
    preset: &DesignPreset,
    cx: &mut Context<KnowledgePattern>,
) -> impl IntoElement + use<> {
    let colors = &preset.style.colors;
    let ctrl_size = density_control_size(preset.style.density);
    let tree = render_notebook_tree("know-tree", pattern, preset, cx.entity(), false);

    NorelSurface::new(SurfaceLevel::Low)
        .rounded_none()
        .w(px(236.0))
        .h_full()
        .flex_shrink_0()
        .border_r_1()
        .border_color(rgba_to_hsla(colors.outline_variant))
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .p(px(10.0))
                .border_b_1()
                .border_color(rgba_to_hsla(colors.outline_variant))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            Icon::new(IconName::BookOpen)
                                .small()
                                .text_color(rgba_to_hsla(colors.primary)),
                        )
                        .child(
                            div()
                                .text_size(px(preset.style.typography.caption_px))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba_to_hsla(colors.on_surface_muted))
                                .child("NOTEBOOKS"),
                        ),
                )
                .child(
                    Input::new(pattern.search_input())
                        .with_size(ctrl_size)
                        .prefix(
                            Icon::new(IconName::Search)
                                .small()
                                .text_color(rgba_to_hsla(colors.on_surface_muted)),
                        )
                        .cleanable(true),
                ),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .min_w(px(0.0))
                .overflow_hidden()
                .child(
                    div()
                        .id("know-sidebar-scroll")
                        .size_full()
                        .min_w(px(0.0))
                        .min_h(px(0.0))
                        .overflow_y_scroll()
                        .track_scroll(pattern.sidebar_scroll())
                        .p(px(8.0))
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .children(tree),
                )
                .child(Scrollbar::vertical(pattern.sidebar_scroll())),
        )
}

/// Narrow-stage (`< 680px`) left sheet drawer allowing search & note selection.
pub(super) fn open_notes_sheet(
    entity: Entity<KnowledgePattern>,
    window: &mut Window,
    cx: &mut App,
) {
    NorelRoot::open_sheet(Placement::Left, window, cx, move |sheet, _, cx| {
        let preset = active_design_preset(cx);
        let colors = &preset.style.colors;
        let ctrl_size = density_control_size(preset.style.density);
        let (search_input, tree) = {
            let s = entity.read(cx);
            (
                s.search_input().clone(),
                render_notebook_tree("know-sheet-tree", s, &preset, entity.clone(), true),
            )
        };

        sheet
            .size(px(300.0))
            .title("Notebooks & Notes")
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .pb(px(12.0))
                    .child(
                        Input::new(&search_input)
                            .with_size(ctrl_size)
                            .prefix(
                                Icon::new(IconName::Search)
                                    .small()
                                    .text_color(rgba_to_hsla(colors.on_surface_muted)),
                            )
                            .cleanable(true),
                    )
                    .children(tree),
            )
            .footer(
                div().flex().justify_end().w_full().child(
                    Button::new("know-sheet-close")
                        .with_size(ctrl_size)
                        .outline()
                        .label("Close")
                        .on_click(|_, window, cx| NorelRoot::close_sheet(window, cx)),
                ),
            )
    });
}

fn render_notebook_tree(
    prefix: &'static str,
    pattern: &KnowledgePattern,
    preset: &DesignPreset,
    entity: Entity<KnowledgePattern>,
    close_sheet: bool,
) -> Vec<AnyElement> {
    let colors = &preset.style.colors;
    let model = pattern.model();
    let active_id = model.active_doc_id();
    let groups = model.notebook_groups();

    if groups.is_empty() {
        return vec![
            div()
                .p(px(10.0))
                .text_size(px(12.0))
                .text_color(rgba_to_hsla(colors.on_surface_muted))
                .child("No notes match the current query.")
                .into_any_element(),
        ];
    }

    let mut out = Vec::new();
    for (nb_ix, (notebook, docs)) in groups.into_iter().enumerate() {
        let collapsed = model.is_notebook_collapsed(notebook);
        let toggle_entity = entity.clone();
        let nb_label = notebook.to_string();
        let nb_for_click = nb_label.clone();
        let chevron = if collapsed {
            IconName::ChevronRight
        } else {
            IconName::ChevronDown
        };
        out.push(
            NorelFeedbackLayer::new((prefix, nb_ix + 10_000))
                .corner_radius(px(preset.style.radius.sm))
                .w_full()
                .px(px(6.0))
                .py(px(5.0))
                .on_click(move |_, _, cx| {
                    let name = nb_for_click.clone();
                    toggle_entity.update(cx, |this, cx| this.toggle_notebook(&name, cx))
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .min_w(px(0.0))
                        .child(
                            Icon::new(chevron)
                                .xsmall()
                                .text_color(rgba_to_hsla(colors.on_surface_muted)),
                        )
                        .child(
                            Icon::new(IconName::Folder)
                                .xsmall()
                                .text_color(rgba_to_hsla(colors.primary)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .text_size(px(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgba_to_hsla(colors.on_surface_muted))
                                .truncate()
                                .child(nb_label),
                        ),
                )
                .into_any_element(),
        );
        if !collapsed {
            for doc in docs {
                out.push(render_doc_tree_row(
                    prefix,
                    doc,
                    doc.id == active_id,
                    preset,
                    entity.clone(),
                    close_sheet,
                ));
            }
        }
    }
    out
}

fn render_doc_tree_row(
    prefix: &'static str,
    doc: &KnowledgeDoc,
    selected: bool,
    preset: &DesignPreset,
    entity: Entity<KnowledgePattern>,
    close_sheet: bool,
) -> AnyElement {
    let colors = &preset.style.colors;
    let doc_id = doc.id;
    let bg = if selected {
        rgba_to_hsla(colors.secondary_container)
    } else {
        Hsla::transparent_black()
    };
    let fg = if selected {
        rgba_to_hsla(colors.on_secondary_container)
    } else {
        rgba_to_hsla(colors.on_surface)
    };
    let icon_fg = if selected {
        fg
    } else {
        rgba_to_hsla(colors.on_surface_muted)
    };

    NorelFeedbackLayer::new((prefix, doc_id))
        .corner_radius(px(preset.style.radius.md))
        .w_full()
        .pl(px(20.0))
        .pr(px(8.0))
        .py(px(6.0))
        .bg(bg)
        .on_click(move |_, window, cx| {
            entity.update(cx, |this, cx| this.select_doc(doc_id, window, cx));
            if close_sheet {
                NorelRoot::close_sheet(window, cx);
            }
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .min_w(px(0.0))
                .child(Icon::new(IconName::FileText).xsmall().text_color(icon_fg))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .text_size(px(12.0))
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(fg)
                        .truncate()
                        .child(doc.title.clone()),
                ),
        )
        .into_any_element()
}
