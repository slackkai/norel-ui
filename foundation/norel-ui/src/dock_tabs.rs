//! Norel tab strip for dock tab groups: six [`TabIndicator`] languages, roving keyboard
//! navigation (`Role::TabList` / `Role::Tab`), drag-and-drop, close buttons and the
//! single-panel title bar.

use gpui_kit::component::IconName;
use gpui_kit::component::dock::{
    AnyDrag, BasePanelView as _, DragPanel, PanelHandle, PanelStyle, TabGroupContext,
};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Div, Empty, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, Keystroke, ParentElement as _, Render, Role,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px, size,
};
use norel_design::preset::DesignPreset;

use crate::a11y_focus::{
    FocusRingExt as _, FocusRingPlacement, RovingAxis, focus_ring_box_shadows, roving_move_for_key,
    roving_step_index, use_keyed_focus_handle,
};
use crate::button::NorelButton;
use crate::dock_skin::NorelDockSettings;
use crate::dock_skin_style::{DockSkinVisual, TabIndicator};
use crate::scope::{scoped_heading_font, scoped_ui_font};
use crate::theme_bridge::color_with_alpha;

/// Tab-shaped chip following the cursor while a panel is dragged.
struct NorelDragPreview {
    title: SharedString,
    v: DockSkinVisual,
}

impl Render for NorelDragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (bg, fg) = active_paint(&self.v);
        let label = div()
            .min_w(px(0.))
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .child(self.title.clone());
        div()
            .flex()
            .items_center()
            .w(px(120.))
            .h(px(28.))
            .px(px(10.))
            .rounded(px(self.v.tab_radius_px.min(14.)))
            .bg(bg.unwrap_or(self.v.strip_bg))
            .text_color(fg)
            .border_1()
            .border_color(self.v.handle_active.1)
            .opacity(0.85)
            .cursor_grab()
            .child(label)
    }
}

/// Active-tab `(background, foreground)` per [`TabIndicator`].
fn active_paint(v: &DockSkinVisual) -> (Option<Hsla>, Hsla) {
    match v.tab {
        TabIndicator::Underline { .. } => (Some(v.group_bg), v.tab_fg),
        TabIndicator::InkBlock { bg, fg }
        | TabIndicator::ReverseVideo { bg, fg }
        | TabIndicator::TonalPill { bg, fg } => (Some(bg), fg),
        TabIndicator::Keycap { bg, .. } | TabIndicator::GlassPill { bg, .. } => {
            (Some(bg), v.tab_fg)
        }
    }
}

const fn is_pill(tab: TabIndicator) -> bool {
    matches!(
        tab,
        TabIndicator::TonalPill { .. } | TabIndicator::GlassPill { .. }
    )
}

/// Absolute full-width hairline pinned to the top (rim) or bottom (underline) edge.
fn edge_line(top: bool, h: f32, color: Hsla) -> Div {
    let d = div().absolute().left_0().right_0().h(px(h)).bg(color);
    if top { d.top_0() } else { d.bottom_0() }
}

/// Renders the tab bar for one dock tab group (`Empty`, title bar, or full tab strip).
pub(crate) fn render_norel_tab_strip(
    group: &TabGroupContext,
    preset: &DesignPreset,
    v: &DockSkinVisual,
    settings: &NorelDockSettings,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let visible: Vec<usize> = group
        .panels()
        .iter()
        .enumerate()
        .filter(|(_, panel)| panel.visible(cx))
        .map(|(ix, _)| ix)
        .collect();
    match visible.as_slice() {
        [] => Empty.into_any_element(),
        [ix] if settings.panel_style() == PanelStyle::Auto => {
            let Some(panel) = group.panels().get(*ix) else {
                return Empty.into_any_element();
            };
            if PanelHandle::of(panel).is_some_and(|h| !h.title_bar(cx)) {
                return Empty.into_any_element();
            }
            render_title_bar(group, *ix, preset, v, window, cx)
        }
        _ => render_tabs(group, &visible, preset, v, settings, window, cx),
    }
}

/// Strip background, bottom rule and 1px specular rim.
fn strip_chrome(el: Stateful<Div>, v: &DockSkinVisual) -> Stateful<Div> {
    el.relative()
        .flex()
        .flex_none()
        .items_center()
        .w_full()
        .min_w(px(0.))
        .h(px(v.strip_height_px))
        .bg(v.strip_bg)
        .text_color(v.tab_fg)
        .when_some(v.strip_rule, |d, (w, c)| d.border_b(px(w)).border_color(c))
        .when_some(v.strip_rim, |d, rim| d.child(edge_line(true, 1.0, rim)))
}

/// `(label element, plain-text accessible label)` for the panel at `ix`.
fn tab_label(
    group: &TabGroupContext,
    ix: usize,
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, SharedString) {
    let Some(panel) = group.panels().get(ix) else {
        return (Empty.into_any_element(), SharedString::default());
    };
    let fallback = SharedString::from(panel.panel_name(cx));
    let handle = PanelHandle::of(panel);
    match (handle.and_then(|h| h.tab_name(cx)), handle) {
        (Some(name), _) => (name.clone().into_any_element(), name),
        (None, Some(h)) => (h.title(window, cx), fallback),
        (None, None) => (fallback.clone().into_any_element(), fallback),
    }
}

fn with_drag(
    el: Stateful<Div>,
    group: &TabGroupContext,
    ix: usize,
    title: SharedString,
    v: DockSkinVisual,
    cx: &App,
) -> Stateful<Div> {
    // A collapsed group is a strip with no content: nothing to rearrange.
    let movable = group.is_draggable() && !group.is_collapsed();
    let drag = movable.then(|| group.drag_panel(ix, cx)).flatten();
    el.when_some(drag, move |d, drag| {
        d.on_drag(drag, move |drag, offset, _, cx| {
            cx.stop_propagation();
            drag.set_drag_offset(offset);
            drag.set_preview_size(size(px(120.), px(28.)));
            let title = title.clone();
            cx.new(|_| NorelDragPreview { title, v })
        })
    })
}

/// Drop handlers: `ix = Some(slot)` inserts before a tab, `None` targets trailing space.
fn with_drop(
    el: Stateful<Div>,
    group: &TabGroupContext,
    ix: Option<usize>,
    hint: Hsla,
) -> Stateful<Div> {
    if !group.is_droppable() {
        return el;
    }
    let (g1, g2) = (group.clone(), group.clone());
    let node = group.node();
    let last = group.panels().len().saturating_sub(1);
    el.drag_over::<DragPanel>(move |s, _, _, _| match ix {
        Some(_) => s.border_l_2().border_color(hint),
        None => s.bg(hint.alpha(0.16)),
    })
    .on_drop(move |d: &DragPanel, w, cx| match ix {
        Some(slot) => g1.drop_panel(d.clone(), Some(slot), true, w, cx),
        None => {
            let slot = (d.source() == node).then_some(last);
            g1.drop_panel(d.clone(), slot, false, w, cx);
        }
    })
    .on_drop(move |i: &AnyDrag, w, cx| g2.drop_item(i.clone(), None, w, cx))
}

/// Paints the active indicator onto one tab.
fn paint_indicator(tab: Stateful<Div>, v: &DockSkinVisual) -> Stateful<Div> {
    let r = px(v.tab_radius_px);
    match v.tab {
        TabIndicator::Underline {
            thickness_px,
            color,
        } => tab.child(edge_line(false, thickness_px, color)),
        TabIndicator::Keycap { lip, rim, .. } => {
            tab.rounded_t(r).border_b_2().border_color(lip).child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_t(r)
                    .border_t_1()
                    .border_color(rim),
            )
        }
        TabIndicator::GlassPill { rim, .. } => tab.rounded(r).border_1().border_color(rim),
        TabIndicator::TonalPill { .. } => tab.rounded(r),
        TabIndicator::InkBlock { .. } | TabIndicator::ReverseVideo { .. } => tab,
    }
}

struct TabCtx<'a> {
    preset: &'a DesignPreset,
    v: &'a DockSkinVisual,
    count: usize,
    close: bool,
}

fn render_tab(
    group: &TabGroupContext,
    ix: usize,
    pos: usize,
    active: bool,
    t: &TabCtx<'_>,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let (st, v) = (&t.preset.style, t.v);
    let (label, text) = tab_label(group, ix, window, cx);
    let idle = (None, v.tab_fg_muted);
    let (bg, fg) = if active { active_paint(v) } else { idle };
    let pill = is_pill(v.tab);
    let h = v.strip_height_px - if pill { 6.0 } else { 0.0 };
    let hover = color_with_alpha(st.colors.on_surface, 0.06);
    let weight = match (active, v.tab) {
        (true, TabIndicator::InkBlock { .. }) => FontWeight::SEMIBOLD,
        (true, _) => FontWeight::MEDIUM,
        _ => FontWeight::NORMAL,
    };
    let mut tab = div()
        .id(("norel-dock-tab", ix))
        .role(Role::Tab)
        .aria_selected(active)
        .aria_position_in_set(pos + 1)
        .aria_size_of_set(t.count)
        .aria_label(text.clone())
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(st.spacing.xs))
        .h(px(h))
        .when(pill, |d| d.mx(px(2.)))
        .px(px(st.spacing.sm))
        .whitespace_nowrap()
        .cursor_pointer()
        .text_color(fg)
        .font_weight(weight)
        .when_some(bg, |d, c| d.bg(c))
        .when(!active, |d| d.hover(move |s| s.bg(hover)))
        .child(label);
    if active {
        tab = paint_indicator(tab, v);
    }
    let panel_id = group.panels().get(ix).map(|p| p.panel_id(cx));
    let closable = panel_id.filter(|id| t.close && group.is_panel_closable(*id, cx));
    if let Some(id) = closable {
        let g = group.clone();
        tab = tab.child(
            NorelButton::new(("norel-dock-close", ix))
                .xsmall()
                .ghost()
                .icon(IconName::Close)
                .text_color(fg)
                .tab_stop(false)
                .aria_label("Close panel")
                .on_click(move |_, w, cx| {
                    cx.stop_propagation();
                    g.close(id, w, cx);
                }),
        );
    }
    let g = group.clone();
    tab = tab.on_click(move |_, w, cx| g.select_tab(ix, w, cx));
    if group.is_collapsed() {
        return tab;
    }
    let tab = with_drag(tab, group, ix, text, *v, cx);
    with_drop(tab, group, Some(ix), v.handle_active.1)
}

/// Resolves the target panel index for a horizontal roving key on the tab strip.
fn next_tab_for_key(visible: &[usize], current: usize, keystroke: &Keystroke) -> Option<usize> {
    let mv = roving_move_for_key(keystroke, RovingAxis::Horizontal)?;
    let next = roving_step_index(current, visible.len(), |_| false, mv, true)?;
    visible.get(next).copied()
}

fn render_tabs(
    group: &TabGroupContext,
    visible: &[usize],
    preset: &DesignPreset,
    v: &DockSkinVisual,
    settings: &NorelDockSettings,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let node = group.node();
    let collapsed = group.is_collapsed();
    let displayed = group.active_panel().map(|p| p.panel_id(cx));
    let active_ix = displayed
        .and_then(|d| group.panels().iter().position(|p| p.panel_id(cx) == d))
        .filter(|_| !collapsed);
    let t = TabCtx {
        preset,
        v,
        count: visible.len(),
        close: settings.close_buttons() && !collapsed,
    };
    let tabs: Vec<Stateful<Div>> = visible
        .iter()
        .enumerate()
        .map(|(pos, &ix)| render_tab(group, ix, pos, Some(ix) == active_ix, &t, window, cx))
        .collect();
    let empty = div().id("norel-dock-tabs-empty").h_full().flex_1();
    let empty = with_drop(empty.min_w(px(16.)), group, None, v.handle_active.1);
    let suffix = group
        .active_panel()
        .and_then(PanelHandle::of)
        .and_then(|h| h.title_suffix(window, cx))
        .map(|el| div().flex_none().px(px(preset.style.spacing.sm)).child(el));
    let focus = use_keyed_focus_handle(("norel-dock-tabs", node.as_u64()), true, window, cx);
    let tab_list_focus = focus.clone();
    let ring = focus_ring_box_shadows(&preset.style, &preset.feedback, FocusRingPlacement::Inset);
    let (keys_group, keys_visible) = (group.clone(), visible.to_vec());
    let current = active_ix
        .and_then(|a| visible.iter().position(|&ix| ix == a))
        .unwrap_or(0);
    strip_chrome(div().id(("norel-dock-tabs", node.as_u64())), v)
        .role(Role::TabList)
        .aria_label("Panels")
        .font_family(scoped_ui_font(preset, cx))
        .text_size(px(preset.style.typography.caption_px))
        .track_focus(&focus)
        .on_key_down(move |ev, w, cx| {
            let Some(ix) = next_tab_for_key(&keys_visible, current, &ev.keystroke) else {
                return;
            };
            cx.stop_propagation();
            keys_group.select_tab(ix, w, cx);
            // Upstream `select_tab` moves focus into the activated panel; keep focus on the
            // tab strip so consecutive Left/Right/Home/End presses keep roving while Tab moves
            // into panel content.
            tab_list_focus.focus(w, cx);
        })
        .norel_focus_ring(Vec::new(), ring)
        .children(tabs)
        .child(empty)
        .children(suffix)
        .into_any_element()
}

fn render_title_bar(
    group: &TabGroupContext,
    ix: usize,
    preset: &DesignPreset,
    v: &DockSkinVisual,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let st = &preset.style;
    let node = group.node();
    let (title, text) = match group.panels().get(ix).and_then(PanelHandle::of) {
        Some(h) => {
            let text = h.tab_name(cx).unwrap_or_else(|| h.panel_name(cx).into());
            (h.title(window, cx), text)
        }
        None => tab_label(group, ix, window, cx),
    };
    let suffix = group
        .panels()
        .get(ix)
        .and_then(PanelHandle::of)
        .and_then(|h| h.title_suffix(window, cx));
    let label = div()
        .id("norel-dock-title-label")
        .flex_1()
        .min_w(px(0.))
        .overflow_hidden()
        .text_ellipsis()
        .whitespace_nowrap()
        .child(title);
    let label = with_drag(label, group, ix, text, *v, cx);
    let weight = [FontWeight::MEDIUM, FontWeight::SEMIBOLD][usize::from(v.serif_title)];
    let bar = strip_chrome(div().id(("norel-dock-title", node.as_u64())), v)
        .gap(px(st.spacing.sm))
        .px(px(st.spacing.md))
        .font_family(scoped_heading_font(preset, cx))
        .text_size(px(st.typography.caption_px))
        .font_weight(weight)
        .child(label)
        .children(suffix);
    with_drop(bar, group, None, v.handle_active.1).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_strip_roving_keys_step_right_then_left_and_leave_tab_unhandled() {
        let visible = [0, 2];
        let right = Keystroke::parse("right").unwrap_or_default();
        let left = Keystroke::parse("left").unwrap_or_default();
        let home = Keystroke::parse("home").unwrap_or_default();
        let end = Keystroke::parse("end").unwrap_or_default();
        let tab = Keystroke::parse("tab").unwrap_or_default();

        assert_eq!(next_tab_for_key(&visible, 0, &right), Some(2));
        assert_eq!(next_tab_for_key(&visible, 1, &left), Some(0));
        assert_eq!(next_tab_for_key(&visible, 1, &home), Some(0));
        assert_eq!(next_tab_for_key(&visible, 0, &end), Some(2));
        assert_eq!(next_tab_for_key(&visible, 0, &tab), None);
    }
}
