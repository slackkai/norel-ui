//! Interactive 8-language list row ([`NorelListRow`]) implementing upstream `Selectable` and
//! `Disableable` so it plugs directly into `gpui-component`'s `List` / `ListDelegate`.

use std::rc::Rc;

use gpui_kit::component::{Disableable, Selectable};
use gpui_kit::{
    AnyElement, App, BoxShadow, ClickEvent, ElementId, FontWeight, Hsla, IntoElement,
    ParentElement as _, Refineable as _, RenderOnce, Role, SharedString, StyleRefinement, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::spec::NorelScope;

use crate::a11y_focus::{
    A11yProps, FocusRingPlacement, focus_ring_box_shadows, use_keyed_focus_handle,
};
use crate::data_primitives_style::{
    ListRowState, ListRowVisual, RowSelectionMarker, resolve_list_row_visual,
};
use crate::feedback::NorelFeedbackLayer;
use crate::scope::{ScopedDesign, scoped_ui_font, with_scoped_preset};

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
    pub(crate) active: bool,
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
            active: false,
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
        /// Marks the row as the stable active/current record (for example, the item open in a
        /// master-detail pane). Preserved when upstream `List` overrides [`Selectable::selected`]
        /// with the keyboard cursor or [`Selectable::secondary_selected`] with a right-clicked row.
        active(v: bool) => active = v;
        /// Marks the row as currently selected (or focused by the keyboard cursor in upstream `List`).
        selected(v: bool) => selected = v;
        /// Marks the row as the right-click context target (matching upstream `List`).
        secondary_selected(v: bool) => secondary_selected = v;
        /// Disables pointer interaction and dims the row.
        disabled(v: bool) => disabled = v;
        /// Applies an optional local [`NorelScope`] override.
        scope(v: NorelScope) => scope = Some(v);
    }

    /// Returns `true` when this row represents the stable active/current record.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.active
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

fn render_row_marker(marker: RowSelectionMarker) -> Option<impl IntoElement> {
    let indicator = match marker {
        RowSelectionMarker::None => return None,
        RowSelectionMarker::LeftBar(color) => {
            div().w(px(3.0)).h(px(18.0)).rounded(px(2.0)).bg(color)
        }
        RowSelectionMarker::SignalLed(color) => {
            div().w(px(5.0)).h(px(5.0)).rounded(px(999.0)).bg(color)
        }
    };
    Some(
        div()
            .absolute()
            .left(px(3.5))
            .top_0()
            .bottom_0()
            .flex()
            .items_center()
            .child(indicator),
    )
}

fn render_row_text_col(
    title: SharedString,
    subtitle: Option<SharedString>,
    selected: bool,
    body_px: f32,
    caption_px: f32,
    title_fg: Hsla,
    subtitle_fg: Hsla,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.0))
        .gap(px(2.0))
        .child(
            div()
                .w_full()
                .min_w(px(0.0))
                .truncate()
                .text_size(px(body_px))
                .font_weight(if selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(title_fg)
                .child(title),
        )
        .when_some(subtitle, |this, sub| {
            this.child(
                div()
                    .w_full()
                    .min_w(px(0.0))
                    .truncate()
                    .text_size(px(caption_px))
                    .text_color(subtitle_fg)
                    .child(sub),
            )
        })
}

fn attach_row_overlays(layer: NorelFeedbackLayer, visual: &ListRowVisual) -> NorelFeedbackLayer {
    let inner_r = (visual.radius_px - visual.border_px).max(0.0);
    layer
        .when_some(render_row_marker(visual.marker), |this, m| this.child(m))
        .when_some(visual.border_color, |this, color| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(visual.radius_px))
                    .border(px(visual.border_px))
                    .border_color(color),
            )
        })
        .when_some(visual.bottom_rule, |this, rule| {
            this.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(visual.radius_px))
                    .border_b_1()
                    .border_color(rule),
            )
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
        .when_some(visual.context_outline, |this, outline| {
            let outline_r = (visual.radius_px - outline.inset_px).max(0.0);
            this.child(
                div()
                    .absolute()
                    .inset(px(outline.inset_px))
                    .rounded(px(outline_r))
                    .border(px(outline.width_px))
                    .border_color(outline.color),
            )
        })
}

#[derive(Clone, Debug)]
pub(crate) struct ResolvedListRow {
    pub visual: ListRowVisual,
    pub min_h: f32,
    pub body_px: f32,
    pub caption_px: f32,
    pub ring: Vec<BoxShadow>,
}

pub(crate) fn resolve_list_row_tokens(
    resolved: &ScopedDesign<'_>,
    row_state: ListRowState,
    scope: NorelScope,
    interactive_enabled: bool,
) -> ResolvedListRow {
    let preset = resolved.preset();
    let style = &preset.style;
    let visual = resolve_list_row_visual(
        style,
        row_state,
        &preset.feedback,
        scope,
        resolved.backdrop(),
    );
    let ring = if interactive_enabled {
        focus_ring_box_shadows(style, &preset.feedback, FocusRingPlacement::Inset)
    } else {
        Vec::new()
    };
    ResolvedListRow {
        visual,
        min_h: style.spacing.list_row_height.max(36.0),
        body_px: style.typography.body_px,
        caption_px: style.typography.caption_px,
        ring,
    }
}

pub(crate) fn list_row_needs_ui_font(scope: Option<&NorelScope>, style: &StyleRefinement) -> bool {
    scope.and_then(|s| s.use_mono_ui).is_some() && style.text.font_family.is_none()
}

pub(crate) fn apply_row_shell_style(
    layer: NorelFeedbackLayer,
    visual: &ListRowVisual,
    min_h: f32,
    disabled: bool,
    ui_font: Option<SharedString>,
    host_style: &StyleRefinement,
) -> NorelFeedbackLayer {
    let mut layer = layer
        .flex()
        .flex_row()
        .items_center()
        .w_full()
        .min_w(px(0.0))
        .min_h(px(min_h))
        .pl(px(12.0))
        .pr(px(10.0))
        .py(px(7.0))
        .gap(px(10.0))
        .rounded(px(visual.radius_px))
        .text_color(visual.title_fg)
        .when_some(ui_font, |this, font| this.font_family(font))
        .when_some(visual.bg, |this, bg| this.bg(bg))
        .when(disabled, |this| this.cursor_not_allowed().opacity(0.48));
    layer.style().refine(host_style);
    layer
}

impl RenderOnce for NorelListRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = self.scope.unwrap_or_default();
        let interactive = self.on_click.is_some();
        let row_state = ListRowState {
            active: self.active,
            selected: self.selected,
            secondary_selected: self.secondary_selected,
        };
        let wants_ui_font = list_row_needs_ui_font(self.scope.as_ref(), &self.style);
        let (tokens, ui_font) = with_scoped_preset(self.scope.as_ref(), cx, |resolved| {
            let tokens =
                resolve_list_row_tokens(&resolved, row_state, scope, interactive && !self.disabled);
            let ui_font = wants_ui_font.then(|| scoped_ui_font(resolved.preset(), cx));
            (tokens, ui_font)
        });
        let ResolvedListRow {
            visual,
            min_h,
            body_px,
            caption_px,
            ring,
        } = tokens;
        let focus_handle = interactive
            .then(|| use_keyed_focus_handle((self.id.clone(), "row"), !self.disabled, window, cx));
        let a11y = A11yProps {
            role: Some(Role::ListItem),
            label: Some(self.title.clone()),
            selected: Some(self.selected),
            ..A11yProps::default()
        };
        let title_fg = self.style.text.color.unwrap_or(visual.title_fg);
        let layer = NorelFeedbackLayer::new(self.id)
            .corner_radius(px(visual.radius_px))
            .press_feedback(!self.disabled)
            .when_some(visual.state_layer_tint, |this, tint| {
                this.ripple_color(tint)
            })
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
            );
        let layer =
            apply_row_shell_style(layer, &visual, min_h, self.disabled, ui_font, &self.style);

        let text_col = render_row_text_col(
            self.title,
            self.subtitle,
            visual.title_emphasized,
            body_px,
            caption_px,
            title_fg,
            visual.subtitle_fg,
        );
        let layer = layer
            .when_some(self.leading, |t, el| {
                t.child(div().flex_shrink_0().child(el))
            })
            .child(text_col)
            .when_some(self.trailing, |t, el| {
                t.child(div().flex_shrink_0().child(el))
            });
        attach_row_overlays(layer, &visual)
    }
}
