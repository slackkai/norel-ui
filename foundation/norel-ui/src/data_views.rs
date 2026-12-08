//! Six-language frames for upstream `DataTable`, stateless `Table`, virtual lists, and `Tree`
//! views with zero double borders and zero permanent `FastRoundedClip` overhead.

use gpui_kit::component::table::{DataTable, TableDelegate};
use gpui_kit::component::tree::Tree;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{
    AnyElement, App, Div, FontWeight as Fw, Hsla, IntoElement, ParentElement as _, Pixels,
    Refineable as _, RenderOnce, SharedString, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::pal::BackdropCapability;
use norel_design::preset::DesignPreset;
use norel_design::spec::{BorderStyle, NorelScope, StyleSpec, SurfaceLevel};

use crate::badge::NorelBadge;
use crate::bars::NorelStatusBar;
use crate::scope::{resolve_scoped_preset, scoped_backdrop, scoped_heading_font};
use crate::surface::NorelSurface;
use crate::surface_style::{SurfaceRequest, resolve_surface_visual};
use crate::theme_bridge::{color_with_alpha, rgba_to_hsla};

/// Default body heights for [`NorelTableFrame`] and [`NorelTreeFrame`] in logical pixels.
pub const DEFAULT_TABLE_BODY_HEIGHT_PX: f32 = 280.0;
pub const DEFAULT_TREE_BODY_HEIGHT_PX: f32 = 240.0;

enum FrameFooter {
    StatusBar(Box<NorelStatusBar>),
    Element(AnyElement),
}

#[derive(Default)]
struct FrameMeta {
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    count_badge: Option<SharedString>,
    header_action: Option<AnyElement>,
    toolbar: Option<AnyElement>,
    footer: Option<FrameFooter>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

struct FrameSlots {
    content: AnyElement,
    body_height: Pixels,
    meta: FrameMeta,
}

impl FrameSlots {
    fn new(el: impl IntoElement, h: f32) -> Self {
        Self {
            content: el.into_any_element(),
            body_height: px(h),
            meta: FrameMeta::default(),
        }
    }
}

macro_rules! frame_ops {
    ($($(#[$m:meta])* $f:ident($a:ident: $t:ty) => $body:expr;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(mut self, $a: $t) -> Self { $body(&mut self.0, $a); self })*
    };
}

macro_rules! impl_frame_common {
    ($ty:ident, $padded:expr) => {
        impl $ty {
            frame_ops! {
                /// Sets the header title (rendered with [`scoped_heading_font`]).
                title(v: impl Into<SharedString>) => |s: &mut FrameSlots, v| s.meta.title = Some(Into::into(v));
                /// Sets a muted header subtitle below the title.
                subtitle(v: impl Into<SharedString>) => |s: &mut FrameSlots, v| s.meta.subtitle = Some(Into::into(v));
                /// Displays a compact [`NorelBadge`] count pill beside the header title.
                count_badge(v: impl Into<SharedString>) => |s: &mut FrameSlots, v| s.meta.count_badge = Some(Into::into(v));
                /// Attaches a toolbar strip separated by crisp dividers.
                toolbar(el: impl IntoElement) => |s: &mut FrameSlots, e| s.meta.toolbar = Some(IntoElement::into_any_element(e));
                /// Sets the explicit body viewport height.
                body_height(h: Pixels) => |s: &mut FrameSlots, h: Pixels| s.body_height = h.max(px(0.0));
                /// Applies a local [`NorelScope`] override to the card, badge, and dividers.
                scope(sc: NorelScope) => |s: &mut FrameSlots, sc| s.meta.scope = Some(sc);
            }
        }
        impl Styled for $ty {
            fn style(&mut self) -> &mut StyleRefinement { &mut self.0.meta.style }
        }
        impl RenderOnce for $ty {
            fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement { render_frame(self.0, $padded, cx) }
        }
    };
}

/// Six-language card frame hosting upstream [`DataTable`], stateless `Table`, or custom virtual
/// lists while separating outer card radii from inner rectangular `.overflow_hidden()`.
#[derive(IntoElement)]
pub struct NorelTableFrame(FrameSlots);

impl_frame_common!(NorelTableFrame, false);

impl NorelTableFrame {
    /// Wraps an upstream [`DataTable`], enforcing `.bordered(false)` to prevent double borders.
    #[must_use]
    pub fn from_data_table<D: TableDelegate>(table: DataTable<D>) -> Self {
        Self::new(table.bordered(false))
    }

    /// Wraps a stateless `Table` or virtual list without chaining `.rounded(...)` onto the body.
    #[must_use]
    pub fn new(content: impl IntoElement) -> Self {
        Self(FrameSlots::new(content, DEFAULT_TABLE_BODY_HEIGHT_PX))
    }

    frame_ops! {
        /// Places a trailing action element on the right side of the header.
        header_action(a: impl IntoElement) => |s: &mut FrameSlots, a| s.meta.header_action = Some(IntoElement::into_any_element(a));
        /// Attaches a [`NorelStatusBar`] footer along the bottom edge of the table frame.
        footer(bar: NorelStatusBar) => |s: &mut FrameSlots, b| s.meta.footer = Some(FrameFooter::StatusBar(Box::new(b)));
        /// Attaches a custom footer element separated from the table body by a crisp divider.
        footer_element(el: impl IntoElement) => |s: &mut FrameSlots, e| s.meta.footer = Some(FrameFooter::Element(IntoElement::into_any_element(e)));
    }
}

/// Six-language structural inset card hosting an upstream hierarchical [`Tree`] (or custom tree
/// element) with zero permanent `.rounded().overflow_hidden()`.
#[derive(IntoElement)]
pub struct NorelTreeFrame(FrameSlots);

impl_frame_common!(NorelTreeFrame, true);

impl NorelTreeFrame {
    /// Wraps an upstream [`Tree`] inside a six-language inset card.
    #[must_use]
    pub fn new(tree: Tree) -> Self {
        Self::from_element(tree)
    }

    /// Wraps any custom tree or outline element inside a six-language inset card.
    #[must_use]
    pub fn from_element(element: impl IntoElement) -> Self {
        Self(FrameSlots::new(element, DEFAULT_TREE_BODY_HEIGHT_PX))
    }

    frame_ops! {
        /// Attaches a custom footer element separated from the tree body by a crisp divider.
        footer(el: impl IntoElement) => |s: &mut FrameSlots, e| s.meta.footer = Some(FrameFooter::Element(IntoElement::into_any_element(e)));
    }
}

#[derive(Clone, Copy, Debug)]
struct FrameChrome {
    divider_h: f32,
    divider_color: Hsla,
    inner_radius: f32,
    inset_x: f32,
    inset_y: f32,
    bold_ink: bool,
}

fn resolve_frame_chrome(
    preset: &DesignPreset,
    scope: Option<&NorelScope>,
    backdrop: BackdropCapability,
) -> FrameChrome {
    let style = &preset.style;
    let sc = scope.copied().unwrap_or_default();
    let req = SurfaceRequest::scoped_box(SurfaceLevel::Default, true, sc, backdrop);
    let r = resolve_surface_visual(style, &preset.feedback, req).radius;
    let bold_ink = style.border_style == BorderStyle::BoldInk;
    let a = if backdrop.is_translucent() && !bold_ink {
        style.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let divider_color = match (style.border_style, sc.accent_override) {
        (BorderStyle::BoldInk, _) => rgba_to_hsla(style.colors.outline),
        (BorderStyle::BeveledChassis, _) => color_with_alpha(style.colors.outline, 0.55 * a),
        (_, Some(acc)) => color_with_alpha(acc, 0.45 * a),
        _ => color_with_alpha(style.colors.outline_variant, a),
    };
    let bw = if bold_ink { 2.0 } else { 1.0 };
    let inset_x = match r {
        x if x >= 12.0 => 6.0,
        x if x > 0.0 => 2.0,
        _ => 0.0,
    };
    let inset_y = if r > 0.0 { (r * 0.45).max(4.0) } else { 0.0 };
    FrameChrome {
        divider_h: bw,
        divider_color,
        inner_radius: (r - bw).max(0.0),
        inset_x,
        inset_y,
        bold_ink,
    }
}

fn full_box() -> Div {
    div().w_full().min_w(px(0.0))
}
fn frame_divider(c: FrameChrome) -> Div {
    div()
        .flex_shrink_0()
        .w_full()
        .h(px(c.divider_h))
        .bg(c.divider_color)
}
fn slot_band(el: AnyElement) -> Div {
    let b = full_box().flex_shrink_0();
    b.px(px(12.0)).py(px(8.0)).child(el)
}
fn text_div(sz: f32, color: Hsla) -> Div {
    div().text_size(px(sz)).text_color(color)
}

fn render_header(
    m: &mut FrameMeta,
    st: &StyleSpec,
    font: SharedString,
    c: FrameChrome,
) -> Option<Div> {
    let (title, sub) = (m.title.take(), m.subtitle.take());
    let (btxt, act) = (m.count_badge.take(), m.header_action.take());
    if title.is_none() && sub.is_none() && btxt.is_none() && act.is_none() {
        return None;
    }
    let fg = rgba_to_hsla(st.colors.on_surface);
    let muted = rgba_to_hsla(st.colors.on_surface_muted);
    let wt = if c.bold_ink {
        Fw::EXTRA_BOLD
    } else {
        Fw::SEMIBOLD
    };
    let badge = btxt.map(|t| {
        NorelBadge::new(t)
            .small()
            .when_some(m.scope, NorelBadge::scope)
    });
    let t_el = title.map(|t| {
        let d = text_div(st.typography.subheading_px, fg);
        d.font_family(font).font_weight(wt).child(t)
    });
    let row = (t_el.is_some() || badge.is_some()).then(|| {
        let mut r = h_flex().flex_wrap().items_center();
        r = r.gap(px(8.0)).min_w(px(0.0));
        r.when_some(t_el, |d, el| d.child(el))
            .when_some(badge, |d, b| d.child(b))
    });
    let mut left = v_flex().flex_1().min_w(px(0.0));
    left = left.gap(px(2.0)).when_some(row, |d, r| d.child(r));
    if let Some(s) = sub {
        left = left.child(text_div(st.typography.caption_px, muted).child(s));
    }
    let mut hdr = h_flex().flex_shrink_0().w_full().min_w(px(0.0));
    hdr = hdr.items_center().justify_between().gap(px(10.0));
    hdr = hdr.px(px(14.0)).py(px(10.0)).child(left);
    Some(hdr.when_some(act, |d, el| d.child(div().flex_shrink_0().child(el))))
}

fn render_frame(mut slots: FrameSlots, padded: bool, cx: &App) -> NorelSurface {
    let sc = slots.meta.scope;
    let preset = resolve_scoped_preset(sc.as_ref(), cx);
    let bd = scoped_backdrop(&preset, sc.as_ref(), cx);
    let ch = resolve_frame_chrome(&preset, sc.as_ref(), bd);
    let font = scoped_heading_font(&preset, cx);
    let hdr = render_header(&mut slots.meta, &preset.style, font, ch);
    let min = if padded { 6.0_f32 } else { 0.0 };
    let edge = |on: bool| if on { min } else { ch.inset_y.max(min) };
    let pt = edge(hdr.is_some() || slots.meta.toolbar.is_some());
    let pb = edge(slots.meta.footer.is_some());
    let mut s = NorelSurface::panel().flex().flex_col();
    s = s.w_full().min_w(px(0.0)).min_h(px(0.0));
    if let Some(local) = sc {
        s = s.scope(local);
    }
    s.style().refine(&slots.meta.style);
    let inner = full_box().h(slots.body_height).overflow_hidden();
    let body = full_box().px(px(ch.inset_x.max(min))).pt(px(pt));
    let body = body.pb(px(pb)).child(inner.child(slots.content));
    if let Some(el) = hdr {
        s = s.child(el).child(frame_divider(ch));
    }
    if let Some(bar) = slots.meta.toolbar {
        s = s.child(slot_band(bar)).child(frame_divider(ch));
    }
    s = s.child(body);
    match slots.meta.footer {
        Some(FrameFooter::StatusBar(bar)) => s.child(
            bar.when_some(sc, NorelStatusBar::scope)
                .rounded_b(px(ch.inner_radius)),
        ),
        Some(FrameFooter::Element(el)) => s.child(frame_divider(ch)).child(slot_band(el)),
        None => s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignPreset, SeedColor};
    use norel_design::spec::ThemeMode as M;

    #[test]
    fn table_and_tree_frame_defaults_and_scope_chrome_match_contract() {
        let sc = NorelScope::new().with_border_style(BorderStyle::BoldInk);
        let t = NorelTableFrame::new(div()).title("Rows").subtitle("Live");
        let t = t.count_badge("42").header_action(div()).toolbar(div());
        let t = t.footer(NorelStatusBar::new()).body_height(px(320.0));
        let t = t.scope(sc);
        assert!(t.0.meta.title.as_deref() == Some("Rows") && t.0.meta.header_action.is_some());
        assert!(t.0.meta.count_badge.as_deref() == Some("42") && t.0.body_height == px(320.0));
        assert!(t.0.meta.scope == Some(sc));
        let dt = NorelTableFrame::new(div()).footer_element(div());
        assert_eq!(dt.0.body_height, px(DEFAULT_TABLE_BODY_HEIGHT_PX));
        let tr = NorelTreeFrame::from_element(div())
            .title("Arch")
            .subtitle("Tree");
        let tr = tr.count_badge("9").toolbar(div()).footer(div());
        let tr = tr.body_height(px(180.0)).scope(sc);
        assert!(tr.0.meta.title.as_deref() == Some("Arch") && tr.0.body_height == px(180.0));
        let dtr = NorelTreeFrame::from_element(div());
        assert_eq!(dtr.0.body_height, px(DEFAULT_TREE_BODY_HEIGHT_PX));

        let w = PlatformCapabilities::windows_runtime(26_100, false, true);
        let sw = DesignPreset::swiss(M::Light);
        let to = DesignPreset::tonal(M::Dark, SeedColor::Indigo);
        let at = DesignPreset::atmosphere(M::Dark, w);
        let ch = |p: &DesignPreset, s| resolve_frame_chrome(p, s, BackdropCapability::Opaque);
        let (cs, ct) = (ch(&sw, None), ch(&to, None));
        assert!(cs.bold_ink && (cs.divider_h - 2.0).abs() < 1e-4 && cs.inner_radius == 0.0);
        assert!(!ct.bold_ink && (ct.divider_h - 1.0).abs() < 1e-4);
        assert!(ct.inset_x >= 6.0 && ct.inset_y >= 8.0);
        let fsc = NorelScope::from_preset(&sw);
        let cf = ch(&fsc.apply_to_preset(&at), Some(&fsc));
        assert!(cf.bold_ink && (cf.divider_h - 2.0).abs() < 1e-4);
    }
}
