//! Wrapping hierarchical breadcrumb bar ([`NorelBreadcrumb`], [`NorelBreadcrumbItem`]) and
//! 6-style interactive list row ([`NorelListRow`]), re-exported by [`crate::data_primitives`].

use std::rc::Rc;

use gpui_kit::component::{Icon, IconName, h_flex};
use gpui_kit::{
    AnyElement, App, BoxShadow, ClickEvent, ElementId, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, Refineable as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::{CardStyle, NorelScope};

use crate::a11y_focus::{
    A11yProps, FocusRingExt as _, FocusRingPlacement, SuppressMouseFocusExt as _,
    focus_ring_box_shadows, use_keyed_focus_handle,
};

use crate::data_primitives_style::{
    render_row_marker, render_row_text_col, resolve_list_row_visual,
};
use crate::feedback::NorelFeedbackLayer;
use crate::theme_bridge::{
    active_backdrop_status, active_design_preset, color_with_alpha, norel_mono_font, rgba_to_hsla,
};

type BreadcrumbSelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;
type ListRowClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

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

/// Interactive list row built on [`NorelFeedbackLayer`] with 6-style selection styling and
/// ellipsis-safe flexible text layout (`min_w(px(0.0))`, zero rounded overflow clips).
#[derive(IntoElement)]
pub struct NorelListRow {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    selected: bool,
    disabled: bool,
    scope: Option<NorelScope>,
    on_click: Option<ListRowClickHandler>,
    style: StyleRefinement,
}

macro_rules! row_setters {
    ($($(#[$m:meta])* $f:ident($a:ident: $t:ty) => $field:ident = $val:expr;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(mut self, $a: $t) -> Self { self.$field = $val; self })*
    };
}

impl NorelListRow {
    /// Creates a new list row keyed by `id` displaying `title`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            leading: None,
            trailing: None,
            selected: false,
            disabled: false,
            scope: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    row_setters! {
        /// Sets muted secondary copy rendered below the title.
        subtitle(v: impl Into<SharedString>) => subtitle = Some(v.into());
        /// Sets an optional leading element (avatar, icon, or status badge).
        leading(v: impl IntoElement) => leading = Some(v.into_any_element());
        /// Sets an optional trailing element (metadata, badge, or inline action).
        trailing(v: impl IntoElement) => trailing = Some(v.into_any_element());
        /// Marks the row as currently selected across all six design languages.
        selected(v: bool) => selected = v;
        /// Disables pointer interaction and dims the row.
        disabled(v: bool) => disabled = v;
        /// Applies an optional local [`NorelScope`] override.
        scope(v: NorelScope) => scope = Some(v);
    }

    /// Registers a click callback fired when the row is enabled.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for NorelListRow {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelListRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let (backdrop, _) = active_backdrop_status(cx);
        let style = &preset.style;
        let scope = self.scope.unwrap_or_default();
        let visual = resolve_list_row_visual(
            style,
            self.selected,
            preset.feedback.selected_opacity,
            scope,
            backdrop,
        );
        let inner_r = (visual.radius_px - visual.border_px).max(0.0);
        let interactive = self.on_click.is_some();
        let focus_handle = interactive
            .then(|| use_keyed_focus_handle((self.id.clone(), "row"), !self.disabled, window, cx));
        let ring = if interactive && !self.disabled {
            focus_ring_box_shadows(style, &preset.feedback, FocusRingPlacement::Inset)
        } else {
            Vec::new()
        };
        let a11y = A11yProps {
            role: Some(Role::ListItem),
            label: Some(self.title.clone()),
            selected: Some(self.selected),
            ..A11yProps::default()
        };

        let mut layer = NorelFeedbackLayer::new(self.id)
            .corner_radius(px(visual.radius_px))
            .press_feedback(!self.disabled)
            .a11y(a11y)
            .a11y_disabled(self.disabled)
            .when(interactive, |this| {
                this.suppress_mouse_focus(true).focus_ring(ring)
            })
            .when_some(focus_handle, |this, h| {
                let track = !self.disabled || h.is_focused(window);
                this.when(track, |t| t.track_focus_handle(h, !self.disabled))
            })
            .when_some(self.scope, |this, sc| this.scope(sc))
            .when_some(
                (!self.disabled).then_some(self.on_click).flatten(),
                |this, cb| this.on_click(move |ev, win, cx| cb(ev, win, cx)),
            )
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .min_w(px(0.0))
            .min_h(px(style.spacing.list_row_height.max(36.0)))
            .px(px(10.0))
            .py(px(7.0))
            .gap(px(10.0))
            .rounded(px(visual.radius_px))
            .when_some(visual.bg, |this, bg| this.bg(bg))
            .when_some(visual.border_color, |this, color| {
                this.border(px(visual.border_px)).border_color(color)
            })
            .when_some(visual.bottom_rule, |this, rule| {
                this.border_b_1().border_color(rule)
            })
            .when(self.disabled, |this| {
                this.cursor_not_allowed().opacity(0.48)
            });
        layer.style().refine(&self.style);

        let marker = render_row_marker(visual.marker);
        let text_col = render_row_text_col(
            self.title,
            self.subtitle,
            self.selected,
            style.typography.body_px,
            style.typography.caption_px,
            visual.title_fg,
            visual.subtitle_fg,
        );

        layer
            .when_some(marker, |this, m| this.child(m))
            .when_some(self.leading, |this, el| {
                this.child(div().flex_shrink_0().child(el))
            })
            .child(text_col)
            .when_some(self.trailing, |this, el| {
                this.child(div().flex_shrink_0().child(el))
            })
            .when_some(visual.top_overlay, |this, color| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(px(inner_r))
                        .border_t_1()
                        .border_color(color),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breadcrumb_and_list_row_builders_preserve_configuration() {
        let crumbs = NorelBreadcrumb::new(
            "bc-test",
            vec![
                NorelBreadcrumbItem::new("root", "Workspace").icon(IconName::Folder),
                NorelBreadcrumbItem::new("ui", "norel-ui"),
            ],
        )
        .separator("›");
        assert_eq!(crumbs.items.len(), 2);
        assert_eq!(crumbs.separator.as_ref(), "›");

        let row = NorelListRow::new("row-1", "Design Tokens")
            .subtitle("6 languages · 198 WCAG proofs")
            .selected(true);
        assert!(row.selected && !row.disabled);
        assert_eq!(
            row.subtitle.as_deref(),
            Some("6 languages · 198 WCAG proofs")
        );
    }
}
