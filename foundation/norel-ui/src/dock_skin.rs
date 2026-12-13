//! Eight-language dock skin: a [`DockAreaRenderer`] decorating upstream [`DockSkin`], its
//! private [`TabGroupRenderer`], and the rounded [`NorelDockFrame`] card hosting the area.
//!
//! Clip rule: base applies `.overflow_hidden()` around every frame hook, so no hook here ever
//! calls `.rounded(..)`; rounding lives only on the outer [`NorelDockFrame`] card, whose body is
//! inset concentrically instead of clipped.

use std::cell::{Cell, OnceCell};
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::base::{ResizeHandleContext, spring};
use gpui_kit::component::dock::{
    BasePanelView, DockArea, DockAreaRenderer, DockContext, DockPlacement, DockSkin, DropIndicator,
    NodeId, PanelHandle, PanelState, PanelStyle, TabGroupContext, TabGroupRenderer,
};
use gpui_kit::component::{ActiveTheme as _, IconName, h_flex};
use gpui_kit::{
    AnyElement, AnyView, App, AppContext as _, Axis, Context, Div, ElementId, Entity, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Refineable as _, RenderOnce,
    SharedString, Stateful, StyleRefinement, Styled, WeakEntity, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::pal::BackdropCapability;
use norel_design::preset::DesignPreset;
use norel_design::spec::{BorderStyle, NorelScope, SurfaceLevel};

use crate::button::NorelButton;
use crate::dock_skin_style::{
    DockSkinVisual, GroupBorder, concentric_inset_px, paint_split_handle, resolve_dock_skin_visual,
};
use crate::scope::{resolve_scoped_preset, scoped_backdrop, scoped_heading_font, scoped_ui_font};
use crate::surface::paint_surface_container;
use crate::surface_style::{BorderKind, SurfaceRequest, SurfaceVisual, resolve_surface_visual};
use crate::theme_bridge::rgba_to_hsla;

/// Settings shared by the skin, its tab-group skins and the caller's handle.
#[derive(Default)]
pub struct NorelDockSettings {
    close_buttons: Cell<bool>,
    panel_style: Cell<PanelStyle>,
    area: OnceCell<WeakEntity<DockArea>>,
}

impl NorelDockSettings {
    pub(crate) fn close_buttons(&self) -> bool {
        self.close_buttons.get()
    }

    pub(crate) fn panel_style(&self) -> PanelStyle {
        self.panel_style.get()
    }

    /// Redraws the area after a setting changed (the skin is not an entity).
    fn notify(&self, cx: &mut App) {
        if let Some(area) = self.area.get() {
            let _ = area.update(cx, |_, cx| cx.notify());
        }
    }
}

/// Cheap clonable handle returned to the app (no `Option`/`unwrap` dance).
#[derive(Clone)]
pub struct NorelDockHandle {
    settings: Rc<NorelDockSettings>,
}

impl NorelDockHandle {
    /// Shows close buttons on closable tabs (hidden by default, mirroring upstream).
    pub fn set_close_buttons(&self, visible: bool, cx: &mut App) {
        self.settings.close_buttons.set(visible);
        self.settings.notify(cx);
    }

    /// Whether a single-panel group draws a title bar (`Auto`) or a full tab strip.
    pub fn set_panel_style(&self, style: PanelStyle, cx: &mut App) {
        self.settings.panel_style.set(style);
        self.settings.notify(cx);
    }

    #[must_use]
    pub fn close_buttons(&self) -> bool {
        self.settings.close_buttons()
    }

    #[must_use]
    pub fn panel_style(&self) -> PanelStyle {
        self.settings.panel_style()
    }
}

/// Re-resolves the scoped preset on every hook call (cheap; zero cached state).
fn resolve_dock(scope: Option<&NorelScope>, cx: &App) -> (DesignPreset, DockSkinVisual) {
    let preset = resolve_scoped_preset(scope, cx);
    let backdrop = scoped_backdrop(&preset, scope, cx);
    let visual = resolve_dock_skin_visual(&preset.style, backdrop);
    (preset, visual)
}

/// Eight-language [`DockAreaRenderer`] decorating the upstream [`DockSkin`].
pub struct NorelDockSkin {
    inner: Rc<DockSkin>,
    settings: Rc<NorelDockSettings>,
    scope: Option<NorelScope>,
}

impl NorelDockSkin {
    /// Builds an `Entity<DockArea>` wearing the Norel skin. No `expect()`: the settings are
    /// created first and moved into the constructor closure.
    pub fn dock_area(
        id: impl Into<SharedString>,
        version: Option<usize>,
        scope: Option<NorelScope>,
        window: &mut Window,
        cx: &mut App,
    ) -> (Entity<DockArea>, NorelDockHandle) {
        let settings = Rc::new(NorelDockSettings::default());
        let moved = settings.clone();
        let id = id.into();
        let area = cx.new(move |cx| {
            let skin = NorelDockSkin::new(scope, moved, cx);
            DockArea::new(id, version, window, cx).with_renderer(skin)
        });
        (area, NorelDockHandle { settings })
    }

    /// For callers building the area inside `cx.new(|cx| DockArea::new(..).with_renderer(..))`.
    /// A closed dock takes no space (`closed_dock_extent == 0`); [`NorelDockFrame`] has toggles.
    pub fn new(
        scope: Option<NorelScope>,
        settings: Rc<NorelDockSettings>,
        cx: &mut Context<DockArea>,
    ) -> Rc<Self> {
        let _ = settings.area.set(cx.weak_entity());
        let inner = DockSkin::new(cx);
        Rc::new(Self {
            inner,
            settings,
            scope,
        })
    }
}

impl DockAreaRenderer for NorelDockSkin {
    fn frame(&self, _: &mut Window, cx: &mut App) -> Stateful<Div> {
        let (preset, v) = resolve_dock(self.scope.as_ref(), cx);
        div()
            .id("norel-dock-area")
            .bg(v.gutter_bg)
            .text_color(rgba_to_hsla(preset.style.colors.on_surface))
            .font_family(scoped_ui_font(&preset, cx))
    }

    fn center_frame(&self, _: &mut Window, cx: &mut App) -> Stateful<Div> {
        let (_, v) = resolve_dock(self.scope.as_ref(), cx);
        div().id("norel-dock-center").bg(v.gutter_bg)
    }

    fn split_frame(&self, node: NodeId, _: Axis, _: &mut Window, cx: &mut App) -> Stateful<Div> {
        let (_, v) = resolve_dock(self.scope.as_ref(), cx);
        let id = ("norel-dock-split", node.as_u64());
        div().id(id).bg(v.gutter_bg)
    }

    fn render_split_handle(
        &self,
        handle: &ResizeHandleContext,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let (_, v) = resolve_dock(self.scope.as_ref(), cx);
        Some(paint_split_handle(handle, &v))
    }

    fn closed_dock_extent(&self, _: DockPlacement) -> Pixels {
        px(0.)
    }

    fn render_dock(
        &self,
        dock: &DockContext,
        content: AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        self.inner.render_dock(dock, content, window, cx)
    }

    fn build_placeholder(
        &self,
        state: &PanelState,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<dyn BasePanelView>> {
        self.inner.build_placeholder(state, window, cx)
    }

    fn tab_group_renderer(&self) -> Rc<dyn TabGroupRenderer> {
        Rc::new(NorelTabGroupSkin {
            inner: self.inner.tab_group_renderer(),
            settings: self.settings.clone(),
            scope: self.scope,
        })
    }
}

/// Per-group renderer: upstream behaviour (actions, padding, cached view) + Norel paint.
struct NorelTabGroupSkin {
    inner: Rc<dyn TabGroupRenderer>,
    settings: Rc<NorelDockSettings>,
    scope: Option<NorelScope>,
}

impl TabGroupRenderer for NorelTabGroupSkin {
    fn frame(&self, group: &TabGroupContext, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let (_, v) = resolve_dock(self.scope.as_ref(), cx);
        let frame = self.inner.frame(group, window, cx).bg(v.group_bg);
        match v.group_border {
            GroupBorder::None => frame,
            GroupBorder::All1(c) => frame.border_1().border_color(c),
            GroupBorder::Rules(c) => frame.border_t_1().border_b_1().border_color(c),
            GroupBorder::Gap { px: w, color } => frame.border(px(w)).border_color(color),
        }
    }

    fn content_frame(&self, g: &TabGroupContext, w: &mut Window, cx: &mut App) -> Stateful<Div> {
        // Upstream pads only `pt_2` on multi-tab groups, leaving padded panels flush against the
        // group edge. Inset padded panels so content left-aligns with its header label: tab
        // labels sit at `spacing.sm`, single-panel title-bar labels at `spacing.md`.
        let padded = !g.is_collapsed()
            && g.active_panel()
                .and_then(PanelHandle::of)
                .is_some_and(|h| h.inner_padding(cx));
        let tabs = g.panels().len() > 1 || self.settings.panel_style() != PanelStyle::Auto;
        let sp = resolve_scoped_preset(self.scope.as_ref(), cx).style.spacing;
        let x = if tabs { sp.sm } else { sp.md };
        let frame = self.inner.content_frame(g, w, cx);
        frame.when(padded, |f| f.px(px(x)).pt(px(sp.sm)).pb(px(sp.sm)))
    }

    fn render_tab_bar(&self, g: &TabGroupContext, w: &mut Window, cx: &mut App) -> AnyElement {
        let (preset, v) = resolve_dock(self.scope.as_ref(), cx);
        crate::dock_tabs::render_norel_tab_strip(g, &preset, &v, &self.settings, w, cx)
    }

    fn render_active_panel(
        &self,
        panel: AnyView,
        group: &TabGroupContext,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        self.inner.render_active_panel(panel, group, window, cx)
    }

    fn render_drop_indicator(
        &self,
        indicator: DropIndicator,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let (_, v) = resolve_dock(self.scope.as_ref(), cx);
        let to = indicator.to();
        let id = "norel-drop-placeholder";
        let sp = cx.theme().motion_tokens().spring_move.with_epsilon(0.5);
        let left = spring((id, "left"), to.origin().x, sp, window, cx);
        let top = spring((id, "top"), to.origin().y, sp, window, cx);
        let width = spring((id, "width"), to.size().width, sp, window, cx);
        let height = spring((id, "height"), to.size().height, sp, window, cx);
        let el = div().absolute().left(left).top(top).w(width).h(height);
        let el = el.bg(v.drop_fill);
        let el = el.when_some(v.drop_border, |d, (w, c)| d.border(px(w)).border_color(c));
        Some(el.into_any_element())
    }

    fn render_empty(
        &self,
        _: &TabGroupContext,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let st = &preset.style;
        let caption = div().size_full().flex().items_center().justify_center();
        let caption = caption.text_size(px(st.typography.caption_px));
        let caption = caption.text_color(rgba_to_hsla(st.colors.on_surface_muted));
        Some(caption.child("Drop a panel here").into_any_element())
    }
}

/// Rounded eight-language card hosting a Norel-skinned [`DockArea`] with dock toggles.
#[derive(IntoElement)]
pub struct NorelDockFrame {
    area: Entity<DockArea>,
    title: Option<SharedString>,
    toolbar: Option<AnyElement>,
    dock_toggles: bool,
    fill: bool,
    body_height: Pixels,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

macro_rules! frame_setters {
    ($($(#[$m:meta])* $f:ident($a:ident: $t:ty) => $field:ident = $val:expr;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(mut self, $a: $t) -> Self { self.$field = $val; self })*
    };
}

impl NorelDockFrame {
    #[must_use]
    pub fn new(area: &Entity<DockArea>) -> Self {
        Self {
            area: area.clone(),
            title: None,
            toolbar: None,
            dock_toggles: true,
            fill: false,
            body_height: px(420.),
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    frame_setters! {
        /// Header title, rendered in the scoped heading font (serif on editorial tokens).
        title(t: impl Into<SharedString>) => title = Some(t.into());
        /// Trailing header toolbar element.
        toolbar(el: impl IntoElement) => toolbar = Some(el.into_any_element());
        /// Shows left / bottom / right toggles for docks the area has (default `true`).
        dock_toggles(on: bool) => dock_toggles = on;
        /// Grow the body into the remaining space inside a bounded flex column.
        fill_height(on: bool) => fill = on;
        /// Explicit body viewport height (default `420px`).
        body_height(h: Pixels) => body_height = h.max(px(0.));
        /// Applies a local [`NorelScope`] override to the card chrome and toggles.
        scope(s: NorelScope) => scope = Some(s);
    }
}

impl Styled for NorelDockFrame {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Card chrome shared by every Norel frame (§0.3) plus its concentric body inset (pure).
pub(crate) fn card_frame_visual(
    preset: &DesignPreset,
    scope: Option<NorelScope>,
    backdrop: BackdropCapability,
) -> (SurfaceVisual, f32) {
    let sc = scope.unwrap_or_default();
    let req = SurfaceRequest::scoped_box(SurfaceLevel::Default, true, sc, backdrop);
    let visual = resolve_surface_visual(&preset.style, &preset.feedback, req);
    let bw = match visual.border_kind {
        BorderKind::None => 0.0,
        BorderKind::Full1 | BorderKind::TopBottomOnly => 1.0,
        BorderKind::Full2 => 2.0,
    };
    let inset = concentric_inset_px(visual.radius, bw);
    (visual, inset)
}

pub(crate) fn resolve_card_frame(
    scope: Option<NorelScope>,
    cx: &App,
) -> (DesignPreset, SurfaceVisual, f32) {
    let preset = resolve_scoped_preset(scope.as_ref(), cx);
    let backdrop = scoped_backdrop(&preset, scope.as_ref(), cx);
    let (visual, inset) = card_frame_visual(&preset, scope, backdrop);
    (preset, visual, inset)
}

fn dock_toggle_buttons(
    area: &Entity<DockArea>,
    on: bool,
    scope: Option<NorelScope>,
    cx: &App,
) -> Vec<NorelButton> {
    use DockPlacement as P;
    let key = area.entity_id().as_u64();
    let sides = [
        (P::Left, IconName::PanelLeft, "left"),
        (P::Bottom, IconName::PanelBottom, "bottom"),
        (P::Right, IconName::PanelRight, "right"),
    ];
    let a = area.read(cx);
    let sides = sides.into_iter().filter(|(p, ..)| on && a.has_dock(*p));
    sides
        .map(|(p, icon, side)| {
            let target = area.clone();
            let id = ElementId::NamedInteger(format!("norel-dock-{side}").into(), key);
            let b = NorelButton::new(id).xsmall().ghost().icon(icon);
            let b = b.aria_label(format!("Toggle {side} dock"));
            b.selected(a.is_dock_open(p))
                .when_some(scope, NorelButton::scope)
                .on_click(move |_, window, cx| {
                    target.update(cx, |a, cx| a.toggle_dock(p, window, cx));
                })
        })
        .collect()
}

impl RenderOnce for NorelDockFrame {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (preset, visual, inset) = resolve_card_frame(self.scope, cx);
        let st = &preset.style;
        let bold = st.border_style == BorderStyle::BoldInk;
        let rule_h = if bold { 2.0 } else { 1.0 };
        let toggles = dock_toggle_buttons(&self.area, self.dock_toggles, self.scope, cx);
        let font = scoped_heading_font(&preset, cx);
        let title = self.title.map(|t| {
            let d = div().min_w(px(0.)).truncate().font_family(font);
            let d = d.text_size(px(st.typography.subheading_px));
            d.font_weight(FontWeight::SEMIBOLD).child(t)
        });
        let mut header = h_flex().flex_none().w_full().min_w(px(0.));
        header = header.items_center().gap(px(st.spacing.sm));
        header = header.px(px(st.spacing.md)).py(px(st.spacing.sm));
        let tools = h_flex().flex_none().gap(px(st.spacing.xxs));
        let header = header.children(title).child(div().flex_1());
        let header = header.children(self.toolbar).child(tools.children(toggles));
        let rule = div().flex_none().w_full().h(px(rule_h));
        let rule = rule.bg(visual.border_color);
        let body = div().flex().min_w(px(0.));
        let body = if self.fill {
            body.flex_1().min_h(px(0.))
        } else {
            body.h(self.body_height)
        };
        let body = body.p(px(inset)).child(self.area.clone());
        let mut style = StyleRefinement::default().flex().flex_col();
        style = style.w_full().min_w(px(0.));
        if self.fill {
            style = style.flex_1().min_h(px(0.));
        }
        style.refine(&self.style);
        let fg = rgba_to_hsla(st.colors.on_surface);
        let children = vec![
            header.into_any_element(),
            rule.into_any_element(),
            body.into_any_element(),
        ];
        paint_surface_container(visual, fg, false, style, children)
    }
}
