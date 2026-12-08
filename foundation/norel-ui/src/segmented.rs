//! Six-language adaptive segmented selector ([`NorelSegmentedControl`]) driven by [`CardStyle`]
//! tokens with zero backend feature gates and zero permanent rounded overflow clipping.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::component::{Icon, IconName, h_flex};
use gpui_kit::{
    AnyElement, App, BoxShadow, Div, ElementId, FocusHandle, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, Orientation, ParentElement, Refineable as _, RenderOnce,
    Role, SharedString, Stateful, StatefulInteractiveElement as _, StyleRefinement, Styled,
    Toggled, Window, div, prelude::FluentBuilder, px,
};
use norel_design::spec::{NorelScope, SurfaceLevel};

use crate::a11y_focus::{
    A11yProps, FocusRingExt as _, FocusRingPlacement, RovingAxis, focus_ring_box_shadows,
    roving_move_for_key, roving_step_index, roving_tab_stop_index, use_keyed_focus_handle,
};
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

macro_rules! seg_setters {
    ($($(#[$m:meta])* $f:ident($a:ident: $t:ty) => $field:ident = $val:expr;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(mut self, $a: $t) -> Self { self.$field = $val; self })*
    };
    (sizes $($(#[$m:meta])* $f:ident => $v:ident;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(self) -> Self { self.size(NorelSegmentSize::$v) })*
    };
}

impl NorelSegmentItem {
    /// Creates a new enabled segment option with `value` and `label`.
    #[must_use]
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        let (value, label) = (value.into(), label.into());
        Self {
            value,
            label,
            icon: None,
            disabled: false,
        }
    }

    seg_setters! {
        /// Attaches an optional leading icon.
        icon(icon: IconName) => icon = Some(icon);
        /// Marks this segment option as disabled.
        disabled(disabled: bool) => disabled = disabled;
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

    seg_setters! {
        /// Sets the [`NorelSegmentSize`].
        size(size: NorelSegmentSize) => size = size;
        /// Stretches the control and divides segments evenly across available width (default `true`).
        full_width(full_width: bool) => full_width = full_width;
        /// Disables all segment interactions.
        disabled(disabled: bool) => disabled = disabled;
        /// Applies an explicit local [`NorelScope`] override.
        scope(scope: NorelScope) => scope = Some(scope);
    }

    seg_setters! { sizes
        /// Shorthand for `.size(NorelSegmentSize::XSmall)`.
        xsmall => XSmall;
        /// Shorthand for `.size(NorelSegmentSize::Small)`.
        small => Small;
        /// Shorthand for `.size(NorelSegmentSize::Medium)`.
        medium => Medium;
        /// Shorthand for `.size(NorelSegmentSize::Large)`.
        large => Large;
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
        let sc = self.scope.as_ref();
        let preset = resolve_scoped_preset(sc, cx);
        let tr = scoped_surface_bg(&preset, sc, SurfaceLevel::Default, cx).a < 255;
        let card = resolve_card_style(sc, &preset.style);
        let metrics = resolve_segment_metrics(self.size, &preset, sc);
        let visual = resolve_segmented_visual(card, &preset.style, sc, tr);
        let lkey = ((card as u64) << 8) | ((self.size as u64) << 1) | u64::from(self.full_width);
        let sp = preset.motion.spring_move;
        let (book, gliding) =
            sample_horizontal_glide(&self.id, &self.selected, lkey, sp, window, cx);
        let ring =
            focus_ring_box_shadows(&preset.style, &preset.feedback, FocusRingPlacement::Inset);
        let sel_idx = self.items.iter().position(|it| it.value == self.selected);
        let disabled: Vec<bool> = self
            .items
            .iter()
            .map(|it| self.disabled || it.disabled)
            .collect();
        let stop = roving_tab_stop_index(sel_idx, self.items.len(), |i| disabled[i]);
        let handles: Vec<FocusHandle> = (0..self.items.len())
            .map(|i| {
                let k = (self.id.clone(), format!("seg-focus-{i}"));
                use_keyed_focus_handle(k, stop == Some(i), window, cx)
            })
            .collect();
        let values: Vec<SharedString> = self.items.iter().map(|it| it.value.clone()).collect();
        let mut row = build_segment_track(
            &self.id,
            self.full_width,
            self.disabled,
            &visual,
            &book,
            gliding,
        );
        if !self.disabled && !self.items.is_empty() {
            let keys = (handles.clone(), values, disabled.clone());
            let sel = (sel_idx, self.selected.clone());
            row = attach_segment_roving_keys(row, keys, sel, self.on_change.clone());
        }
        let ctx: SegCtx<'_> = (
            &self.id,
            self.items.len(),
            gliding.is_none(),
            self.full_width,
            metrics,
            &visual,
            &ring,
            &book,
            &self.on_change,
        );
        for (idx, (item, handle)) in self.items.into_iter().zip(handles).enumerate() {
            let active = item.value == self.selected;
            row = row.child(render_segment_item(
                ctx,
                idx,
                item,
                (active, disabled[idx]),
                handle,
                window,
            ));
        }
        row.style().refine(&self.style);
        row.when_some(visual.track_top_rim, |d, rim| {
            d.child(top_rim_overlay((visual.track_radius - 1.0).max(0.0), rim))
        })
        .a11y_disabled(self.disabled)
    }
}

type SegCtx<'a> = (
    &'a ElementId,
    usize,
    bool,
    bool,
    SegmentMetrics,
    &'a SegmentedVisual,
    &'a [BoxShadow],
    &'a Rc<RefCell<NavBoundsBook>>,
    &'a Option<SegmentChangeHandler>,
);

fn build_segment_track(
    id: &ElementId,
    full_width: bool,
    disabled: bool,
    v: &SegmentedVisual,
    book: &Rc<RefCell<NavBoundsBook>>,
    gliding: Option<RelativeSlot>,
) -> Stateful<Div> {
    let t = h_flex().id(id.clone()).relative().min_w(px(0.0));
    let t = t
        .when(full_width, Styled::w_full)
        .when(!full_width, Styled::flex_shrink_0);
    let t = t
        .p(px(v.track_pad))
        .gap(px(v.track_gap))
        .rounded(px(v.track_radius))
        .bg(v.track_bg);
    let track = t
        .when_some(v.track_border, |d, (w, c)| d.border(px(w)).border_color(c))
        .when_some(v.track_bottom_rule, |d, c| d.border_b_1().border_color(c))
        .when(!v.track_shadows.is_empty(), |d| {
            d.shadow(v.track_shadows.clone())
        })
        .when(disabled, |d| d.opacity(0.48))
        .child(stack_bounds_observer(Rc::clone(book)))
        .when_some(gliding, |d, rect| d.child(render_segment_glide(rect, v)));
    let a11y = A11yProps {
        role: Some(Role::RadioGroup),
        orientation: Some(Orientation::Horizontal),
        ..Default::default()
    };
    a11y.apply(track)
}

type RovingKeyData = (Vec<FocusHandle>, Vec<SharedString>, Vec<bool>);

fn attach_segment_roving_keys(
    row: Stateful<Div>,
    (handles, values, disabled): RovingKeyData,
    (selected_idx, current_selected): (Option<usize>, SharedString),
    on_change: Option<SegmentChangeHandler>,
) -> Stateful<Div> {
    row.on_key_down(move |ev, win, cx| {
        let Some(mv) = roving_move_for_key(&ev.keystroke, RovingAxis::Horizontal) else {
            return;
        };
        let cur = handles
            .iter()
            .position(|h| h.is_focused(win))
            .or(selected_idx)
            .unwrap_or(0);
        let Some(next) = roving_step_index(cur, values.len(), |i| disabled[i], mv, true) else {
            return;
        };
        handles[next].focus(win, cx);
        if let Some(cb) = &on_change
            && values[next] != current_selected
        {
            cb(&values[next], win, cx);
        }
        cx.stop_propagation();
    })
}

fn render_segment_glide(rect: RelativeSlot, v: &SegmentedVisual) -> AnyElement {
    let s = div().absolute().left(px(rect.x)).top(px(rect.y));
    let s = s
        .w(px(rect.width))
        .h(px(rect.height))
        .rounded(px(v.item_radius));
    apply_active_segment(s, v)
        .when_some(v.active_top_rim, |d, rim| {
            d.child(top_rim_overlay((v.item_radius - 1.0).max(0.0), rim))
        })
        .child(request_glide_frame())
        .into_any_element()
}

fn top_rim_overlay(radius: f32, rim: Hsla) -> AnyElement {
    let d = div().absolute().inset_0().rounded(px(radius));
    d.border_t_1().border_color(rim).into_any_element()
}

fn render_segment_item(
    (parent_id, len, show_settled, full_width, metrics, v, ring, book, on_change): SegCtx<'_>,
    idx: usize,
    item: NorelSegmentItem,
    (active, disabled): (bool, bool),
    handle: FocusHandle,
    window: &Window,
) -> AnyElement {
    let (hbg, hfg, val, cb) = (
        v.hover_bg,
        v.hover_fg,
        item.value.clone(),
        on_change.clone(),
    );
    let settled = active && show_settled;
    let b_all = f32::from(u8::from(settled && v.active_border.is_some()));
    let b_bot = f32::from(u8::from(settled && v.active_bottom_bar.is_some())) * (2.0 - b_all);
    let base_sh = if settled {
        v.active_shadows.clone()
    } else {
        vec![]
    };
    let toggled = if active {
        Toggled::True
    } else {
        Toggled::False
    };
    let r = h_flex()
        .id((parent_id.clone(), format!("seg-{idx}")))
        .relative()
        .justify_center();
    let r = r
        .gap(px(metrics.gap))
        .h(px(metrics.item_height))
        .px(px(metrics.pad_x));
    let r = r
        .when(full_width, |d| d.flex_1().min_w(px(0.0)))
        .when(!full_width, Styled::flex_shrink_0)
        .rounded(px(v.item_radius))
        .when(idx > 0, |d| {
            d.when_some(v.item_divider, |e, c| e.border_l_1().border_color(c))
        })
        .when(settled, |d| apply_active_segment(d, v))
        .when(!settled && v.editorial_inactive_pb, |d| d.pb(px(2.0)));
    let obs = item_bounds_observer(Rc::clone(book), item.value, b_all, b_bot);
    let row = if disabled {
        r.when(handle.is_focused(window), |d| d.track_focus(&handle))
            .cursor_not_allowed()
            .opacity(0.48)
    } else {
        r.track_focus(&handle)
            .norel_focus_ring(base_sh, ring.to_vec())
            .cursor_pointer()
            .when(!active, |e| e.hover(move |s| s.bg(hbg).text_color(hfg)))
            .on_click(move |_, w, cx| {
                if !active && let Some(handler) = &cb {
                    handler(&val, w, cx);
                }
            })
    }
    .child(obs);
    let a11y = A11yProps {
        role: Some(Role::RadioButton),
        label: Some(item.label.clone()),
        toggled: Some(toggled),
        position: Some((idx + 1, len)),
        ..Default::default()
    };
    attach_segment_content(a11y.apply(row), item.icon, item.label, active, metrics, v)
        .when_some(settled.then_some(v.active_top_rim).flatten(), |d, rim| {
            d.child(top_rim_overlay((v.item_radius - 1.0).max(0.0), rim))
        })
        .a11y_disabled(disabled)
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
    let wt = if active {
        v.active_weight
    } else {
        FontWeight::NORMAL
    };
    if let Some(led) = active.then_some(v.active_led).flatten() {
        el = el.child(div().flex_shrink_0().size(px(4.0)).rounded_full().bg(led));
    }
    if let Some(ic) = icon {
        el = el.child(Icon::new(ic).size(px(metrics.icon_px)).text_color(fg));
    }
    let c = div()
        .min_w(px(0.0))
        .text_size(px(metrics.font_px))
        .font_weight(wt);
    el.child(c.text_color(fg).whitespace_nowrap().child(label))
}

fn apply_active_segment<E: Styled + FluentBuilder>(el: E, v: &SegmentedVisual) -> E {
    let sh = &v.active_shadows;
    el.bg(v.active_bg)
        .when_some(v.active_border, |e, c| e.border_1().border_color(c))
        .when_some(v.active_bottom_bar, |e, c| e.border_b_2().border_color(c))
        .when(!sh.is_empty(), |e| e.shadow(sh.clone()))
}

#[cfg(test)]
#[path = "segmented_tests.rs"]
mod tests;
