//! Adaptive multi-style tab bar ([`NorelTabs`]) with layout-driven indicators, automatic
//! wrapping (`.flex_wrap()`), optional icons/badges, and zero permanent rounded overflow clipping.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::component::{Icon, IconName, h_flex};
use gpui_kit::{
    AnyElement, App, BoxShadow, Div, ElementId, FocusHandle, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, Orientation, ParentElement as _, Refineable as _,
    RenderOnce, Role, SharedString, Stateful, StatefulInteractiveElement as _, StyleRefinement,
    Styled, Window, div, prelude::FluentBuilder, px,
};
use norel_design::spec::{NorelScope, SurfaceLevel};

use crate::a11y_focus::{
    A11yProps, FocusRingExt as _, FocusRingPlacement, RovingAxis, focus_ring_box_shadows,
    roving_move_for_key, roving_step_index, roving_tab_stop_index, use_keyed_focus_handle,
};
use crate::button::NorelButtonSize;
use crate::indicator_glide::{
    NavBoundsBook, RelativeSlot, item_bounds_observer, request_glide_frame,
    sample_horizontal_glide, stack_bounds_observer,
};
use crate::scope::{resolve_scoped_preset, scoped_heading_font, scoped_surface_bg};
use crate::tabs_style::{
    TabMetrics, TabsVisual, resolve_card_style, resolve_tab_metrics, resolve_tabs_visual,
};

type TabSelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

/// Visual presentation style for [`NorelTabs`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TabStyle {
    /// Adapts automatically to the active preset's `CardStyle`.
    #[default]
    Auto,
    /// Horizontal hairline track with a crisp `2px` active bottom indicator.
    Underline,
    /// Floating pill tabs with tonal/glass active fill and soft hover wash.
    Pill,
    /// Grouped well container with elevated active segment.
    Segmented,
    /// Generous typographic strip using editorial heading font and warm ink underline.
    Editorial,
}

impl TabStyle {
    /// All five tab styles in canonical order.
    pub const ALL: [Self; 5] = [
        Self::Auto,
        Self::Underline,
        Self::Pill,
        Self::Segmented,
        Self::Editorial,
    ];

    /// Short human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Underline => "Underline",
            Self::Pill => "Pill",
            Self::Segmented => "Segmented",
            Self::Editorial => "Editorial",
        }
    }
}

/// Single tab definition inside [`NorelTabs`].
#[derive(Clone)]
pub struct NorelTabItem {
    /// Stable tab identifier passed to `on_select` and compared with `active_id`.
    pub id: SharedString,
    /// Visible tab label.
    pub label: SharedString,
    /// Optional leading icon.
    pub icon: Option<IconName>,
    /// Optional inline counter or status badge text.
    pub badge: Option<SharedString>,
    /// Disables selection for this tab.
    pub disabled: bool,
}

macro_rules! tab_setters {
    ($($(#[$m:meta])* $f:ident($a:ident: $t:ty) => $field:ident = $val:expr;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(mut self, $a: $t) -> Self { self.$field = $val; self })*
    };
}

impl NorelTabItem {
    /// Creates an enabled tab item with `id` and `label`.
    #[must_use]
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        let (id, label) = (id.into(), label.into());
        Self {
            id,
            label,
            icon: None,
            badge: None,
            disabled: false,
        }
    }

    tab_setters! {
        /// Attaches an optional leading icon.
        icon(icon: IconName) => icon = Some(icon);
        /// Attaches an optional inline badge string (e.g., item count).
        badge(badge: impl Into<SharedString>) => badge = Some(badge.into());
        /// Marks this tab item as disabled.
        disabled(disabled: bool) => disabled = disabled;
    }
}

/// Wrapping, layout-driven tab bar supporting `Auto`, `Underline`, `Pill`, `Segmented`, and
/// `Editorial` styles across all six design languages with zero rounded overflow clipping.
#[derive(IntoElement)]
pub struct NorelTabs {
    id: ElementId,
    items: Vec<NorelTabItem>,
    active_id: SharedString,
    tab_style: TabStyle,
    size: NorelButtonSize,
    scope: Option<NorelScope>,
    on_select: Option<TabSelectHandler>,
    style: StyleRefinement,
}

impl NorelTabs {
    /// Creates a new tab bar keyed by `id` with `items` and the currently active `active_id`.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        items: Vec<NorelTabItem>,
        active_id: impl Into<SharedString>,
    ) -> Self {
        let (id, active_id) = (id.into(), active_id.into());
        Self {
            id,
            items,
            active_id,
            tab_style: TabStyle::default(),
            size: NorelButtonSize::default(),
            scope: None,
            on_select: None,
            style: StyleRefinement::default(),
        }
    }

    tab_setters! {
        /// Sets the explicit [`TabStyle`] (defaults to [`TabStyle::Auto`]).
        tab_style(style: TabStyle) => tab_style = style;
        /// Sets tab height and typography scale via [`NorelButtonSize`].
        size(size: NorelButtonSize) => size = size;
        /// Applies an explicit local [`NorelScope`] override.
        scope(scope: NorelScope) => scope = Some(scope);
    }

    /// Registers a selection callback invoked when a different enabled tab is clicked.
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl Styled for NorelTabs {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let sc = self.scope.as_ref();
        let preset = resolve_scoped_preset(sc, cx);
        let tr = scoped_surface_bg(&preset, sc, SurfaceLevel::Default, cx).a < 255;
        let hfont = scoped_heading_font(&preset, cx);
        let card = resolve_card_style(sc, &preset.style);
        let metrics = resolve_tab_metrics(self.size, &preset, sc);
        let v = resolve_tabs_visual(self.tab_style, card, &preset.style, sc, tr);
        let lkey = ((v.resolved as u64) << 16) | ((card as u64) << 8) | (self.size as u64);
        let sp = preset.motion.spring_move;
        let (book, gliding) =
            sample_horizontal_glide(&self.id, &self.active_id, lkey, sp, window, cx);
        let ring =
            focus_ring_box_shadows(&preset.style, &preset.feedback, FocusRingPlacement::Inset);
        let active_idx = self.items.iter().position(|it| it.id == self.active_id);
        let disabled: Vec<bool> = self.items.iter().map(|it| it.disabled).collect();
        let stop_idx = roving_tab_stop_index(active_idx, self.items.len(), |i| disabled[i]);
        let mut handles = Vec::with_capacity(self.items.len());
        for ix in 0..self.items.len() {
            let k = (self.id.clone(), format!("tab-focus-{ix}"));
            handles.push(use_keyed_focus_handle(k, stop_idx == Some(ix), window, cx));
        }
        let ids: Vec<SharedString> = self.items.iter().map(|it| it.id.clone()).collect();
        let sh = &v.track_shadows;
        let bar = h_flex()
            .id(self.id.clone())
            .relative()
            .w_full()
            .min_w(px(0.0))
            .flex_wrap();
        let bar = bar
            .p(px(v.track_pad))
            .gap(px(v.track_gap))
            .rounded(px(v.track_radius))
            .bg(v.track_bg);
        let bar = bar
            .when_some(v.track_border, |d, (w, c)| d.border(px(w)).border_color(c))
            .when_some(v.track_bottom_rule, |d, (w, c)| {
                d.border_b(px(w)).border_color(c)
            })
            .when(!sh.is_empty(), |d| d.shadow(sh.clone()))
            .child(stack_bounds_observer(Rc::clone(&book)))
            .when_some(gliding, |d, rect| d.child(render_tab_glide(rect, &v)));
        let orient = Some(Orientation::Horizontal);
        let a11y = A11yProps {
            role: Some(Role::TabList),
            orientation: orient,
            ..Default::default()
        };
        let mut bar = a11y.apply(bar);
        if !self.items.is_empty() {
            let keys = (handles.clone(), ids, disabled);
            let sel = (active_idx, self.active_id.clone());
            bar = attach_tab_roving_keys(bar, keys, sel, self.on_select.clone());
        }
        let (total, settled) = (self.items.len(), gliding.is_none());
        let scx = (metrics, &v, ring.as_slice(), &hfont);
        let cb = (&book, &self.on_select);
        for (idx, (item, handle)) in self.items.into_iter().zip(handles).enumerate() {
            let meta = (&self.id, idx, total, item.id == self.active_id, settled);
            bar = bar.child(render_tab_item(meta, scx, cb, item, (handle, window)));
        }
        bar.style().refine(&self.style);
        bar
    }
}

type TabKeyData = (Vec<FocusHandle>, Vec<SharedString>, Vec<bool>);

fn attach_tab_roving_keys(
    bar: Stateful<Div>,
    (handles, ids, disabled): TabKeyData,
    (active_idx, current_active): (Option<usize>, SharedString),
    on_select: Option<TabSelectHandler>,
) -> Stateful<Div> {
    bar.on_key_down(move |ev, win, cx| {
        let Some(mv) = roving_move_for_key(&ev.keystroke, RovingAxis::Horizontal) else {
            return;
        };
        let cur = handles
            .iter()
            .position(|h| h.is_focused(win))
            .or(active_idx)
            .unwrap_or(0);
        let Some(next) = roving_step_index(cur, ids.len(), |i| disabled[i], mv, true) else {
            return;
        };
        handles[next].focus(win, cx);
        if let Some(cb) = &on_select
            && ids[next] != current_active
        {
            cb(&ids[next], win, cx);
        }
        cx.stop_propagation();
    })
}

fn render_tab_glide(rect: RelativeSlot, v: &TabsVisual) -> AnyElement {
    let s = div()
        .absolute()
        .left(px(rect.x))
        .top(px(rect.y))
        .w(px(rect.width))
        .h(px(rect.height));
    apply_active_tab(s.rounded(px(v.item_radius)), v)
        .when_some(v.active_top_rim, |d, rim| {
            d.child(tab_rim_overlay((v.item_radius - 1.0).max(0.0), rim))
        })
        .child(request_glide_frame())
        .into_any_element()
}

fn render_tab_item(
    (parent_id, idx, total, active, show_settled): (&ElementId, usize, usize, bool, bool),
    (m, v, ring, heading_font): (TabMetrics, &TabsVisual, &[BoxShadow], &SharedString),
    (book, on_select): (&Rc<RefCell<NavBoundsBook>>, &Option<TabSelectHandler>),
    item: NorelTabItem,
    (handle, window): (FocusHandle, &Window),
) -> AnyElement {
    let (hbg, hfg, tab_id, cb) = (v.hover_bg, v.hover_fg, item.id.clone(), on_select.clone());
    let bottom_bar = matches!(v.resolved, TabStyle::Underline | TabStyle::Editorial);
    let pad_x = [m.pad_x, 4.0][usize::from(v.resolved == TabStyle::Editorial)];
    let settled = active && show_settled;
    let b_all = v.active_border.map_or(0.0, |(w, _)| w) * f32::from(u8::from(settled));
    let b_bot =
        f32::from(u8::from(settled && v.active_bottom_bar.is_some())) * (2.0 - b_all).max(0.0);
    let base_sh = if settled {
        v.active_shadows.clone()
    } else {
        vec![]
    };
    let id = (parent_id.clone(), format!("tab-{idx}"));
    let t = h_flex()
        .id(id)
        .relative()
        .justify_center()
        .flex_shrink_0()
        .gap(px(m.gap));
    let t = t.h(px(m.height)).px(px(pad_x)).rounded(px(v.item_radius));
    let t = t
        .when(settled, |d| apply_active_tab(d, v))
        .when(!settled && bottom_bar, |d| d.pb(px(2.0)));
    let obs = item_bounds_observer(Rc::clone(book), item.id, b_all, b_bot);
    let tab = if item.disabled {
        t.when(handle.is_focused(window), |d| d.track_focus(&handle))
            .cursor_not_allowed()
            .opacity(0.45)
    } else {
        t.track_focus(&handle)
            .norel_focus_ring(base_sh, ring.to_vec())
            .cursor_pointer()
            .when(!active, |e| e.hover(move |s| s.bg(hbg).text_color(hfg)))
            .on_click(move |_, w, cx| {
                if !active && let Some(handler) = &cb {
                    handler(&tab_id, w, cx);
                }
            })
    }
    .child(obs);
    let lbl = item.label.clone();
    let tab = attach_tab_content(
        tab,
        item.icon,
        item.label,
        item.badge,
        (active, settled),
        (m, v, heading_font),
    );
    let a11y = A11yProps {
        role: Some(Role::Tab),
        label: Some(lbl),
        selected: Some(active),
        position: Some((idx + 1, total)),
        ..Default::default()
    };
    a11y.apply(tab)
        .a11y_disabled(item.disabled)
        .into_any_element()
}

fn attach_tab_content(
    el: Stateful<Div>,
    icon: Option<IconName>,
    label: SharedString,
    badge: Option<SharedString>,
    (active, settled): (bool, bool),
    (m, v, heading_font): (TabMetrics, &TabsVisual, &SharedString),
) -> Stateful<Div> {
    let fg = if active { v.active_fg } else { v.inactive_fg };
    let wt = if active {
        v.active_weight
    } else {
        FontWeight::NORMAL
    };
    let t = div()
        .when(v.use_heading_font, |d| d.font_family(heading_font.clone()))
        .text_size(px(m.font_px));
    let text = t
        .font_weight(wt)
        .text_color(fg)
        .whitespace_nowrap()
        .child(label);
    let (led, rim) = (
        active.then_some(v.active_led).flatten(),
        settled.then_some(v.active_top_rim).flatten(),
    );
    el.when_some(led, |d, c| {
        d.child(div().flex_shrink_0().size(px(4.0)).rounded_full().bg(c))
    })
    .when_some(icon, |d, ic| {
        d.child(Icon::new(ic).size(px(m.icon_px)).text_color(fg))
    })
    .child(text)
    .when_some(badge, |d, txt| {
        d.child(render_tab_badge(txt, active, m.font_px, v))
    })
    .when_some(rim, |d, c| {
        d.child(tab_rim_overlay((v.item_radius - 1.0).max(0.0), c))
    })
}

fn apply_active_tab<E: Styled + FluentBuilder>(el: E, v: &TabsVisual) -> E {
    let sh = &v.active_shadows;
    el.bg(v.active_bg)
        .when_some(v.active_border, |e, (w, c)| e.border(px(w)).border_color(c))
        .when_some(v.active_bottom_bar, |e, c| e.border_b_2().border_color(c))
        .when(!sh.is_empty(), |e| e.shadow(sh.clone()))
}

fn render_tab_badge(text: SharedString, active: bool, font_px: f32, v: &TabsVisual) -> AnyElement {
    let (bg, fg) = if active {
        (v.badge_active_bg, v.badge_active_fg)
    } else {
        (v.badge_bg, v.badge_fg)
    };
    let sz = px((font_px - 2.0).max(10.0));
    div()
        .flex_shrink_0()
        .px(px(5.0))
        .py(px(1.0))
        .rounded(px(v.badge_radius))
        .bg(bg)
        .text_color(fg)
        .text_size(sz)
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .child(text)
        .into_any_element()
}

fn tab_rim_overlay(radius: f32, rim: Hsla) -> AnyElement {
    let d = div().absolute().inset_0().rounded(px(radius));
    d.border_t_1().border_color(rim).into_any_element()
}

#[cfg(test)]
#[path = "tabs_tests.rs"]
mod tests;
