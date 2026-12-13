//! Interactive 8-language list row ([`NorelListRow`]) implementing upstream `Selectable` and
//! `Disableable` so it plugs directly into `gpui-component`'s `List` / `ListDelegate`.

use std::rc::Rc;

use gpui_kit::component::{Disableable, Selectable};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, IntoElement, ParentElement as _, Refineable as _,
    RenderOnce, Role, SharedString, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::NorelScope;

use crate::a11y_focus::{
    A11yProps, FocusRingPlacement, focus_ring_box_shadows, use_keyed_focus_handle,
};
use crate::data_primitives_style::{
    render_row_marker, render_row_text_col, resolve_list_row_visual,
};
use crate::feedback::NorelFeedbackLayer;
use crate::theme_bridge::{active_backdrop_status, active_design_preset, color_with_alpha};

type ListRowClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Interactive list row built on [`NorelFeedbackLayer`] with 8-language selection styling,
/// ellipsis-safe flexible text layout (`min_w(px(0.0))`, zero rounded overflow clips), and
/// upstream [`Selectable`] / [`Disableable`] support for direct use in `ListDelegate`.
#[derive(IntoElement)]
pub struct NorelListRow {
    id: ElementId,
    title: SharedString,
    pub(crate) subtitle: Option<SharedString>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    pub(crate) selected: bool,
    pub(crate) secondary_selected: bool,
    pub(crate) disabled: bool,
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
            secondary_selected: false,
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
        /// Marks the row as currently selected across all eight design languages.
        selected(v: bool) => selected = v;
        /// Marks the row as secondarily highlighted (e.g. keyboard/list focus in upstream `List`).
        secondary_selected(v: bool) => secondary_selected = v;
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

impl Selectable for NorelListRow {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }

    fn secondary_selected(mut self, selected: bool) -> Self {
        self.secondary_selected = selected;
        self
    }
}

impl Disableable for NorelListRow {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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
        let row_bg = visual.bg.or_else(|| {
            self.secondary_selected.then(|| {
                color_with_alpha(
                    style.colors.primary,
                    preset.feedback.hover_opacity.max(0.08),
                )
            })
        });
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
            .when_some(row_bg, |this, bg| this.bg(bg))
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
            .when_some(render_row_marker(visual.marker), |this, m| this.child(m))
            .when_some(self.leading, |t, el| {
                t.child(div().flex_shrink_0().child(el))
            })
            .child(text_col)
            .when_some(self.trailing, |t, el| {
                t.child(div().flex_shrink_0().child(el))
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
