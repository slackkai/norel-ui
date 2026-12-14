//! Private glide indicator, tab shell, and badge rendering helpers for [`super::NorelTabs`].

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::component::{Icon, IconName, h_flex};
use gpui_kit::{
    AnyElement, BoxShadow, Div, ElementId, FocusHandle, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, Role, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled, Window, div, prelude::FluentBuilder, px, relative,
};

use crate::a11y_focus::{A11yProps, FocusRingExt as _, RovingSelection};
use crate::indicator_glide::{
    NavBoundsBook, RelativeSlot, item_bounds_observer, request_glide_frame,
};
use crate::tabs_style::{TabMetrics, TabsVisual};

use super::{NorelTabItem, TabSelectHandler, TabStyle};

pub(super) const TAB_OBSERVER_BORDERS: (f32, f32) = (0.0, 0.0);
/// Relative upper bound for inline tab badges inside a tab shell so long badge text truncates
/// internally instead of crushing the tab title or overflowing the tab bar.
pub(super) const TAB_BADGE_MAX_WIDTH_RATIO: f32 = 0.45;

pub(super) type TabItemMeta = (ElementId, usize, usize, RovingSelection, bool, bool);

pub(super) fn render_tab_glide(rect: RelativeSlot, v: &TabsVisual) -> AnyElement {
    let rim_r = (v.item_radius - v.active_border.map_or(0.0, |(w, _)| w)).max(0.0);
    let s = div().absolute().left(px(rect.x)).top(px(rect.y));
    let s = s
        .w(px(rect.width))
        .h(px(rect.height))
        .rounded(px(v.item_radius))
        .bg(v.active_bg);
    let s = s.when(!v.active_shadows.is_empty(), |e| {
        e.shadow(v.active_shadows.clone())
    });
    apply_tab_active_borders(s, v)
        .when_some(v.active_top_rim, |d, rim| {
            d.child(tab_rim_overlay(rim_r, rim))
        })
        .child(request_glide_frame())
        .into_any_element()
}

pub(super) fn build_tab_shell(
    id: ElementId,
    m: TabMetrics,
    v: &TabsVisual,
    settled: bool,
) -> Stateful<Div> {
    let pad_x = [m.pad_x, 4.0][usize::from(v.resolved == TabStyle::Editorial)];
    let t = h_flex()
        .id(id)
        .relative()
        .justify_center()
        .min_w(px(0.0))
        .max_w_full();
    let t = t
        .gap(px(m.gap))
        .h(px(m.height))
        .px(px(pad_x))
        .rounded(px(v.item_radius));
    t.when(v.active_bottom_bar.is_some(), |d| d.pb(px(2.0)))
        .when(settled, |d| {
            d.bg(v.active_bg).when(!v.active_shadows.is_empty(), |e| {
                e.shadow(v.active_shadows.clone())
            })
        })
}

pub(super) fn tab_item_a11y(
    label: SharedString,
    active: bool,
    idx: usize,
    total: usize,
) -> A11yProps {
    A11yProps {
        role: Some(Role::Tab),
        label: Some(label),
        selected: Some(active),
        position: Some((idx + 1, total)),
        ..Default::default()
    }
}

pub(super) fn render_tab_item(
    (el_id, idx, total, selection, show_settled, record_bounds): TabItemMeta,
    (m, v, ring, heading_font): (TabMetrics, &TabsVisual, &[BoxShadow], Option<&SharedString>),
    (book, on_select): (&Rc<RefCell<NavBoundsBook>>, &Option<TabSelectHandler>),
    item: NorelTabItem,
    (handle, window): (&FocusHandle, &Window),
) -> AnyElement {
    let active = selection == RovingSelection::Active;
    let settled = active && show_settled;
    let (hbg, hfg) = (v.hover_bg, v.hover_fg);
    let t = build_tab_shell(el_id, m, v, settled);
    let tab = if item.disabled {
        t.when(handle.is_focused(window), |d| d.track_focus(handle))
            .cursor_not_allowed()
            .opacity(0.45)
    } else {
        let (tab_id, cb) = (item.id.clone(), on_select.clone());
        let base_sh = if settled {
            v.active_shadows.clone()
        } else {
            Vec::new()
        };
        t.track_focus(handle)
            .norel_focus_ring(base_sh, ring.to_vec())
            .cursor_pointer()
            .when(!active, |e| e.hover(move |s| s.bg(hbg).text_color(hfg)))
            .on_click(move |_, w, cx| {
                if selection == RovingSelection::Other
                    && let Some(handler) = &cb
                {
                    handler(&tab_id, w, cx);
                }
            })
    }
    .when(record_bounds, |d| {
        let (ba, bb) = TAB_OBSERVER_BORDERS;
        d.child(item_bounds_observer(Rc::clone(book), item.id, ba, bb))
    });
    let a11y = tab_item_a11y(item.label.clone(), active, idx, total);
    let content = (item.icon, item.label, item.badge);
    let tab = attach_tab_content(tab, content, (active, settled), (m, v, heading_font));
    a11y.apply(tab)
        .a11y_disabled(item.disabled)
        .into_any_element()
}

pub(super) fn build_tab_label(
    label: SharedString,
    active: bool,
    m: TabMetrics,
    v: &TabsVisual,
    heading_font: Option<&SharedString>,
) -> Div {
    let (fg, wt) = if active {
        (v.active_fg, v.active_weight)
    } else {
        (v.inactive_fg, FontWeight::NORMAL)
    };
    let d = div().min_w(px(0.0)).flex_shrink_1().truncate();
    d.when_some(heading_font, |el, f| el.font_family(f.clone()))
        .text_size(px(m.font_px))
        .font_weight(wt)
        .text_color(fg)
        .child(label)
}

pub(super) fn build_tab_led(active: bool, color: Hsla) -> Div {
    let dot = div().flex_shrink_0().size(px(4.0)).rounded_full();
    dot.when(active, |x| x.bg(color))
}

fn attach_tab_content(
    el: Stateful<Div>,
    (icon, label, badge): (Option<IconName>, SharedString, Option<SharedString>),
    (active, settled): (bool, bool),
    (m, v, heading_font): (TabMetrics, &TabsVisual, Option<&SharedString>),
) -> Stateful<Div> {
    let fg = if active { v.active_fg } else { v.inactive_fg };
    let ov = settled.then(|| render_tab_active_overlay(v)).flatten();
    el.when_some(v.active_led, |d, c| d.child(build_tab_led(active, c)))
        .when_some(icon, |d, ic| {
            let ic = Icon::new(ic).flex_shrink_0().size(px(m.icon_px));
            d.child(ic.text_color(fg))
        })
        .child(build_tab_label(label, active, m, v, heading_font))
        .when_some(badge, |d, txt| {
            d.child(render_tab_badge(txt, active, m.font_px, v))
        })
        .when_some(ov, |d, overlay| d.child(overlay))
}

fn apply_tab_active_borders<E: Styled + FluentBuilder>(el: E, v: &TabsVisual) -> E {
    el.when_some(v.active_border, |e, (w, c)| e.border(px(w)).border_color(c))
        .when_some(v.active_bottom_bar, |e, c| e.border_b_2().border_color(c))
}

pub(super) fn render_tab_active_overlay(v: &TabsVisual) -> Option<AnyElement> {
    if v.active_border.is_none() && v.active_bottom_bar.is_none() && v.active_top_rim.is_none() {
        return None;
    }
    let rim_r = (v.item_radius - v.active_border.map_or(0.0, |(w, _)| w)).max(0.0);
    let ov = apply_tab_active_borders(div().absolute().inset_0().rounded(px(v.item_radius)), v);
    Some(
        ov.when_some(v.active_top_rim, |e, rim| {
            e.child(tab_rim_overlay(rim_r, rim))
        })
        .into_any_element(),
    )
}

pub(super) fn build_tab_badge_label(
    text: SharedString,
    active: bool,
    font_px: f32,
    v: &TabsVisual,
) -> Div {
    let fg = if active {
        v.badge_active_fg
    } else {
        v.badge_fg
    };
    div()
        .min_w(px(0.0))
        .max_w_full()
        .flex_shrink_1()
        .truncate()
        .text_color(fg)
        .text_size(px((font_px - 2.0).max(10.0)))
        .font_weight(FontWeight::MEDIUM)
        .child(text)
}

pub(super) fn build_tab_badge(
    text: SharedString,
    active: bool,
    font_px: f32,
    v: &TabsVisual,
) -> Div {
    let bg = if active {
        v.badge_active_bg
    } else {
        v.badge_bg
    };
    h_flex()
        .justify_center()
        .flex_shrink_1()
        .max_w(relative(TAB_BADGE_MAX_WIDTH_RATIO))
        .px(px(5.0))
        .py(px(1.0))
        .rounded(px(v.badge_radius))
        .bg(bg)
        .child(build_tab_badge_label(text, active, font_px, v))
}

fn render_tab_badge(text: SharedString, active: bool, font_px: f32, v: &TabsVisual) -> AnyElement {
    build_tab_badge(text, active, font_px, v).into_any_element()
}

fn tab_rim_overlay(radius: f32, rim: Hsla) -> AnyElement {
    let d = div().absolute().inset_0().rounded(px(radius));
    d.border_t_1().border_color(rim).into_any_element()
}
