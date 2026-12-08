//! Adaptive multi-style tab bar ([`NorelTabs`]) with layout-driven indicators, automatic
//! wrapping (`.flex_wrap()`), optional icons/badges, and zero permanent rounded overflow clipping.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Refineable as _, RenderOnce, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::spec::{NorelScope, SurfaceLevel};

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

impl NorelTabItem {
    /// Creates an enabled tab item with `id` and `label`.
    #[must_use]
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            badge: None,
            disabled: false,
        }
    }

    /// Attaches an optional leading icon.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Attaches an optional inline badge string (e.g., item count).
    #[must_use]
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Marks this tab item as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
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
        Self {
            id: id.into(),
            items,
            active_id: active_id.into(),
            tab_style: TabStyle::default(),
            size: NorelButtonSize::default(),
            scope: None,
            on_select: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the explicit [`TabStyle`] (defaults to [`TabStyle::Auto`]).
    #[must_use]
    pub fn tab_style(mut self, style: TabStyle) -> Self {
        self.tab_style = style;
        self
    }

    /// Sets tab height and typography scale via [`NorelButtonSize`].
    #[must_use]
    pub fn size(mut self, size: NorelButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Applies an explicit local [`NorelScope`] override.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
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
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let translucent =
            scoped_surface_bg(&preset, self.scope.as_ref(), SurfaceLevel::Default, cx).a < 255;
        let heading_font = scoped_heading_font(&preset, cx);
        let card_style = resolve_card_style(self.scope.as_ref(), &preset.style);
        let metrics = resolve_tab_metrics(self.size, &preset, self.scope.as_ref());
        let visual = resolve_tabs_visual(
            self.tab_style,
            card_style,
            &preset.style,
            self.scope.as_ref(),
            translucent,
        );
        let layout_key =
            ((visual.resolved as u64) << 16) | ((card_style as u64) << 8) | (self.size as u64);
        let (book, gliding) = sample_horizontal_glide(
            &self.id,
            &self.active_id,
            layout_key,
            preset.motion.spring_move,
            window,
            cx,
        );
        let show_settled = gliding.is_none();

        let mut bar = div()
            .id(self.id.clone())
            .relative()
            .w_full()
            .min_w(px(0.0))
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .p(px(visual.track_pad))
            .gap(px(visual.track_gap))
            .rounded(px(visual.track_radius))
            .bg(visual.track_bg)
            .when_some(visual.track_border, |d, (w, c)| {
                d.border(px(w)).border_color(c)
            })
            .when_some(visual.track_bottom_rule, |d, (w, c)| {
                d.border_b(px(w)).border_color(c)
            })
            .when(!visual.track_shadows.is_empty(), |d| {
                d.shadow(visual.track_shadows.clone())
            })
            .child(stack_bounds_observer(Rc::clone(&book)))
            .when_some(gliding, |d, rect| d.child(render_tab_glide(rect, &visual)));

        for (idx, item) in self.items.into_iter().enumerate() {
            let active = item.id == self.active_id;
            bar = bar.child(render_tab_item(
                &self.id,
                idx,
                item,
                active,
                show_settled,
                metrics,
                &visual,
                &heading_font,
                &book,
                &self.on_select,
            ));
        }

        bar.style().refine(&self.style);
        bar
    }
}

fn render_tab_glide(rect: RelativeSlot, v: &TabsVisual) -> AnyElement {
    apply_active_tab(
        div()
            .absolute()
            .left(px(rect.x))
            .top(px(rect.y))
            .w(px(rect.width))
            .h(px(rect.height))
            .rounded(px(v.item_radius)),
        v,
    )
    .when_some(v.active_top_rim, |d, rim| {
        d.child(tab_rim_overlay((v.item_radius - 1.0).max(0.0), rim))
    })
    .child(request_glide_frame())
    .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_tab_item(
    parent_id: &ElementId,
    idx: usize,
    item: NorelTabItem,
    active: bool,
    show_settled: bool,
    metrics: TabMetrics,
    v: &TabsVisual,
    heading_font: &SharedString,
    book: &Rc<RefCell<NavBoundsBook>>,
    on_select: &Option<TabSelectHandler>,
) -> AnyElement {
    let fg = if active { v.active_fg } else { v.inactive_fg };
    let weight = if active {
        v.active_weight
    } else {
        FontWeight::NORMAL
    };
    let (hover_bg, hover_fg) = (v.hover_bg, v.hover_fg);
    let tab_id = item.id.clone();
    let cb = on_select.clone();
    let elem_id = (parent_id.clone(), SharedString::from(format!("tab-{idx}")));
    let bottom_bar_mode = matches!(v.resolved, TabStyle::Underline | TabStyle::Editorial);
    let pad_x = if v.resolved == TabStyle::Editorial {
        4.0
    } else {
        metrics.pad_x
    };
    let settled_active = active && show_settled;
    let b_all = if settled_active {
        v.active_border.map_or(0.0, |(w, _)| w)
    } else {
        0.0
    };
    let b_bot = if settled_active && v.active_bottom_bar.is_some() {
        (2.0 - b_all).max(0.0)
    } else {
        0.0
    };

    div()
        .id(elem_id)
        .relative()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .gap(px(metrics.gap))
        .h(px(metrics.height))
        .px(px(pad_x))
        .rounded(px(v.item_radius))
        .when(settled_active, |d| apply_active_tab(d, v))
        .when(!settled_active && bottom_bar_mode, |d| d.pb(px(2.0)))
        .when(item.disabled, |d| d.cursor_not_allowed().opacity(0.45))
        .when(!item.disabled, |d| {
            d.cursor_pointer()
                .when(!active, |el| {
                    el.hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                })
                .on_click(move |_, window, cx| {
                    if !active && let Some(handler) = &cb {
                        handler(&tab_id, window, cx);
                    }
                })
        })
        .child(item_bounds_observer(Rc::clone(book), item.id, b_all, b_bot))
        .when_some(active.then_some(v.active_led).flatten(), |d, led| {
            d.child(
                div()
                    .flex_shrink_0()
                    .w(px(4.0))
                    .h(px(4.0))
                    .rounded_full()
                    .bg(led),
            )
        })
        .when_some(item.icon, |d, ic| {
            d.child(Icon::new(ic).size(px(metrics.icon_px)).text_color(fg))
        })
        .child(
            div()
                .when(v.use_heading_font, |d| d.font_family(heading_font.clone()))
                .text_size(px(metrics.font_px))
                .font_weight(weight)
                .text_color(fg)
                .whitespace_nowrap()
                .child(item.label),
        )
        .when_some(item.badge, |d, text| {
            d.child(render_tab_badge(text, active, metrics.font_px, v))
        })
        .when_some(
            settled_active.then_some(v.active_top_rim).flatten(),
            |d, rim| d.child(tab_rim_overlay((v.item_radius - 1.0).max(0.0), rim)),
        )
        .into_any_element()
}

fn apply_active_tab<E: Styled>(el: E, v: &TabsVisual) -> E {
    let mut el = el.bg(v.active_bg);
    if let Some((w, c)) = v.active_border {
        el = el.border(px(w)).border_color(c);
    }
    if let Some(c) = v.active_bottom_bar {
        el = el.border_b_2().border_color(c);
    }
    if !v.active_shadows.is_empty() {
        el = el.shadow(v.active_shadows.clone());
    }
    el
}

fn render_tab_badge(
    badge_text: SharedString,
    active: bool,
    font_px: f32,
    v: &TabsVisual,
) -> AnyElement {
    let (bg, fg) = if active {
        (v.badge_active_bg, v.badge_active_fg)
    } else {
        (v.badge_bg, v.badge_fg)
    };
    div()
        .flex_shrink_0()
        .px(px(5.0))
        .py(px(1.0))
        .rounded(px(v.badge_radius))
        .bg(bg)
        .text_color(fg)
        .text_size(px((font_px - 2.0).max(10.0)))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .child(badge_text)
        .into_any_element()
}

fn tab_rim_overlay(radius: f32, rim: Hsla) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .rounded(px(radius))
        .border_t_1()
        .border_color(rim)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_builders_preserve_items_badges_and_overrides() {
        let item = NorelTabItem::new("files", "Files")
            .icon(IconName::FolderOpen)
            .badge("12")
            .disabled(true);
        assert_eq!(item.id.as_ref(), "files");
        assert_eq!(item.badge.as_deref(), Some("12"));
        assert!(item.icon.is_some() && item.disabled);

        let tabs = NorelTabs::new("tabs-demo", vec![item], "files")
            .tab_style(TabStyle::Pill)
            .size(NorelButtonSize::Small);
        assert_eq!(tabs.tab_style, TabStyle::Pill);
        assert_eq!(tabs.size, NorelButtonSize::Small);
    }
}
