//! Eight-language desktop extras: [`NorelAccordion`] (unclipped card, token dividers),
//! [`NorelPagination`] (`Role::Navigation` + native `NorelButton` cells inheriting all eight
//! `ButtonStyle`s) and [`NorelRating`] (focusable `Role::Slider` with full keyboard model).
//!
//! Zero `PresetId`, zero `paint_path` (SVG stars), zero permanent rounded clips: the upstream
//! accordion is always mounted with `.bordered(false)` and item roots never get a radius or fill.

use std::rc::Rc;

use gpui_kit::base::{Pagination as BasePagination, PaginationItem, PaginationState};
use gpui_kit::component::accordion::{Accordion, AccordionItem};
use gpui_kit::component::rating::Rating;
use gpui_kit::component::{Icon, IconName, Sizable as _, Size, v_flex};
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement,
    Refineable as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px, transparent_black,
};
use norel_design::spec::NorelScope;

use crate::a11y_focus::{
    FocusRingExt as _, FocusRingPlacement, SuppressMouseFocusExt as _, focus_ring_box_shadows,
    use_keyed_focus_handle,
};
use crate::button::NorelButton;
use crate::extras_style::{
    builder_setters, field_label_typography, impl_styled, page_label, rating_color,
    rating_key_target, resolve_accordion_visual,
};
use crate::scope::{resolve_scoped_preset, scoped_backdrop};
use crate::surface::paint_surface_container;
use crate::theme_bridge::{norel_mono_font, norel_ui_font, rgba_to_hsla};

type ToggleFn = Rc<dyn Fn(&[usize], &mut Window, &mut App)>;
type ChangeFn = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// One collapsible section of a [`NorelAccordion`].
pub struct NorelAccordionItem {
    title: SharedString,
    icon: Option<IconName>,
    open: bool,
    disabled: bool,
    children: Vec<AnyElement>,
}

impl NorelAccordionItem {
    /// Creates a closed, enabled section titled `title`.
    #[must_use]
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            icon: None,
            open: false,
            disabled: false,
            children: Vec::new(),
        }
    }

    builder_setters! {
        /// Leading title icon.
        icon(i: IconName) => icon = Some(i);
        /// Controlled open state (pair with [`NorelAccordion::on_toggle`]).
        open(o: bool) => open = o;
        /// Disables toggling this section.
        disabled(d: bool) => disabled = d;
    }
}

impl ParentElement for NorelAccordionItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Eight-language accordion card (upstream `Accordion::bordered(false)` inside the shared
/// `NorelSurface` card, concentric inset, Swiss `2px` ink / Tonal soft / hairline dividers).
#[derive(IntoElement)]
pub struct NorelAccordion {
    id: ElementId,
    items: Vec<NorelAccordionItem>,
    multiple: bool,
    disabled: bool,
    on_toggle: Option<ToggleFn>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelAccordion {
    /// Creates an empty single-open accordion with a stable [`ElementId`].
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            multiple: false,
            disabled: false,
            on_toggle: None,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Appends a section.
    #[must_use]
    pub fn item(mut self, item: NorelAccordionItem) -> Self {
        self.items.push(item);
        self
    }

    builder_setters! {
        /// Allows several sections to be open simultaneously.
        multiple(m: bool) => multiple = m;
        /// Disables every section.
        disabled(d: bool) => disabled = d;
        /// Called with the open section indices after each toggle.
        on_toggle(f: impl Fn(&[usize], &mut Window, &mut App) + 'static) =>
            on_toggle = Some(Rc::new(f));
        /// Applies an optional local [`NorelScope`] override.
        scope(s: NorelScope) => scope = Some(s);
    }
}

/// Applies Norel title/hover/divider chrome to one upstream item (no radius or fill on the
/// clipped item root; only the unclipped trigger row is rounded).
fn style_accordion_item(
    it: AccordionItem,
    item: NorelAccordionItem,
    title_style: StyleRefinement,
    (hover_bg, divider, last): (gpui_kit::Hsla, (f32, gpui_kit::Hsla), bool),
) -> AccordionItem {
    let (dw, dc) = divider;
    it.title(item.title)
        .when_some(item.icon, |it, icon| it.icon(icon))
        .open(item.open)
        .disabled(item.disabled)
        .bg(transparent_black())
        .title_style(title_style)
        .hover(move |s| s.bg(hover_bg))
        .map(|it| {
            if last || dw <= 0.0 {
                it.border_b_0()
            } else if dw > 1.5 {
                it.border_b_2().border_color(dc)
            } else {
                it.border_b_1().border_color(dc)
            }
        })
        .children(item.children)
}

impl RenderOnce for NorelAccordion {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let backdrop = scoped_backdrop(&preset, self.scope.as_ref(), cx);
        let v = resolve_accordion_visual(
            &preset.style,
            &preset.feedback,
            self.scope.unwrap_or_default(),
            backdrop,
        );
        let font = if v.title_mono {
            norel_mono_font(cx)
        } else {
            norel_ui_font(cx)
        };
        let title_style = StyleRefinement::default()
            .rounded(px(v.inner_radius_px))
            .font_family(font);
        let last = self.items.len().saturating_sub(1);
        let mut acc = Accordion::new(self.id)
            .bordered(false)
            .multiple(self.multiple)
            .disabled(self.disabled)
            .when_some(self.on_toggle, |a, f| {
                a.on_toggle_click(move |open, w, cx| f(open, w, cx))
            });
        for (ix, item) in self.items.into_iter().enumerate() {
            let chrome = (v.item_hover_bg, v.divider, ix == last);
            let ts = title_style.clone();
            acc = acc.item(move |it| style_accordion_item(it, item, ts, chrome));
        }
        let mut style = StyleRefinement::default().p(px(v.inset_px));
        style.refine(&self.style);
        let fg = rgba_to_hsla(preset.style.colors.on_surface);
        paint_surface_container(v.surface, fg, false, style, vec![acc.into_any_element()])
    }
}

/// Eight-language pagination (`gpui-base` `Pagination` landmark + native `NorelButton` cells).
#[derive(IntoElement)]
pub struct NorelPagination {
    id: ElementId,
    current: usize,
    total: usize,
    visible_pages: usize,
    compact: bool,
    disabled: bool,
    on_change: Option<ChangeFn>,
    aria_label: SharedString,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelPagination {
    /// Creates a single-page pagination with a stable [`ElementId`].
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            current: 1,
            total: 1,
            visible_pages: 5,
            compact: false,
            disabled: false,
            on_change: None,
            aria_label: "Pagination".into(),
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    builder_setters! {
        /// 1-based current page (clamped to `1..=total` like upstream).
        current_page(p: usize) => current = p;
        /// Total page count (minimum `1`).
        total_pages(t: usize) => total = t;
        /// Maximum visible page cells including ellipses (upstream minimum `5`).
        visible_pages(n: usize) => visible_pages = n;
        /// Compact mode: previous · mono `3 / 12` counter · next.
        compact(c: bool) => compact = c;
        /// Disables every cell.
        disabled(d: bool) => disabled = d;
        /// Accessible name of the navigation landmark (default `"Pagination"`).
        aria_label(l: impl Into<SharedString>) => aria_label = l.into();
        /// Called with the requested 1-based page (bounds/disabled/current guarded upstream).
        on_change(f: impl Fn(usize, &mut Window, &mut App) + 'static) =>
            on_change = Some(Rc::new(f));
        /// Applies an optional local [`NorelScope`] override.
        scope(s: NorelScope) => scope = Some(s);
    }
}

fn page_button(
    id: impl Into<ElementId>,
    state: &PaginationState,
    target: Option<usize>,
    scope: Option<NorelScope>,
) -> NorelButton {
    let st = state.clone();
    NorelButton::new(id)
        .xsmall()
        .disabled(target.is_none())
        .when_some(scope, |b, s| b.scope(s))
        .when_some(target, move |b, page| {
            b.on_click(move |_, w, cx| st.request_page(page, w, cx))
        })
}

impl RenderOnce for NorelPagination {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let st = &preset.style;
        let mut state = PaginationState::new(self.current, self.total)
            .visible_pages(self.visible_pages)
            .disabled(self.disabled);
        if let Some(f) = self.on_change {
            state = state.on_change(move |p, w, cx| f(p, w, cx));
        }
        let (cur, total, sc) = (state.current_page(), state.total_pages(), self.scope);
        let nav = |id: &'static str, target, icon, label: &'static str| {
            page_button(id, &state, target, sc)
                .ghost()
                .icon(icon)
                .aria_label(label)
        };
        let prev = nav(
            "prev",
            state.previous_page(),
            IconName::ChevronLeft,
            "Previous page",
        );
        let next = nav(
            "next",
            state.next_page(),
            IconName::ChevronRight,
            "Next page",
        );
        let mut root = BasePagination::new(self.id, state.clone())
            .accessibility_label(self.aria_label)
            .flex()
            .items_center()
            .gap(px(st.spacing.xs));
        root.style().refine(&self.style);
        root = root.child(prev);
        if self.compact {
            let counter = div()
                .px(px(st.spacing.xs))
                .font_family(norel_mono_font(cx))
                .text_size(px(st.typography.mono_px))
                .text_color(rgba_to_hsla(st.colors.on_surface))
                .child(format!("{cur} / {total}"));
            return root.child(counter).child(next);
        }
        for item in state.items() {
            root = match item {
                PaginationItem::Page(p) => {
                    let target = (!self.disabled).then_some(p);
                    let cell = page_button(("page", p), &state, target, sc)
                        .label(page_label(p, total, st.use_mono_ui))
                        .aria_label(format!("Page {p}"))
                        .selected(p == cur);
                    root.child(if p == cur {
                        cell.primary()
                    } else {
                        cell.ghost()
                    })
                }
                PaginationItem::Ellipsis(_) => root.child(
                    // Vertically centred SVG dots (a text `…` sits on the baseline, below the
                    // optical centre of the page numerals).
                    Icon::new(IconName::Ellipsis)
                        .small()
                        .mx(px(st.spacing.xxs))
                        .text_color(rgba_to_hsla(st.colors.on_surface_muted)),
                ),
            };
        }
        root.child(next)
    }
}

/// Eight-language star rating: focusable `Role::Slider` wrapper around upstream SVG [`Rating`].
#[derive(IntoElement)]
pub struct NorelRating {
    id: ElementId,
    value: usize,
    max: usize,
    label: Option<SharedString>,
    disabled: bool,
    size: Size,
    on_change: Option<ChangeFn>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelRating {
    /// Creates a 5-star rating with value `0` and a stable [`ElementId`].
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: 0,
            max: 5,
            label: None,
            disabled: false,
            size: Size::Medium,
            on_change: None,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    builder_setters! {
        /// Current value (clamped to `max` at render).
        value(v: usize) => value = v;
        /// Star count (default `5`).
        max(m: usize) => max = m;
        /// Visible caption and accessible name (default name `"Rating"`).
        label(l: impl Into<SharedString>) => label = Some(l.into());
        /// Disables pointer and keyboard interaction.
        disabled(d: bool) => disabled = d;
        /// Star icon [`Size`] (default `Size::Medium`).
        size(s: Size) => size = s;
        /// Called with the new value on click or key press.
        on_change(f: impl Fn(usize, &mut Window, &mut App) + 'static) =>
            on_change = Some(Rc::new(f));
        /// Applies an optional local [`NorelScope`] override.
        scope(s: NorelScope) => scope = Some(s);
    }
}

impl_styled!(NorelAccordion, NorelPagination, NorelRating);

impl RenderOnce for NorelRating {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let st = &preset.style;
        let (v, max, disabled) = (self.value.min(self.max), self.max, self.disabled);
        let fh = use_keyed_focus_handle((self.id.clone(), "rating-focus"), !disabled, window, cx);
        let ring = focus_ring_box_shadows(st, &preset.feedback, FocusRingPlacement::Outset);
        let name = self.label.clone().unwrap_or_else(|| "Rating".into());
        let (key_cb, click_cb) = (self.on_change.clone(), self.on_change);
        let stars = Rating::new((self.id.clone(), "stars"))
            .max(max)
            .value(v)
            .with_size(self.size)
            .disabled(disabled)
            .color(rating_color(st))
            .when_some(click_cb, |r, f| r.on_click(move |n, w, cx| f(*n, w, cx)));
        let slider = div()
            .id(self.id)
            .flex()
            .items_center()
            .rounded(px(st.radius.sm))
            .role(Role::Slider)
            .aria_label(name)
            .aria_value(format!("{v} of {max}"))
            .aria_numeric_value(v as f64)
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(max as f64)
            .suppress_mouse_focus()
            .when(!disabled, |t| t.track_focus(&fh))
            .when(!disabled, |t| t.norel_focus_ring(Vec::new(), ring))
            .when_some(key_cb.filter(|_| !disabled), move |t, cb| {
                t.on_key_down(move |ev, w, cx| {
                    let ks = &ev.keystroke;
                    let modified = ks.modifiers.modified();
                    if let Some(n) = rating_key_target(&ks.key, modified, v, max) {
                        if n != v {
                            cb(n, w, cx);
                        }
                        cx.stop_propagation();
                    }
                })
            })
            .when(disabled, |t| t.opacity(0.55))
            .child(stars);
        let mut col = v_flex().gap(px(st.spacing.xs));
        col.style().refine(&self.style);
        let scope = self.scope.unwrap_or_default();
        let (label_px, label_weight) = field_label_typography(st, &scope);
        col.when_some(self.label, |c, l| {
            c.child(
                div()
                    .text_size(px(label_px))
                    .font_weight(label_weight)
                    .text_color(rgba_to_hsla(st.colors.on_surface))
                    .child(l),
            )
        })
        .child(slider)
    }
}
