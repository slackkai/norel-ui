//! Live filterable, sortable, virtualized data list inside [`NorelInsetFrame`]
//! with row right-click [`ContextMenuExt`] and fixed-width [`NorelStableSlot`] sort arrows.

use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::{IconName, h_flex, v_flex};
use gpui_kit::{
    AnyElement, App, Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _,
    UniformListScrollHandle, ViewElement, Window, div, prelude::FluentBuilder as _, px,
    uniform_list,
};
use norel_design::{DesignPreset, SurfaceLevel};
use norel_ui::{NorelInsetFrame, ScrollbarVisibility, norel_slim_scrollbar};

use super::lists_cards::{render_table_empty_body, render_table_footer, render_table_header};
use super::lists_data::{
    ComponentTierStatus, DataRowItem, STUDIO_DATASET, dataset_summary, filter_and_sort_rows,
};
use crate::pages::{DemoAction, DemoActionHandler, ListsEntities};
use crate::theme_ext::{color_with_alpha, rgba_hsla};

/// `RenderOnce` table widget that reads live `SelectState` & `InputState` values directly
/// from GPUI `cx` while keeping `render_lists_and_data`'s frozen signature pure.
pub(super) struct LiveStructuredDataList {
    pub preset: DesignPreset,
    pub entities: ListsEntities,
    pub sort_column: usize,
    pub sort_ascending: bool,
    pub force_empty: bool,
    pub last_action: SharedString,
    pub scroll: UniformListScrollHandle,
    pub mono_font: SharedString,
    pub on_action: DemoActionHandler,
}

impl IntoElement for LiveStructuredDataList {
    type Element = ViewElement<Self>;

    fn into_element(self) -> Self::Element {
        ViewElement::new(self)
    }
}

impl RenderOnce for LiveStructuredDataList {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let query = self.entities.filter_input.read(cx).value().to_string();
        let selected_cat = self
            .entities
            .category_select
            .read(cx)
            .selected_value()
            .map(ToString::to_string);

        let filtered: Vec<DataRowItem> = if self.force_empty {
            Vec::new()
        } else {
            filter_and_sort_rows(
                STUDIO_DATASET,
                selected_cat.as_deref(),
                &query,
                self.sort_column,
                self.sort_ascending,
            )
            .into_iter()
            .copied()
            .collect()
        };

        let summary = dataset_summary(
            filtered.len(),
            STUDIO_DATASET.len(),
            selected_cat.as_deref(),
            &query,
        );
        let header = render_table_header(
            &self.preset,
            self.sort_column,
            self.sort_ascending,
            &self.mono_font,
            self.on_action.clone(),
        );
        let footer = render_table_footer(&self.preset, summary, self.last_action, &self.mono_font);

        let body = if filtered.is_empty() {
            render_table_empty_body(&self.preset, self.force_empty, self.on_action)
        } else {
            render_virtualized_rows(
                &self.preset,
                filtered,
                self.scroll,
                self.mono_font,
                self.on_action,
            )
        };

        NorelInsetFrame::new(SurfaceLevel::Default)
            .w_full()
            .header(header)
            .footer(footer)
            .child(body)
    }
}

fn render_virtualized_rows(
    preset: &DesignPreset,
    rows: Vec<DataRowItem>,
    scroll: UniformListScrollHandle,
    mono_font: SharedString,
    on_action: DemoActionHandler,
) -> Div {
    let row_count = rows.len();
    let row_height = px((preset.style.spacing.list_row_height + 10.0).max(40.0));
    let colors = preset.style.colors;
    let body_px = px(preset.style.typography.body_px);
    let caption_px = px(preset.style.typography.caption_px);
    let mono_px = px((preset.style.typography.mono_px - 1.0).max(11.0));
    let badge_radius = px(preset.style.radius.sm);
    let hover_bg = color_with_alpha(colors.on_surface, preset.feedback.hover_opacity.max(0.05));
    let divider_color = color_with_alpha(colors.outline_variant, 0.35);

    let list = uniform_list("lists-structured-rows", row_count, move |range, _, _| {
        range
            .filter_map(|ix| {
                let item = *rows.get(ix)?;
                let show_divider = ix + 1 < row_count;
                let row_el = render_data_row(
                    ix,
                    item,
                    show_divider,
                    row_height,
                    &colors,
                    body_px,
                    caption_px,
                    mono_px,
                    badge_radius,
                    hover_bg,
                    divider_color,
                    &mono_font,
                    on_action.clone(),
                );
                Some(row_el)
            })
            .collect()
    })
    .w_full()
    .h(px(248.0))
    .track_scroll(&scroll);

    let slim_sb = norel_slim_scrollbar(&scroll, ScrollbarVisibility::Auto, &preset.style);

    // Plain rectangular overflow_hidden inside NorelInsetFrame (zero rounded+overflow_hidden).
    div()
        .relative()
        .w_full()
        .h(px(248.0))
        .min_w(px(0.0))
        .overflow_hidden()
        .child(list)
        .when_some(slim_sb, |this, sb| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .child(sb.id("lists-structured-scrollbar").viewport_from_layout()),
            )
        })
}

#[allow(clippy::too_many_arguments)]
fn render_data_row(
    ix: usize,
    item: DataRowItem,
    show_divider: bool,
    row_height: gpui_kit::Pixels,
    colors: &norel_design::ColorRoles,
    body_px: gpui_kit::Pixels,
    caption_px: gpui_kit::Pixels,
    mono_px: gpui_kit::Pixels,
    badge_radius: gpui_kit::Pixels,
    hover_bg: gpui_kit::Hsla,
    divider_color: gpui_kit::Hsla,
    mono_font: &SharedString,
    on_action: DemoActionHandler,
) -> AnyElement {
    let h_ctx = on_action.clone();
    let h_click = on_action;
    let inner = render_data_row_cells(
        item,
        colors,
        body_px,
        caption_px,
        mono_px,
        badge_radius,
        mono_font,
    );

    let mut row = v_flex()
        .id(("lists-data-row", ix))
        .w_full()
        .h(row_height)
        .min_w(px(0.0))
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .on_click(move |_, window, cx| {
            let msg: SharedString = format!("Selected {} ({})", item.name, item.id).into();
            h_click(DemoAction::ListsRowAction(msg), window, cx);
        })
        .child(inner);

    if show_divider {
        row = row.child(div().mx(px(12.0)).h(px(1.0)).bg(divider_color));
    }

    row.context_menu(move |menu, _, _| populate_row_context_menu(menu, item, h_ctx.clone()))
        .into_any_element()
}

fn render_data_row_cells(
    item: DataRowItem,
    colors: &norel_design::ColorRoles,
    body_px: gpui_kit::Pixels,
    caption_px: gpui_kit::Pixels,
    mono_px: gpui_kit::Pixels,
    badge_radius: gpui_kit::Pixels,
    mono_font: &SharedString,
) -> Div {
    let (status_bg, status_fg) = status_pill_colors(item.status, colors);

    h_flex()
        .flex_1()
        .w_full()
        .min_w(px(0.0))
        .px(px(12.0))
        .gap(px(8.0))
        .items_center()
        .child(
            v_flex()
                .flex_1()
                .min_w(px(0.0))
                .gap(px(1.0))
                .child(
                    div()
                        .text_size(body_px)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgba_hsla(colors.on_surface))
                        .truncate()
                        .child(item.name),
                )
                .child(
                    div()
                        .text_size(caption_px)
                        .text_color(rgba_hsla(colors.on_surface_muted))
                        .truncate()
                        .child(item.detail),
                ),
        )
        .child(
            div()
                .w(px(78.0))
                .flex_shrink_0()
                .text_size(caption_px)
                .text_color(rgba_hsla(colors.on_surface_muted))
                .truncate()
                .child(item.category),
        )
        .child(
            div().w(px(70.0)).flex_shrink_0().child(
                div()
                    .px(px(6.0))
                    .py(px(2.0))
                    .rounded(badge_radius)
                    .bg(rgba_hsla(status_bg))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgba_hsla(status_fg))
                            .truncate()
                            .child(item.status.label()),
                    ),
            ),
        )
        .child(
            div()
                .w(px(76.0))
                .flex_shrink_0()
                .text_right()
                .text_size(mono_px)
                .font_family(mono_font.clone())
                .text_color(rgba_hsla(colors.on_surface_muted))
                .truncate()
                .child(item.budget_label),
        )
}

fn populate_row_context_menu(
    menu: gpui_kit::component::menu::PopupMenu,
    item: DataRowItem,
    on_action: DemoActionHandler,
) -> gpui_kit::component::menu::PopupMenu {
    let h_inspect = on_action.clone();
    let h_copy = on_action.clone();
    let h_pin = on_action;
    menu.label(format!("{} · {}", item.name, item.id))
        .item(
            PopupMenuItem::new("Inspect Component Spec")
                .icon(IconName::Info)
                .on_click(move |_, window, cx| {
                    let msg: SharedString = format!("ContextMenu: inspected {}", item.name).into();
                    h_inspect(DemoAction::ListsRowAction(msg), window, cx);
                }),
        )
        .item(
            PopupMenuItem::new(format!("Copy Identifier ({})", item.id))
                .icon(IconName::Copy)
                .on_click(move |_, window, cx| {
                    let msg: SharedString =
                        format!("ContextMenu: copied {} ({})", item.id, item.name).into();
                    h_copy(DemoAction::ListsRowAction(msg), window, cx);
                }),
        )
        .separator()
        .item(
            PopupMenuItem::new(format!("Pin {} ({})", item.category, item.budget_label))
                .icon(IconName::Star)
                .on_click(move |_, window, cx| {
                    let msg: SharedString =
                        format!("ContextMenu: pinned {} [{}]", item.name, item.budget_label).into();
                    h_pin(DemoAction::ListsRowAction(msg), window, cx);
                }),
        )
}

const fn status_pill_colors(
    status: ComponentTierStatus,
    colors: &norel_design::ColorRoles,
) -> (norel_design::RgbaColor, norel_design::RgbaColor) {
    match status {
        ComponentTierStatus::Active => (colors.primary_container, colors.on_primary_container),
        ComponentTierStatus::ZeroCpu => (colors.success_container, colors.on_success_container),
        ComponentTierStatus::Guarded => (colors.warning_container, colors.on_warning_container),
        ComponentTierStatus::Stable => (
            colors.surfaces.surface_container_high,
            colors.on_surface_muted,
        ),
    }
}
