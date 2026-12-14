//! Private track, glide indicator, and item rendering helpers for
//! [`super::NorelSegmentedControl`].

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::component::{Icon, IconName, h_flex};
use gpui_kit::{
    AnyElement, BoxShadow, Div, ElementId, FocusHandle, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement, Role, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled, Toggled, Window, div, prelude::FluentBuilder, px, relative,
};

use crate::a11y_focus::{A11yProps, FocusRingExt as _, RovingSelection};
use crate::indicator_glide::{
    NavBoundsBook, RelativeSlot, item_bounds_observer, request_glide_frame,
};
use crate::segmented_style::{SegmentMetrics, SegmentedVisual};

use super::{NorelSegmentItem, SegmentChangeHandler};

pub(super) const SEGMENT_OBSERVER_BORDERS: (f32, f32) = (0.0, 0.0);
/// Proportional cap multiplier relative to an equal `1 / N` share for compact (`full_width(false)`)
/// multi-item tracks, letting longer labels shrink first before shorter siblings are crushed.
pub(super) const COMPACT_ITEM_MAX_SHARE_FACTOR: f32 = 1.2;
const COMPACT_MIN_PAD_X: f32 = 2.0;

pub(super) type SegCtx<'a> = (
    usize,
    bool,
    SegmentMetrics,
    &'a SegmentedVisual,
    &'a [BoxShadow],
    &'a Rc<RefCell<NavBoundsBook>>,
    &'a Option<SegmentChangeHandler>,
);
pub(super) type SegItemMeta = (ElementId, usize, RovingSelection, bool, bool, bool);

pub(super) fn compact_item_max_width_fraction(total: usize) -> Option<f32> {
    (total > 1).then(|| COMPACT_ITEM_MAX_SHARE_FACTOR / total as f32)
}

pub(super) fn build_segment_track_shell(
    id: ElementId,
    full_width: bool,
    disabled: bool,
    v: &SegmentedVisual,
) -> Stateful<Div> {
    let sh = &v.track_shadows;
    let t = h_flex().id(id).relative().min_w(px(0.0)).max_w_full();
    let t = t
        .when(full_width, Styled::w_full)
        .p(px(v.track_pad))
        .gap(px(v.track_gap));
    t.rounded(px(v.track_radius))
        .bg(v.track_bg)
        .when_some(v.track_border, |d, (w, c)| d.border(px(w)).border_color(c))
        .when_some(v.track_bottom_rule, |d, c| d.border_b_1().border_color(c))
        .when(!sh.is_empty(), |d| d.shadow(sh.clone()))
        .when(disabled, |d| d.opacity(0.48))
}

pub(super) fn render_segment_glide(rect: RelativeSlot, v: &SegmentedVisual) -> AnyElement {
    let rim_r = (v.item_radius - f32::from(u8::from(v.active_border.is_some()))).max(0.0);
    let sh = &v.active_shadows;
    let s = div()
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.width));
    let s = s
        .h(px(rect.height))
        .rounded(px(v.item_radius))
        .bg(v.active_bg);
    apply_segment_active_borders(s.when(!sh.is_empty(), |e| e.shadow(sh.clone())), v)
        .when_some(v.active_top_rim, |d, rim| {
            d.child(top_rim_overlay(rim_r, rim))
        })
        .child(request_glide_frame())
        .into_any_element()
}

pub(super) fn top_rim_overlay(radius: f32, rim: Hsla) -> AnyElement {
    let d = div().absolute().inset_0().rounded(px(radius));
    d.border_t_1().border_color(rim).into_any_element()
}

pub(super) fn build_segment_shell(
    id: ElementId,
    (idx, total): (usize, usize),
    full_width: bool,
    settled: bool,
    m: SegmentMetrics,
    v: &SegmentedVisual,
) -> Stateful<Div> {
    let compact_max = (!full_width)
        .then(|| compact_item_max_width_fraction(total))
        .flatten();
    let r = h_flex().id(id).relative().justify_center().min_w(px(0.0));
    let r = r.h(px(m.item_height)).gap(px(m.gap)).px(px(if full_width {
        m.pad_x
    } else {
        COMPACT_MIN_PAD_X
    }));
    let sh = &v.active_shadows;
    r.rounded(px(v.item_radius))
        .when(v.editorial_inactive_pb, |d| d.pb(px(2.0)))
        .when(full_width, Styled::flex_1)
        .when_some(compact_max, |d, ratio| d.max_w(relative(ratio)))
        .when(idx > 0, |d| {
            d.when_some(v.item_divider, |e, c| e.border_l_1().border_color(c))
        })
        .when(settled, |d| {
            d.bg(v.active_bg)
                .when(!sh.is_empty(), |e| e.shadow(sh.clone()))
        })
}

pub(super) fn segment_item_a11y(
    label: SharedString,
    active: bool,
    idx: usize,
    len: usize,
) -> A11yProps {
    let toggled = [Toggled::False, Toggled::True][usize::from(active)];
    A11yProps {
        role: Some(Role::RadioButton),
        label: Some(label),
        toggled: Some(toggled),
        position: Some((idx + 1, len)),
        ..Default::default()
    }
}

pub(super) fn render_segment_item(
    (len, full_width, metrics, v, ring, book, on_change): SegCtx<'_>,
    (el_id, idx, selection, show_settled, disabled, record_bounds): SegItemMeta,
    item: NorelSegmentItem,
    handle: &FocusHandle,
    window: &Window,
) -> AnyElement {
    let active = selection == RovingSelection::Active;
    let settled = active && show_settled;
    let (hbg, hfg) = (v.hover_bg, v.hover_fg);
    let r = build_segment_shell(el_id, (idx, len), full_width, settled, metrics, v);
    let row = if disabled {
        r.when(handle.is_focused(window), |d| d.track_focus(handle))
            .cursor_not_allowed()
            .opacity(0.48)
    } else {
        let (val, cb) = (item.value.clone(), on_change.clone());
        let base_sh = if settled {
            v.active_shadows.clone()
        } else {
            Vec::new()
        };
        r.track_focus(handle)
            .norel_focus_ring(base_sh, ring.to_vec())
            .cursor_pointer()
            .when(!active, |e| e.hover(move |s| s.bg(hbg).text_color(hfg)))
            .on_click(move |_, w, cx| {
                if selection == RovingSelection::Other
                    && let Some(handler) = &cb
                {
                    handler(&val, w, cx);
                }
            })
    }
    .when(record_bounds, |d| {
        let (ba, bb) = SEGMENT_OBSERVER_BORDERS;
        d.child(item_bounds_observer(Rc::clone(book), item.value, ba, bb))
    });
    let a11y = segment_item_a11y(item.label.clone(), active, idx, len);
    let ov = settled.then(|| render_segment_active_overlay(v)).flatten();
    let row = attach_segment_content(
        a11y.apply(row),
        item.icon,
        item.label,
        (active, full_width),
        metrics,
        v,
    );
    row.when_some(ov, |d, overlay| d.child(overlay))
        .a11y_disabled(disabled)
        .into_any_element()
}

pub(super) fn build_segment_label(
    label: SharedString,
    active: bool,
    m: SegmentMetrics,
    v: &SegmentedVisual,
) -> Div {
    let (fg, wt) = if active {
        (v.active_fg, v.active_weight)
    } else {
        (v.inactive_fg, FontWeight::NORMAL)
    };
    let d = div().min_w(px(0.0)).flex_shrink_1().truncate();
    d.text_size(px(m.font_px))
        .font_weight(wt)
        .text_color(fg)
        .child(label)
}

pub(super) fn build_segment_led(active: bool, color: Hsla) -> Div {
    div()
        .flex_shrink_0()
        .size(px(4.0))
        .rounded_full()
        .when(active, |x| x.bg(color))
}

pub(super) fn compact_content(content: Div, metrics: SegmentMetrics) -> Div {
    // Symmetric margins contribute to natural width, but the centered content can
    // reclaim them before text truncates. The shell keeps a small fixed inset.
    content
        .min_w(px(0.0))
        .max_w_full()
        .flex_shrink_0()
        .mx(px(metrics.pad_x - COMPACT_MIN_PAD_X))
}

fn attach_segment_content(
    mut el: Stateful<Div>,
    icon: Option<IconName>,
    label: SharedString,
    (active, full_width): (bool, bool),
    metrics: SegmentMetrics,
    v: &SegmentedVisual,
) -> Stateful<Div> {
    let fg = if active { v.active_fg } else { v.inactive_fg };
    let icon = icon.map(|ic| {
        Icon::new(ic)
            .flex_shrink_0()
            .size(px(metrics.icon_px))
            .text_color(fg)
    });
    let label = build_segment_label(label, active, metrics, v);
    if let Some(led) = v.active_led {
        if full_width {
            el = el.child(build_segment_led(active, led));
        } else if active {
            // An inset light on the keycap's top edge needs no horizontal slot.
            el = el.child(
                build_segment_led(true, led)
                    .absolute()
                    .top(px(2.0))
                    .w(px(6.0))
                    .h(px(2.0)),
            );
        }
    }
    if full_width {
        return el.when_some(icon, |d, ic| d.child(ic)).child(label);
    }
    let content = match icon {
        Some(ic) => h_flex().gap(px(metrics.gap)).child(ic).child(label),
        None => label,
    };
    el.child(compact_content(content, metrics))
}

fn apply_segment_active_borders<E: Styled + FluentBuilder>(el: E, v: &SegmentedVisual) -> E {
    el.when_some(v.active_border, |e, c| e.border_1().border_color(c))
        .when_some(v.active_bottom_bar, |e, c| e.border_b_2().border_color(c))
}

pub(super) fn render_segment_active_overlay(v: &SegmentedVisual) -> Option<AnyElement> {
    if v.active_border.is_none() && v.active_bottom_bar.is_none() && v.active_top_rim.is_none() {
        return None;
    }
    let rim_r = (v.item_radius - f32::from(u8::from(v.active_border.is_some()))).max(0.0);
    let ov = apply_segment_active_borders(div().absolute().inset_0().rounded(px(v.item_radius)), v);
    Some(
        ov.when_some(v.active_top_rim, |e, rim| {
            e.child(top_rim_overlay(rim_r, rim))
        })
        .into_any_element(),
    )
}
