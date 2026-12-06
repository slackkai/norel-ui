//! Layout-driven item renderers for [`crate::nav_rail::NorelNavRail`].
//!
//! When settled, active indicators render directly as native flexbox children inside the active
//! row/pill (`0.000px` drift across every DPI scale, font size, locale, and custom row height).

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::component::Icon;
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, Pixels, SharedString, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::nav_rail::NorelNavItem;
use crate::nav_rail_motion::{NavBoundsBook, PRECISION_BAR_WIDTH, slot_bounds_observer};

pub(crate) const SIDEBAR_ROW_GAP: f32 = 3.0;
pub(crate) const TONAL_ITEM_GAP: f32 = 4.0;
pub(crate) const TONAL_PILL_HEIGHT: f32 = 32.0;
pub(crate) const TONAL_PILL_WIDTH: f32 = 56.0;

pub(crate) type NavSelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

#[derive(Clone, Copy)]
pub(crate) struct SidebarRowPalette {
    pub accent: Hsla,
    pub active_bg: Hsla,
    pub hover_bg: Hsla,
    pub fg: Hsla,
    pub muted: Hsla,
    pub row_radius: Pixels,
    pub row_height: Pixels,
    pub bar_height: Pixels,
    pub body_px: Pixels,
    pub compact: bool,
    pub show_settled_bar: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct TonalItemPalette {
    pub active_pill_bg: Hsla,
    pub active_fg: Hsla,
    pub muted: Hsla,
    pub hover_pill: Hsla,
    pub pill_radius: Pixels,
    pub show_settled_pill: bool,
}

pub(crate) fn build_sidebar_rows(
    rail_id: &ElementId,
    items: Vec<NorelNavItem>,
    active_id: &SharedString,
    palette: SidebarRowPalette,
    book: &Rc<RefCell<NavBoundsBook>>,
    on_select: &Option<NavSelectHandler>,
) -> Vec<AnyElement> {
    let mut rows = Vec::with_capacity(items.len() + 4);
    let mut last_section: Option<SharedString> = None;

    for (ix, item) in items.into_iter().enumerate() {
        if !palette.compact
            && let Some(sec) = &item.section
            && last_section.as_ref() != Some(sec)
        {
            let top_pad = if ix == 0 { 2.0 } else { 10.0 };
            rows.push(
                div()
                    .flex_shrink_0()
                    .pt(px(top_pad))
                    .pb(px(4.0))
                    .px(px(10.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(palette.muted)
                    .child(sec.to_uppercase())
                    .into_any_element(),
            );
            last_section = Some(sec.clone());
        }

        let selected = item.id == *active_id;
        rows.push(
            render_sidebar_item(rail_id, item, selected, palette, book, on_select)
                .into_any_element(),
        );
    }

    rows
}

fn render_sidebar_item(
    rail_id: &ElementId,
    item: NorelNavItem,
    selected: bool,
    p: SidebarRowPalette,
    book: &Rc<RefCell<NavBoundsBook>>,
    on_select: &Option<NavSelectHandler>,
) -> impl IntoElement + use<> {
    let item_id = item.id.clone();
    let obs_id = item.id.clone();
    let handler = on_select.clone();

    div()
        .id((rail_id.clone(), item.id.clone()))
        .relative()
        .flex_shrink_0()
        .flex()
        .items_center()
        .when(p.compact, |this| this.justify_center())
        .gap(px(8.0))
        .min_h(p.row_height)
        .py(px(4.0))
        .px(if p.compact { px(0.0) } else { px(10.0) })
        .rounded(p.row_radius)
        .cursor_pointer()
        .text_size(p.body_px)
        .text_color(if selected { p.fg } else { p.muted })
        .when(selected, |this| {
            this.bg(p.active_bg).font_weight(FontWeight::MEDIUM)
        })
        .when(!selected, |this| {
            this.hover(move |s| s.bg(p.hover_bg).text_color(p.fg))
        })
        .child(slot_bounds_observer(Rc::clone(book), obs_id))
        .when(selected && p.show_settled_bar, |this| {
            this.child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .w(px(PRECISION_BAR_WIDTH))
                            .h(p.bar_height)
                            .rounded(px(2.0))
                            .bg(p.accent),
                    ),
            )
        })
        .child(Icon::new(item.icon).size(px(15.0)).text_color(if selected {
            p.accent
        } else {
            p.muted
        }))
        .when(!p.compact, |this| {
            this.child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(item.label),
            )
        })
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            if let Some(cb) = &handler {
                cb(&item_id, window, cx);
            }
        })
}

pub(crate) fn render_tonal_item(
    rail_id: &ElementId,
    item: NorelNavItem,
    selected: bool,
    p: TonalItemPalette,
    book: &Rc<RefCell<NavBoundsBook>>,
    on_select: &Option<NavSelectHandler>,
) -> impl IntoElement + use<> {
    let item_id = item.id.clone();
    let obs_id = item.id.clone();
    let handler = on_select.clone();

    div()
        .id((rail_id.clone(), item.id.clone()))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_start()
        .py(px(4.0))
        .gap(px(4.0))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            if let Some(cb) = &handler {
                cb(&item_id, window, cx);
            }
        })
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .w(px(TONAL_PILL_WIDTH))
                .h(px(TONAL_PILL_HEIGHT))
                .rounded(p.pill_radius)
                .when(selected && p.show_settled_pill, |this| {
                    this.bg(p.active_pill_bg)
                })
                .when(!selected, |this| this.hover(move |s| s.bg(p.hover_pill)))
                .child(slot_bounds_observer(Rc::clone(book), obs_id))
                .child(Icon::new(item.icon).size(px(17.0)).text_color(if selected {
                    p.active_fg
                } else {
                    p.muted
                })),
        )
        .child(
            div()
                .w_full()
                .text_center()
                .text_size(px(11.0))
                .font_weight(if selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if selected { p.active_fg } else { p.muted })
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(item.label),
        )
}
