//! Six-language adaptive segmented selector ([`NorelSegmentedControl`]) driven by [`CardStyle`]
//! tokens with zero backend feature gates and zero permanent rounded overflow clipping.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement, Refineable as _, RenderOnce, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::spec::{NorelScope, SurfaceLevel};

use crate::indicator_glide::{
    NavBoundsBook, RelativeSlot, item_bounds_observer, request_glide_frame,
    sample_horizontal_glide, stack_bounds_observer,
};
use crate::scope::{resolve_scoped_preset, scoped_surface_bg};
use crate::segmented_style::{
    SegmentMetrics, SegmentedVisual, resolve_card_style, resolve_segment_metrics,
    resolve_segmented_visual,
};

type SegmentChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

/// Single selectable option inside [`NorelSegmentedControl`].
#[derive(Clone)]
pub struct NorelSegmentItem {
    /// Stable option value passed back to `on_change` and matched against `selected`.
    pub value: SharedString,
    /// Visible option label.
    pub label: SharedString,
    /// Optional leading icon.
    pub icon: Option<IconName>,
    /// Disables interaction for this individual segment.
    pub disabled: bool,
}

impl NorelSegmentItem {
    /// Creates a new enabled segment option with `value` and `label`.
    #[must_use]
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }

    /// Attaches an optional leading icon.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Marks this segment option as disabled.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Height and padding preset for [`NorelSegmentedControl`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum NorelSegmentSize {
    /// Ultra-compact inspector / toolbar size (`22px`).
    XSmall,
    /// Compact desktop control (`24px`).
    Small,
    /// Follows `preset.style.density` and local `NorelScope::density`.
    #[default]
    Auto,
    /// Standard control (`28px`).
    Medium,
    /// Roomy control (`34px`).
    Large,
}

/// Multi-option segmented selector morphing automatically across all six `CardStyle` paradigms:
/// `HairlineBox`, `BorderlessTonal`, `EditorialRule`, `SpecularGlass`, `BeveledChassis`, and
/// `HardOffsetCard`.
#[derive(IntoElement)]
pub struct NorelSegmentedControl {
    id: ElementId,
    items: Vec<NorelSegmentItem>,
    selected: SharedString,
    size: NorelSegmentSize,
    full_width: bool,
    disabled: bool,
    scope: Option<NorelScope>,
    on_change: Option<SegmentChangeHandler>,
    style: StyleRefinement,
}

impl NorelSegmentedControl {
    /// Creates a new segmented selector keyed by `id` with `items` and active `selected` value.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        items: Vec<NorelSegmentItem>,
        selected: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            items,
            selected: selected.into(),
            size: NorelSegmentSize::default(),
            full_width: true,
            disabled: false,
            scope: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the [`NorelSegmentSize`].
    #[must_use]
    pub fn size(mut self, size: NorelSegmentSize) -> Self {
        self.size = size;
        self
    }

    /// Shorthand for `.size(NorelSegmentSize::XSmall)`.
    #[must_use]
    pub fn xsmall(self) -> Self {
        self.size(NorelSegmentSize::XSmall)
    }

    /// Shorthand for `.size(NorelSegmentSize::Small)`.
    #[must_use]
    pub fn small(self) -> Self {
        self.size(NorelSegmentSize::Small)
    }

    /// Shorthand for `.size(NorelSegmentSize::Medium)`.
    #[must_use]
    pub fn medium(self) -> Self {
        self.size(NorelSegmentSize::Medium)
    }

    /// Shorthand for `.size(NorelSegmentSize::Large)`.
    #[must_use]
    pub fn large(self) -> Self {
        self.size(NorelSegmentSize::Large)
    }

    /// Stretches the control and divides segments evenly across available width (default `true`).
    #[must_use]
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Disables all segment interactions.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Applies an explicit local [`NorelScope`] override.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }

    /// Registers a change callback invoked when a different enabled segment is clicked.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for NorelSegmentedControl {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelSegmentedControl {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = resolve_scoped_preset(self.scope.as_ref(), cx);
        let translucent =
            scoped_surface_bg(&preset, self.scope.as_ref(), SurfaceLevel::Default, cx).a < 255;
        let card_style = resolve_card_style(self.scope.as_ref(), &preset.style);
        let metrics = resolve_segment_metrics(self.size, &preset, self.scope.as_ref());
        let visual =
            resolve_segmented_visual(card_style, &preset.style, self.scope.as_ref(), translucent);
        let layout_key =
            ((card_style as u64) << 8) | ((self.size as u64) << 1) | u64::from(self.full_width);
        let (book, gliding) = sample_horizontal_glide(
            &self.id,
            &self.selected,
            layout_key,
            preset.motion.spring_move,
            window,
            cx,
        );
        let show_settled = gliding.is_none();

        let mut row = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .min_w(px(0.0))
            .when(self.full_width, |d| d.w_full())
            .when(!self.full_width, |d| d.flex_shrink_0())
            .p(px(visual.track_pad))
            .gap(px(visual.track_gap))
            .rounded(px(visual.track_radius))
            .bg(visual.track_bg)
            .when_some(visual.track_border, |d, (w, color)| {
                d.border(px(w)).border_color(color)
            })
            .when_some(visual.track_bottom_rule, |d, color| {
                d.border_b_1().border_color(color)
            })
            .when(!visual.track_shadows.is_empty(), |d| {
                d.shadow(visual.track_shadows.clone())
            })
            .when(self.disabled, |d| d.opacity(0.48))
            .child(stack_bounds_observer(Rc::clone(&book)))
            .when_some(gliding, |d, rect| {
                d.child(render_segment_glide(rect, &visual))
            });

        for (idx, item) in self.items.into_iter().enumerate() {
            let active = item.value == self.selected;
            let item_disabled = self.disabled || item.disabled;
            row = row.child(render_segment_item(
                &self.id,
                idx,
                item,
                active,
                show_settled,
                item_disabled,
                self.full_width,
                metrics,
                &visual,
                &book,
                &self.on_change,
            ));
        }

        row.style().refine(&self.style);
        row.when_some(visual.track_top_rim, |d, rim| {
            d.child(top_rim_overlay((visual.track_radius - 1.0).max(0.0), rim))
        })
    }
}

fn render_segment_glide(rect: RelativeSlot, v: &SegmentedVisual) -> AnyElement {
    apply_active_segment(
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
        d.child(top_rim_overlay((v.item_radius - 1.0).max(0.0), rim))
    })
    .child(request_glide_frame())
    .into_any_element()
}

fn top_rim_overlay(radius: f32, rim: Hsla) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .rounded(px(radius))
        .border_t_1()
        .border_color(rim)
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_segment_item(
    parent_id: &ElementId,
    idx: usize,
    item: NorelSegmentItem,
    active: bool,
    show_settled: bool,
    disabled: bool,
    full_width: bool,
    metrics: SegmentMetrics,
    v: &SegmentedVisual,
    book: &Rc<RefCell<NavBoundsBook>>,
    on_change: &Option<SegmentChangeHandler>,
) -> AnyElement {
    let (hover_bg, hover_fg) = (v.hover_bg, v.hover_fg);
    let value = item.value.clone();
    let cb = on_change.clone();
    let item_id = (parent_id.clone(), SharedString::from(format!("seg-{idx}")));
    let settled_active = active && show_settled;
    let b_all: f32 = if settled_active && v.active_border.is_some() {
        1.0
    } else {
        0.0
    };
    let b_bot = if settled_active && v.active_bottom_bar.is_some() {
        (2.0 - b_all).max(0.0)
    } else {
        0.0
    };

    let row = div()
        .id(item_id)
        .relative()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(metrics.gap))
        .when(full_width, |d| d.flex_1().min_w(px(0.0)))
        .when(!full_width, |d| d.flex_shrink_0())
        .h(px(metrics.item_height))
        .px(px(metrics.pad_x))
        .rounded(px(v.item_radius))
        .when(idx > 0, |d| {
            d.when_some(v.item_divider, |el, c| el.border_l_1().border_color(c))
        })
        .when(settled_active, |d| apply_active_segment(d, v))
        .when(!settled_active && v.editorial_inactive_pb, |d| {
            d.pb(px(2.0))
        })
        .when(disabled, |d| d.cursor_not_allowed().opacity(0.48))
        .when(!disabled, |d| {
            d.cursor_pointer()
                .when(!active, |el| {
                    el.hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                })
                .on_click(move |_, window, cx| {
                    if !active && let Some(handler) = &cb {
                        handler(&value, window, cx);
                    }
                })
        })
        .child(item_bounds_observer(
            Rc::clone(book),
            item.value,
            b_all,
            b_bot,
        ));

    attach_segment_content(row, item.icon, item.label, active, metrics, v)
        .when_some(
            settled_active.then_some(v.active_top_rim).flatten(),
            |d, rim| d.child(top_rim_overlay((v.item_radius - 1.0).max(0.0), rim)),
        )
        .into_any_element()
}

fn attach_segment_content<E: ParentElement>(
    mut el: E,
    icon: Option<IconName>,
    label: SharedString,
    active: bool,
    metrics: SegmentMetrics,
    v: &SegmentedVisual,
) -> E {
    let fg = if active { v.active_fg } else { v.inactive_fg };
    let weight = if active {
        v.active_weight
    } else {
        FontWeight::NORMAL
    };
    if let Some(led) = active.then_some(v.active_led).flatten() {
        el = el.child(
            div()
                .flex_shrink_0()
                .w(px(4.0))
                .h(px(4.0))
                .rounded_full()
                .bg(led),
        );
    }
    if let Some(ic) = icon {
        el = el.child(Icon::new(ic).size(px(metrics.icon_px)).text_color(fg));
    }
    el.child(
        div()
            .min_w(px(0.0))
            .text_size(px(metrics.font_px))
            .font_weight(weight)
            .text_color(fg)
            .whitespace_nowrap()
            .child(label),
    )
}

fn apply_active_segment<E: Styled>(el: E, v: &SegmentedVisual) -> E {
    let mut el = el.bg(v.active_bg);
    if let Some(c) = v.active_border {
        el = el.border_1().border_color(c);
    }
    if let Some(c) = v.active_bottom_bar {
        el = el.border_b_2().border_color(c);
    }
    if !v.active_shadows.is_empty() {
        el = el.shadow(v.active_shadows.clone());
    }
    el
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segment_builders_preserve_contract_and_defaults() {
        let item = NorelSegmentItem::new("grid", "Grid")
            .icon(IconName::LayoutDashboard)
            .disabled(true);
        assert_eq!(item.value.as_ref(), "grid");
        assert_eq!(item.label.as_ref(), "Grid");
        assert!(item.icon.is_some() && item.disabled);

        let control = NorelSegmentedControl::new("seg-test", vec![item], "grid")
            .small()
            .full_width(false)
            .disabled(true);
        assert_eq!(control.size, NorelSegmentSize::Small);
        assert!(!control.full_width && control.disabled);
    }
}
