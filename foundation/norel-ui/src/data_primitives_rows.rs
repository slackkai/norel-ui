//! Wrapping hierarchical breadcrumb bar ([`NorelBreadcrumb`], [`NorelBreadcrumbItem`]) and
//! re-export of 8-language interactive list row ([`NorelListRow`]).

#[path = "data_primitives_list_row.rs"]
mod list_row;

pub use list_row::NorelListRow;

use std::rc::Rc;

use gpui_kit::component::{Icon, IconName, h_flex};
use gpui_kit::{
    App, BoxShadow, Div, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Refineable as _, RenderOnce, Role, SharedString, Stateful,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::{CardStyle, NorelScope};

use crate::a11y_focus::{
    A11yProps, FocusRingExt as _, FocusRingPlacement, ScopedItemKeys, SuppressMouseFocusExt as _,
    focus_ring_box_shadows, use_keyed_focus_handle,
};
use crate::data_primitives_style::resolve_card_style;
use crate::scope::{ScopedDesign, scoped_ui_font, with_scoped_preset};
use crate::theme_bridge::{color_with_alpha, norel_mono_font, rgba_to_hsla};

type BreadcrumbSelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

pub(crate) const CRUMB_ITEM_NS: &str = "norel-crumb-item";
pub(crate) const CRUMB_FOCUS_NS: &str = "norel-crumb-focus";

/// Single segment inside a [`NorelBreadcrumb`] trail.
#[derive(Clone)]
pub struct NorelBreadcrumbItem {
    /// Identifier passed to [`NorelBreadcrumb::on_select`] when clicked.
    pub id: SharedString,
    /// Human-readable segment label.
    pub label: SharedString,
    /// Optional leading icon.
    pub icon: Option<IconName>,
}

impl NorelBreadcrumbItem {
    /// Creates a new breadcrumb segment with `id` and `label`.
    #[must_use]
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
        }
    }

    /// Attaches an optional leading icon to this breadcrumb segment.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// Wrapping hierarchical breadcrumb bar (`.flex_wrap()` guarantees zero clipping at narrow widths).
#[derive(IntoElement)]
pub struct NorelBreadcrumb {
    id: ElementId,
    items: Vec<NorelBreadcrumbItem>,
    separator: SharedString,
    scope: Option<NorelScope>,
    on_select: Option<BreadcrumbSelectHandler>,
    style: StyleRefinement,
}

impl NorelBreadcrumb {
    /// Creates a new breadcrumb trail keyed by `id` with default separator `"/"`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, items: Vec<NorelBreadcrumbItem>) -> Self {
        Self {
            id: id.into(),
            items,
            separator: SharedString::from("/"),
            scope: None,
            on_select: None,
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the separator string rendered between segments (default `"/"`).
    #[must_use]
    pub fn separator(mut self, separator: impl Into<SharedString>) -> Self {
        self.separator = separator.into();
        self
    }

    /// Applies an optional local [`NorelScope`] override.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }

    /// Registers a click callback for ancestor segments, receiving `(&item_id, window, cx)`.
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl Styled for NorelBreadcrumb {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BreadcrumbVisual {
    pub card_style: CardStyle,
    pub fg: Hsla,
    pub muted: Hsla,
    pub separator_fg: Hsla,
    pub hover_fg: Hsla,
    pub hover_bg: Hsla,
    pub item_r: f32,
    pub font_px: f32,
    pub ring: Vec<BoxShadow>,
}

pub(crate) const fn breadcrumb_has_clickable_items(total: usize, has_on_select: bool) -> bool {
    has_on_select && total > 1
}

pub(crate) const fn crumb_item_clickable(is_last: bool, has_on_select: bool) -> bool {
    !is_last && has_on_select
}

pub(crate) fn resolve_breadcrumb_visual(
    resolved: &ScopedDesign<'_>,
    scope: NorelScope,
    has_clickable: bool,
) -> BreadcrumbVisual {
    let preset = resolved.preset();
    let style = &preset.style;
    let colors = &style.colors;
    let card_style = resolve_card_style(Some(&scope), style);
    let ring = if has_clickable {
        focus_ring_box_shadows(style, &preset.feedback, FocusRingPlacement::Inset)
    } else {
        Vec::new()
    };
    BreadcrumbVisual {
        card_style,
        fg: rgba_to_hsla(colors.on_surface),
        muted: rgba_to_hsla(colors.on_surface_muted),
        separator_fg: color_with_alpha(colors.on_surface_muted, 0.65),
        hover_fg: rgba_to_hsla(scope.accent_override.unwrap_or(colors.primary)),
        hover_bg: color_with_alpha(colors.on_surface, preset.feedback.hover_opacity),
        item_r: scope.radius_override.map_or(
            match card_style {
                CardStyle::BorderlessTonal => style.radius.pill,
                CardStyle::HardOffsetCard => 0.0,
                _ => style.radius.sm,
            },
            |r| r.max(0.0),
        ),
        font_px: style.typography.caption_px.max(12.0),
        ring,
    }
}

pub(crate) fn crumb_a11y_props(label: &SharedString, is_last: bool) -> A11yProps {
    A11yProps {
        role: Some(Role::Link),
        label: Some(label.clone()),
        selected: is_last.then_some(true),
        ..A11yProps::default()
    }
}

pub(crate) fn render_crumb_label(label: SharedString) -> Div {
    div().min_w(px(0.0)).max_w_full().truncate().child(label)
}

pub(crate) const fn crumb_hover_colors(
    visual: &BreadcrumbVisual,
    clickable: bool,
) -> Option<(Hsla, Hsla)> {
    if clickable {
        Some((visual.hover_bg, visual.hover_fg))
    } else {
        None
    }
}

pub(crate) fn build_crumb_shell(
    element_id: ElementId,
    visual: &BreadcrumbVisual,
    current_fg: Hsla,
    is_last: bool,
    clickable: bool,
) -> Stateful<Div> {
    let weight = if is_last {
        FontWeight::SEMIBOLD
    } else {
        FontWeight::NORMAL
    };
    h_flex()
        .id(element_id)
        .min_w(px(0.0))
        .max_w_full()
        .gap(px(4.0))
        .px(px(5.0))
        .py(px(2.0))
        .rounded(px(visual.item_r))
        .text_color(if is_last { current_fg } else { visual.muted })
        .font_weight(weight)
        .when_some(
            crumb_hover_colors(visual, clickable),
            |this, (hover_bg, hover_fg)| {
                this.cursor_pointer()
                    .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
            },
        )
}

pub(crate) fn build_breadcrumb_root(
    id: ElementId,
    visual: &BreadcrumbVisual,
    ui_font: Option<SharedString>,
    host_style: &StyleRefinement,
) -> Stateful<Div> {
    let mut root = A11yProps {
        role: Some(Role::Navigation),
        label: Some(SharedString::from("Breadcrumb")),
        ..A11yProps::default()
    }
    .apply(
        h_flex()
            .id(id)
            .flex_wrap()
            .w_full()
            .min_w(px(0.0))
            .gap(px(4.0))
            .text_size(px(visual.font_px))
            .text_color(visual.fg)
            .when_some(ui_font, |this, font| this.font_family(font)),
    );
    root.style().refine(host_style);
    root
}

struct CrumbRenderCtx<'a> {
    visual: &'a BreadcrumbVisual,
    current_fg: Hsla,
}

fn render_crumb_item(
    ctx: &CrumbRenderCtx<'_>,
    (el_id, focus_key): (ElementId, ElementId),
    is_last: bool,
    item: &NorelBreadcrumbItem,
    cb: Option<BreadcrumbSelectHandler>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let clickable = cb.is_some();
    let handle = clickable.then(|| use_keyed_focus_handle(focus_key, true, window, cx));
    let ring = if clickable {
        ctx.visual.ring.clone()
    } else {
        Vec::new()
    };
    let a11y = crumb_a11y_props(&item.label, is_last);
    let label = item.label.clone();
    let icon = item.icon.clone();

    a11y.apply(
        build_crumb_shell(el_id, ctx.visual, ctx.current_fg, is_last, clickable)
            .when_some(handle, |this, h| {
                this.track_focus(&h)
                    .suppress_mouse_focus()
                    .norel_focus_ring(Vec::new(), ring)
            })
            .when_some(cb, |this, handler| {
                let item_id = item.id.clone();
                this.on_click(move |_, win, cx| handler(&item_id, win, cx))
            })
            .when_some(icon, |this, icon| {
                this.child(Icon::new(icon).flex_shrink_0().size(px(13.0)))
            })
            .child(render_crumb_label(label)),
    )
}

impl RenderOnce for NorelBreadcrumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let total = self.items.len();
        let has_on_select = self.on_select.is_some();
        let has_clickable = breadcrumb_has_clickable_items(total, has_on_select);
        let scope = self.scope.unwrap_or_default();
        let wants_ui_font = self.scope.as_ref().and_then(|s| s.use_mono_ui).is_some()
            && self.style.text.font_family.is_none();
        let wants_sep_mono = total > 1 && self.style.text.font_family.is_none();
        let (visual, ui_font, sep_mono_font) =
            with_scoped_preset(self.scope.as_ref(), cx, |resolved| {
                let visual = resolve_breadcrumb_visual(&resolved, scope, has_clickable);
                let ui_font = wants_ui_font.then(|| scoped_ui_font(resolved.preset(), cx));
                let sep_mono_font = (wants_sep_mono
                    && visual.card_style == CardStyle::HardOffsetCard)
                    .then(|| norel_mono_font(cx));
                (visual, ui_font, sep_mono_font)
            });

        let current_fg = self.style.text.color.unwrap_or(visual.fg);
        let inherit_font_size = self.style.text.font_size.is_some();
        let mut keys = ScopedItemKeys::new(&self.id, CRUMB_ITEM_NS, CRUMB_FOCUS_NS, total);
        let mut root = build_breadcrumb_root(self.id, &visual, ui_font, &self.style);
        let ctx = CrumbRenderCtx {
            visual: &visual,
            current_fg,
        };

        for (idx, item) in self.items.iter().enumerate() {
            let (el_id, focus_key, _) = keys.next_keys(&item.id, &self.items[..idx], |it| &it.id);
            let is_last = idx + 1 == total;
            let cb = crumb_item_clickable(is_last, has_on_select)
                .then(|| self.on_select.clone())
                .flatten();
            root = root.child(render_crumb_item(
                &ctx,
                (el_id, focus_key),
                is_last,
                item,
                cb,
                window,
                cx,
            ));
            if !is_last {
                root = root.child(
                    div()
                        .flex_shrink_0()
                        .when(!inherit_font_size, |d| {
                            d.text_size(px(visual.font_px - 0.5))
                        })
                        .when_some(sep_mono_font.clone(), |d, font| d.font_family(font))
                        .text_color(visual.separator_fg)
                        .child(self.separator.clone()),
                );
            }
        }
        root
    }
}

#[cfg(test)]
#[path = "data_primitives_rows_tests.rs"]
mod tests;
