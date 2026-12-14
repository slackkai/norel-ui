//! Adaptive multi-style tab bar ([`NorelTabs`]) with layout-driven indicators, automatic
//! wrapping (`.flex_wrap()`), optional icons/badges, and zero permanent rounded overflow clipping.

use std::rc::Rc;

use gpui_kit::component::{IconName, h_flex};
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, Orientation, ParentElement as _,
    Refineable as _, RenderOnce, Role, SharedString, StyleRefinement, Styled, Window,
    prelude::FluentBuilder, px,
};
use norel_design::spec::{NorelScope, SurfaceLevel};

use crate::a11y_focus::{
    A11yProps, FocusRingPlacement, RovingAxis, RovingItem, RovingSelectHandler, RovingSelection,
    ScopedItemKeys, attach_roving_key_handler, focus_ring_box_shadows, roving_tab_stop_index,
    use_keyed_focus_handle,
};
use crate::button::NorelButtonSize;
use crate::indicator_glide::{sample_horizontal_glide, stack_bounds_observer};
use crate::scope::{scoped_heading_font, with_scoped_preset};
use crate::tabs_style::{resolve_card_style, resolve_tab_metrics, resolve_tabs_visual};

#[path = "tabs_render.rs"]
mod render;

use render::{render_tab_glide, render_tab_item};

type TabSelectHandler = RovingSelectHandler;

const TAB_ITEM_NS: &str = "norel-tab-item";
const TAB_FOCUS_NS: &str = "norel-tab-focus";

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
    /// Prefer unique IDs. Only the first occurrence displays the selection.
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
        let (metrics, v, hfont, lkey, sp, ring) = with_scoped_preset(sc, cx, |resolved| {
            let p = resolved.preset();
            let tr = resolved.surface_bg(SurfaceLevel::Default).a < 255;
            let card = resolve_card_style(sc, &p.style);
            let m = resolve_tab_metrics(self.size, p, sc);
            let v = resolve_tabs_visual(self.tab_style, card, &p.style, sc, tr);
            let hf = v.use_heading_font.then(|| scoped_heading_font(p, cx));
            let lk = ((v.resolved as u64) << 16) | ((card as u64) << 8) | (self.size as u64);
            let r = focus_ring_box_shadows(&p.style, &p.feedback, FocusRingPlacement::Inset);
            (m, v, hf, lk, p.motion.spring_move, r)
        });
        let (book, gliding) =
            sample_horizontal_glide(&self.id, &self.active_id, lkey, sp, window, cx);
        let total = self.items.len();
        let active_idx = self.items.iter().position(|it| it.id == self.active_id);
        let stop_idx = roving_tab_stop_index(active_idx, total, |i| self.items[i].disabled);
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
        let mut bar = A11yProps {
            role: Some(Role::TabList),
            orientation: Some(Orientation::Horizontal),
            ..Default::default()
        }
        .apply(bar);
        let mut keys = ScopedItemKeys::new(&self.id, TAB_ITEM_NS, TAB_FOCUS_NS, total);
        let mut roving: Vec<RovingItem> = Vec::with_capacity(total);
        let (show_settled, scx, cb) = (
            gliding.is_none(),
            (metrics, &v, ring.as_slice(), hfont.as_ref()),
            (&book, &self.on_select),
        );
        for (idx, item) in self.items.into_iter().enumerate() {
            let (el_id, focus_key, occ) = keys.next_keys(&item.id, &roving, |e| &e.id);
            let handle = use_keyed_focus_handle(focus_key, stop_idx == Some(idx), window, cx);
            let selection = RovingSelection::for_item(&item.id, &self.active_id, occ);
            let (id, disabled) = (item.id.clone(), item.disabled);
            let meta = (el_id, idx, total, selection, show_settled, occ == 0);
            bar = bar.child(render_tab_item(meta, scx, cb, item, (&handle, window)));
            roving.push(RovingItem {
                handle,
                id,
                disabled,
            });
        }
        if !roving.is_empty() {
            let axis = RovingAxis::Horizontal;
            bar = attach_roving_key_handler(
                bar,
                roving,
                active_idx,
                self.active_id,
                axis,
                self.on_select,
            );
        }
        bar.style().refine(&self.style);
        bar
    }
}

#[cfg(test)]
#[path = "tabs_tests.rs"]
mod tests;
