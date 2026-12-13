//! Wrapping hierarchical breadcrumb bar ([`NorelBreadcrumb`], [`NorelBreadcrumbItem`]) and
//! re-export of 8-language interactive list row ([`NorelListRow`]).

#[path = "data_primitives_list_row.rs"]
mod list_row;

pub use list_row::NorelListRow;

use std::rc::Rc;

use gpui_kit::component::{Icon, IconName, h_flex};
use gpui_kit::{
    App, BoxShadow, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Refineable as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::{CardStyle, NorelScope};

use crate::a11y_focus::{
    A11yProps, FocusRingExt as _, FocusRingPlacement, SuppressMouseFocusExt as _,
    focus_ring_box_shadows, use_keyed_focus_handle,
};
use crate::theme_bridge::{active_design_preset, color_with_alpha, norel_mono_font, rgba_to_hsla};

type BreadcrumbSelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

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

struct CrumbStyle<'a> {
    fg: Hsla,
    muted: Hsla,
    hover_fg: Hsla,
    hover_bg: Hsla,
    item_r: f32,
    font_px: f32,
    ring: &'a [BoxShadow],
}

fn render_crumb_item(
    (parent_id, idx, is_last): (&ElementId, usize, bool),
    item: NorelBreadcrumbItem,
    cb: Option<BreadcrumbSelectHandler>,
    st: &CrumbStyle<'_>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let (item_id, crumb_label) = (item.id, item.label.clone());
    let (hover_bg, hover_fg) = (st.hover_bg, st.hover_fg);
    let handle = cb.is_some().then(|| {
        use_keyed_focus_handle(
            (parent_id.clone(), format!("crumb-focus-{idx}")),
            true,
            window,
            cx,
        )
    });
    let weight = if is_last {
        FontWeight::SEMIBOLD
    } else {
        FontWeight::NORMAL
    };
    A11yProps {
        role: Some(Role::Link),
        label: Some(crumb_label),
        selected: is_last.then_some(true),
        ..A11yProps::default()
    }
    .apply(
        h_flex()
            .id((parent_id.clone(), format!("crumb-{idx}")))
            .gap(px(4.0))
            .px(px(5.0))
            .py(px(2.0))
            .rounded(px(st.item_r))
            .text_size(px(st.font_px))
            .text_color(if is_last { st.fg } else { st.muted })
            .font_weight(weight)
            .when(!is_last, |this| {
                this.cursor_pointer()
                    .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
            })
            .when_some(handle, |this, h| {
                this.track_focus(&h)
                    .suppress_mouse_focus()
                    .norel_focus_ring(Vec::new(), st.ring.to_vec())
            })
            .when_some(cb, move |this, handler| {
                this.on_click(move |_, win, cx| handler(&item_id, win, cx))
            })
            .when_some(item.icon, |this, icon| {
                this.child(Icon::new(icon).size(px(13.0)))
            })
            .child(div().whitespace_nowrap().child(item.label)),
    )
}

impl RenderOnce for NorelBreadcrumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let (style, colors) = (&preset.style, &preset.style.colors);
        let scope = self.scope.unwrap_or_default();
        let card_style = scope.card_style.unwrap_or(style.card_style);
        let mono_font = norel_mono_font(cx);
        let ring = focus_ring_box_shadows(style, &preset.feedback, FocusRingPlacement::Inset);
        let st = CrumbStyle {
            fg: rgba_to_hsla(colors.on_surface),
            muted: rgba_to_hsla(colors.on_surface_muted),
            hover_fg: rgba_to_hsla(scope.accent_override.unwrap_or(colors.primary)),
            hover_bg: color_with_alpha(colors.on_surface, preset.feedback.hover_opacity),
            item_r: scope.radius_override.unwrap_or(match card_style {
                CardStyle::BorderlessTonal => style.radius.pill,
                CardStyle::HardOffsetCard => 0.0,
                _ => style.radius.sm,
            }),
            font_px: style.typography.caption_px.max(12.0),
            ring: &ring,
        };
        let total = self.items.len();
        let mut root = A11yProps {
            role: Some(Role::Navigation),
            label: Some(SharedString::from("Breadcrumb")),
            ..A11yProps::default()
        }
        .apply(
            h_flex()
                .id(self.id.clone())
                .flex_wrap()
                .w_full()
                .min_w(px(0.0))
                .gap(px(4.0)),
        );
        root.style().refine(&self.style);

        for (idx, item) in self.items.into_iter().enumerate() {
            let is_last = idx + 1 == total;
            let cb = (!is_last).then(|| self.on_select.clone()).flatten();
            root = root.child(render_crumb_item(
                (&self.id, idx, is_last),
                item,
                cb,
                &st,
                window,
                cx,
            ));
            if !is_last {
                root = root.child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(st.font_px - 0.5))
                        .when(card_style == CardStyle::HardOffsetCard, |d| {
                            d.font_family(mono_font.clone())
                        })
                        .text_color(color_with_alpha(colors.on_surface_muted, 0.65))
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
