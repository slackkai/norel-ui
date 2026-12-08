//! Six-language overlay wrappers and chrome helpers for upstream `Dialog`, `Sheet`,
//! `Notification` (toasts), `Popover`, and `Tooltip` (zero `PresetId`, zero `paint_path`).

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::component::popover::{Popover, PopoverState};
use gpui_kit::component::{
    Placement, Selectable, dialog::Dialog, h_flex, notification::Notification, sheet::Sheet,
    tooltip::Tooltip, v_flex,
};
use gpui_kit::{
    Action, Anchor, Animation, AnimationExt as _, AnyElement, AnyView, App, BoxShadow, Context,
    Div, ElementId, FontWeight, IntoElement, ParentElement as _, Pixels, Refineable as _,
    RenderOnce, SharedString, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
    px,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::{BorderStyle, NorelScope};

use crate::{
    overlays_style::{self as os, OverlayChromeVisual as Visual, OverlayKind as K},
    root::NorelRoot,
    scope, theme_bridge as tb,
};

type SlotFn = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>;
type PopFn =
    Rc<dyn Fn(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> AnyElement + 'static>;
type TipElFn = Box<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>;

macro_rules! setters {
    ($($(#[$m:meta])* $f:ident($($a:ident: $t:ty),*) => $b:expr;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(mut self, $($a: $t),*) -> Self { $b(&mut self, $($a),*); self })*
    };
}

macro_rules! modal_slots {
    ($doc:literal; $($slot:ident => $sdoc:literal),*) => {
        #[doc = $doc] #[must_use] pub fn new(title: impl Into<SharedString>) -> Self { let mut s = Self::default(); s.m.title = title.into(); s }
        setters! {
            /// Controls whether clicking the backdrop dismisses this overlay (default `true`).
            overlay_closable(v: bool) => |s: &mut Self, v: bool| s.m.non_closable = !v;
        }
        $(#[doc = $sdoc] #[must_use] pub fn $slot<F: Fn(&mut Window, &mut App) -> E + 'static, E: IntoElement>(mut self, f: F) -> Self { self.m.$slot = Some(Rc::new(move |w, cx| f(w, cx).into_any_element())); self })*
    };
}

macro_rules! impl_boiler {
    ($($t:ty),*) => {
        $(impl Styled for $t { fn style(&mut self) -> &mut StyleRefinement { &mut self.style } })*
        #[derive(IntoElement)] struct TriggerBox(AnyElement, bool);
        impl Selectable for TriggerBox { fn selected(mut self, s: bool) -> Self { self.1 = s; self } fn is_selected(&self) -> bool { self.1 } }
        impl RenderOnce for TriggerBox { fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement { self.0 } }
    };
}

#[derive(Default)]
struct ModalCommon {
    title: SharedString,
    non_closable: bool,
    body: Option<SlotFn>,
    footer: Option<SlotFn>,
}

fn active_chrome<T: Styled>(el: T, kind: K, cx: &App) -> T {
    let (_, c) = scoped_chrome(None, kind, cx);
    os::apply_overlay_surface_chrome(el, &c, tb::norel_ui_font(cx))
}

/// Applies six-language chrome to [`Dialog`]. Upstream `Dialog::render` sets `dialog_shadow`
/// after `refine_style` for entrance fade coupling while preserving `FocusTrap` and `Presence`.
#[must_use]
pub fn apply_norel_dialog_chrome(dialog: Dialog, cx: &App) -> Dialog {
    active_chrome(dialog, K::Dialog, cx)
}

/// Renders a six-language dialog/sheet heading using [`tb::active_heading_font`] and `subheading_px`.
#[must_use]
pub fn norel_dialog_title(title: impl Into<SharedString>, cx: &App) -> Div {
    let (p, c) = scoped_chrome(None, K::Dialog, cx);
    let font = if c.use_serif_title {
        tb::active_heading_font(cx)
    } else {
        tb::norel_ui_font(cx)
    };
    div()
        .font_family(font)
        .text_size(px(p.style.typography.subheading_px))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(tb::rgba_to_hsla(c.fg))
        .child(title.into())
}

/// Renders a right-aligned action footer row (`gap = 8px`) for `NorelButton` actions.
#[must_use]
pub fn norel_dialog_footer(buttons: impl IntoIterator<Item = AnyElement>) -> Div {
    h_flex()
        .w_full()
        .justify_end()
        .gap(px(8.0))
        .children(buttons)
}

/// Declarative six-language modal dialog builder hosted through [`NorelRoot::open_dialog`].
#[derive(Default)]
pub struct NorelDialog {
    m: ModalCommon,
    subtitle: Option<SharedString>,
    width: Option<Pixels>,
    hide_close: bool,
}

impl NorelDialog {
    modal_slots!(
        "Creates a new dialog with `title` (rendered via [`norel_dialog_title`]).";
        body => "Sets the repeatable body render builder (re-invoked across frames).",
        footer => "Sets the repeatable footer render builder (typically [`norel_dialog_footer`])."
    );
    setters! {
        /// Sets an optional muted subtitle directly beneath the dialog title.
        subtitle(v: impl Into<SharedString>) => |s: &mut Self, v| s.subtitle = Some(Into::into(v));
        /// Sets the dialog width (upstream defaults to `448px`).
        width(v: Pixels) => |s: &mut Self, v| s.width = Some(v);
        /// Controls visibility of the top-right close button (default `true`).
        close_button(v: bool) => |s: &mut Self, v: bool| s.hide_close = !v;
    }

    /// Opens this dialog via [`NorelRoot::open_dialog`] with automatic six-language chrome.
    pub fn open(self, window: &mut Window, cx: &mut App) {
        NorelRoot::open_dialog(window, cx, move |dialog, window, cx| {
            let h = norel_dialog_title(self.m.title.clone(), cx);
            let hdr: AnyElement = match self.subtitle.as_ref() {
                None => h.into_any_element(),
                Some(sub) => {
                    let st = tb::active_design_preset(cx).style;
                    let s = div()
                        .font_family(tb::norel_ui_font(cx))
                        .text_size(px(st.typography.caption_px))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(tb::rgba_to_hsla(st.colors.on_surface_muted))
                        .child(sub.clone());
                    v_flex().gap(px(4.0)).child(h).child(s).into_any_element()
                }
            };
            dialog
                .title(hdr)
                .close_button(!self.hide_close)
                .overlay_closable(!self.m.non_closable)
                .when_some(self.width, |d, w| d.width(w))
                .when_some(self.m.body.as_ref(), |d, f| d.child(f(window, cx)))
                .when_some(self.m.footer.as_ref(), |d, f| d.footer(f(window, cx)))
        });
    }
}

/// Applies six-language chrome (`bg`, `fg`, `border_color`, custom `shadows`) to a [`Sheet`].
/// Upstream `Sheet::render` runs `.refine_style` after `.shadow_xl()`, so custom shadows apply;
/// pair with [`norel_sheet_leading_edge`] for crisp `2px` `BoldInk` leading edges.
#[must_use]
pub fn apply_norel_sheet_chrome(sheet: Sheet, placement: Placement, cx: &App) -> Sheet {
    let (p, c) = scoped_chrome(None, K::Sheet, cx);
    sheet
        .bg(tb::rgba_to_hsla(c.bg))
        .text_color(tb::rgba_to_hsla(c.fg))
        .font_family(tb::norel_ui_font(cx))
        .border_color(c.border_color)
        .shadow(os::resolve_sheet_shadows(&p.style, &c, placement))
}

/// Returns a `2px` solid `outline` inner edge along the content-facing side of a [`Sheet`] when
/// `style.border_style == BorderStyle::BoldInk`, defeating upstream's post-`refine_style` `1px` overwrite.
#[must_use]
pub fn norel_sheet_leading_edge(placement: Placement, cx: &App) -> Option<AnyElement> {
    let st = tb::active_design_preset(cx).style;
    if st.border_style != BorderStyle::BoldInk {
        return None;
    }
    let edge = match placement {
        Placement::Right => div().absolute().top_0().bottom_0().left_0().w(px(2.0)),
        Placement::Left => div().absolute().top_0().bottom_0().right_0().w(px(2.0)),
        Placement::Top => div().absolute().bottom_0().left_0().right_0().h(px(2.0)),
        Placement::Bottom => div().absolute().top_0().left_0().right_0().h(px(2.0)),
    };
    let ink = tb::rgba_to_hsla(st.colors.outline);
    Some(edge.bg(ink).into_any_element())
}

/// Declarative six-language side/edge drawer builder hosted through [`NorelRoot::open_sheet`].
#[derive(Default)]
pub struct NorelSheet {
    m: ModalCommon,
    placement: Option<Placement>,
    size: Option<Pixels>,
    non_resizable: bool,
}

impl NorelSheet {
    modal_slots!(
        "Creates a new right-docked drawer sheet with `title` (rendered via [`norel_dialog_title`]).";
        body => "Sets the repeatable body render builder.",
        footer => "Sets the repeatable footer render builder."
    );
    setters! {
        /// Sets the edge placement (`Right`, `Left`, `Top`, or `Bottom`).
        placement(v: Placement) => |s: &mut Self, v| s.placement = Some(v);
        /// Sets the drawer width (`Left`/`Right`) or height (`Top`/`Bottom`).
        size(v: Pixels) => |s: &mut Self, v| s.size = Some(v);
        /// Enables or disables interactive edge resizing (default `true`).
        resizable(v: bool) => |s: &mut Self, v: bool| s.non_resizable = !v;
    }

    /// Opens this sheet via [`NorelRoot::open_sheet`], auto-mounting title and `BoldInk` edge.
    pub fn open(self, window: &mut Window, cx: &mut App) {
        let pl = self.placement.unwrap_or(Placement::Right);
        NorelRoot::open_sheet(pl, window, cx, move |sheet, window, cx| {
            sheet
                .title(norel_dialog_title(self.m.title.clone(), cx))
                .resizable(!self.non_resizable)
                .overlay_closable(!self.m.non_closable)
                .when_some(self.size, |s, sz| s.size(sz))
                .when_some(norel_sheet_leading_edge(pl, cx), |s, e| s.child(e))
                .when_some(self.m.body.as_ref(), |s, f| s.child(f(window, cx)))
                .when_some(self.m.footer.as_ref(), |s, f| s.footer(f(window, cx)))
        });
    }
}

/// Applies six-language surface chrome to an upstream [`Notification`] toast. Upstream
/// `Notification::render` applies `.shadow(toast_shadow(opacity^3))` during its slide animation.
#[must_use]
pub fn apply_norel_toast_chrome(note: Notification, cx: &App) -> Notification {
    active_chrome(note, K::Toast, cx)
}

/// Six-language anchored popover wrapping `Popover::new(id).appearance(false).arrow(false)`
/// (zero `paint_path`, accepts `NorelButton` or any GPUI element as `.trigger(...)`).
#[derive(IntoElement)]
pub struct NorelPopover {
    id: ElementId,
    anchor: Anchor,
    trigger: Option<AnyElement>,
    offset: Option<Pixels>,
    non_closable: bool,
    scope: Option<NorelScope>,
    content: Option<PopFn>,
    style: StyleRefinement,
}

impl NorelPopover {
    /// Creates a new popover with a stable [`ElementId`].
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            anchor: Anchor::TopLeft,
            trigger: None,
            offset: None,
            non_closable: false,
            scope: None,
            content: None,
            style: StyleRefinement::default(),
        }
    }
    setters! {
        /// Sets any GPUI element (including `NorelButton`) as the popover trigger.
        trigger(v: impl IntoElement) => |s: &mut Self, v| s.trigger = Some(IntoElement::into_any_element(v));
        /// Sets the anchor corner of the popover surface (default [`Anchor::TopLeft`]).
        anchor(v: impl Into<Anchor>) => |s: &mut Self, v| s.anchor = Into::into(v);
        /// Sets the gap between the trigger and popover surface.
        offset(v: Pixels) => |s: &mut Self, v| s.offset = Some(v);
        /// Controls whether clicking outside dismisses the popover (default `true`).
        overlay_closable(v: bool) => |s: &mut Self, v: bool| s.non_closable = !v;
        /// Applies an optional local [`NorelScope`] override for the popover surface.
        scope(v: NorelScope) => |s: &mut Self, v| s.scope = Some(v);
    }

    /// Sets the popover content builder matching upstream `Popover::content`.
    #[must_use]
    pub fn content<F, E>(mut self, f: F) -> Self
    where
        E: IntoElement,
        F: Fn(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> E + 'static,
    {
        self.content = Some(Rc::new(move |s, w, cx| f(s, w, cx).into_any_element()));
        self
    }
}

fn scoped_chrome(sc: Option<&NorelScope>, k: K, cx: &App) -> (DesignPreset, Visual) {
    let p = scope::resolve_scoped_preset(sc, cx);
    let c = os::resolve_overlay_chrome(&p.style, scope::scoped_backdrop(&p, sc, cx), k);
    (p, c)
}

const POPOVER_SLIDE_PX: f32 = 6.0;

fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

const fn popover_slide_origin_px(anchor: Anchor) -> f32 {
    match anchor {
        Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight => POPOVER_SLIDE_PX,
        _ => -POPOVER_SLIDE_PX,
    }
}

fn scale_shadows_alpha(shadows: &[BoxShadow], scale: f32) -> Vec<BoxShadow> {
    let f = scale.clamp(0.0, 1.0);
    shadows
        .iter()
        .map(|s| {
            let mut sh = s.clone();
            sh.color = sh.color.opacity(f);
            sh
        })
        .collect()
}

impl RenderOnce for NorelPopover {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (p, c) = scoped_chrome(self.scope.as_ref(), K::Popover, cx);
        let dur = p.motion.duration_fast_ms;
        let travel = popover_slide_origin_px(self.anchor);
        let anim_id = ElementId::from((self.id.clone(), "popover-enter"));
        let (font, style, content) = (tb::norel_ui_font(cx), self.style, self.content);
        Popover::new(self.id)
            .appearance(false)
            .arrow(false)
            .anchor(self.anchor)
            .overlay_closable(!self.non_closable)
            .when_some(self.offset, |p, off| p.offset(off))
            .when_some(self.trigger, |p, tr| p.trigger(TriggerBox(tr, false)))
            .content(move |st, w, cx| {
                let body = content.as_ref().map(|f| f(st, w, cx));
                let surf = os::paint_popover_surface(&c, font.clone(), &style, body);
                if cx.reduce_motion() || dur == 0 {
                    return surf.into_any_element();
                }
                let sh = style.box_shadow.as_ref().unwrap_or(&c.shadows).clone();
                let anim = Animation::new(Duration::from_millis(u64::from(dur)))
                    .with_easing(ease_out_cubic);
                surf.with_animation(anim_id.clone(), anim, move |el, delta| {
                    let d = delta.clamp(0.0, 1.0);
                    let el = el.relative().top(px(travel * (1.0 - d))).opacity(d);
                    el.when(!sh.is_empty(), |e| {
                        e.shadow(scale_shadows_alpha(&sh, d * d * d))
                    })
                })
                .into_any_element()
            })
    }
}

/// Six-language tooltip builder wrapping upstream [`Tooltip`] with full `.refine_style()` chrome.
#[derive(Default)]
pub struct NorelTooltip {
    text: Option<SharedString>,
    element: Option<TipElFn>,
    action: Option<(Box<dyn Action>, Option<SharedString>)>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelTooltip {
    /// Creates a plain-text tooltip.
    #[must_use]
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: Some(text.into()),
            ..Self::default()
        }
    }
    /// Creates a tooltip backed by a custom element builder.
    #[must_use]
    pub fn element<E: IntoElement, F: Fn(&mut Window, &mut App) -> E + 'static>(f: F) -> Self {
        let b: TipElFn = Box::new(move |w, cx| f(w, cx).into_any_element());
        Self {
            element: Some(b),
            ..Self::default()
        }
    }
    setters! {
        /// Displays the active keybinding for `action` (within optional `context`).
        action(a: &dyn Action, ctx: Option<&str>) => |s: &mut Self, a: &dyn Action, ctx: Option<&str>| s.action = Some((a.boxed_clone(), ctx.map(SharedString::new)));
        /// Applies an optional local [`NorelScope`] override for tooltip chrome.
        scope(v: NorelScope) => |s: &mut Self, v| s.scope = Some(v);
    }

    /// Builds the styled tooltip into an [`AnyView`] ready for `.tooltip(|w, cx| ...)`.
    #[must_use]
    pub fn build(self, window: &mut Window, cx: &mut App) -> AnyView {
        let (p, c) = scoped_chrome(self.scope.as_ref(), K::Tooltip, cx);
        let mut tip = match self.element {
            Some(f) => Tooltip::element(f),
            None => Tooltip::new(self.text.unwrap_or_default()),
        };
        if let Some((act, ctx)) = self.action {
            tip = tip.action(act.as_ref(), ctx.as_deref());
        }
        let cap = p.style.typography.caption_px;
        let s = tip.text_size(px(cap)).shadow(c.shadows.clone());
        let mut tip = os::apply_overlay_surface_chrome(s, &c, tb::norel_ui_font(cx));
        tip.style().refine(&self.style);
        tip.build(window, cx)
    }
}

impl_boiler!(NorelPopover, NorelTooltip);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_builders_preserve_configuration_and_defaults() {
        let d = NorelDialog::new("Confirm")
            .subtitle("Final")
            .width(px(520.0));
        let d = d.close_button(false).overlay_closable(false);
        let d = d
            .body(|_, _| div())
            .footer(|_, _| norel_dialog_footer([div().into_any_element()]));
        assert!(d.m.title == "Confirm" && d.subtitle.as_deref() == Some("Final"));
        assert!(d.width == Some(px(520.0)) && d.hide_close && d.m.non_closable);
        assert!(d.m.body.is_some() && d.m.footer.is_some());
        let s = NorelSheet::new("Inspector").placement(Placement::Left);
        let s = s.size(px(360.0)).resizable(false);
        let s = s.body(|_, _| div()).footer(|_, _| div());
        assert!(s.placement == Some(Placement::Left) && s.size == Some(px(360.0)));
        assert!(s.non_resizable && s.m.body.is_some() && s.m.footer.is_some());
        let p = NorelPopover::new("p").anchor(Anchor::BottomRight);
        let p = p.offset(px(8.0)).overlay_closable(false);
        let p = p.trigger(div()).scope(NorelScope::new());
        let p = p.content(|_, _, _| div());
        assert!(p.anchor == Anchor::BottomRight && p.offset == Some(px(8.0)));
        assert!(p.non_closable && p.trigger.is_some() && p.content.is_some());
        let t = NorelTooltip::new("Copy").scope(NorelScope::new());
        assert!(t.text.as_deref() == Some("Copy") && t.scope.is_some());
        let (e, sl) = (ease_out_cubic, popover_slide_origin_px);
        assert!(e(0.0) == 0.0 && e(1.0) == 1.0 && e(0.5) > 0.85);
        assert!(
            sl(Anchor::TopLeft) == -POPOVER_SLIDE_PX && sl(Anchor::BottomRight) == POPOVER_SLIDE_PX
        );
        let sh = tb::hard_offset_box_shadow(3.0, gpui_kit::black().alpha(0.8));
        assert!((scale_shadows_alpha(&[sh], 0.5)[0].color.a - 0.4).abs() < 1e-5);
    }
}
