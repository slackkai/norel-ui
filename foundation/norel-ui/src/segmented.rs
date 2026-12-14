//! Six-language adaptive segmented selector ([`NorelSegmentedControl`]) driven by [`CardStyle`]
//! tokens with zero backend feature gates and zero permanent rounded overflow clipping.

use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::component::IconName;
use gpui_kit::{
    App, ElementId, IntoElement, Orientation, ParentElement, Refineable as _, RenderOnce, Role,
    SharedString, StyleRefinement, Styled, Window, prelude::FluentBuilder,
};
use norel_design::spec::{NorelScope, SurfaceLevel};

use crate::a11y_focus::{
    A11yProps, FocusRingPlacement, RovingAxis, RovingItem, RovingSelectHandler, RovingSelection,
    ScopedItemKeys, attach_roving_key_handler, focus_ring_box_shadows, roving_tab_stop_index,
    use_keyed_focus_handle,
};
use crate::indicator_glide::{sample_horizontal_glide, stack_bounds_observer};
use crate::scope::with_scoped_preset;
use crate::segmented_style::{
    resolve_card_style, resolve_segment_metrics, resolve_segmented_visual,
};

#[path = "segmented_render.rs"]
mod render;

use render::{
    SegCtx, build_segment_track_shell, render_segment_glide, render_segment_item, top_rim_overlay,
};

type SegmentChangeHandler = RovingSelectHandler;

const SEG_ITEM_NS: &str = "norel-seg-item";
const SEG_FOCUS_NS: &str = "norel-seg-focus";

/// Single selectable option inside [`NorelSegmentedControl`].
#[derive(Clone)]
pub struct NorelSegmentItem {
    /// Stable option value passed back to `on_change` and matched against `selected`.
    /// Prefer unique values. Only the first occurrence displays the selection.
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
        let (metrics, visual, lkey, sp, ring) = with_scoped_preset(sc, cx, |resolved| {
            let p = resolved.preset();
            let tr = resolved.surface_bg(SurfaceLevel::Default).a < 255;
            let card = resolve_card_style(sc, &p.style);
            let m = resolve_segment_metrics(self.size, p, sc);
            let v = resolve_segmented_visual(card, &p.style, sc, tr);
            let lk = ((card as u64) << 8) | ((self.size as u64) << 1) | u64::from(self.full_width);
            let r = if self.disabled {
                Vec::new()
            } else {
                focus_ring_box_shadows(&p.style, &p.feedback, FocusRingPlacement::Inset)
            };
            (m, v, lk, p.motion.spring_move, r)
        });
        let (book, gliding) =
            sample_horizontal_glide(&self.id, &self.selected, lkey, sp, window, cx);
        let (total, fw, dis) = (self.items.len(), self.full_width, self.disabled);
        let sel_idx = self.items.iter().position(|it| it.value == self.selected);
        let stop = roving_tab_stop_index(sel_idx, total, |i| dis || self.items[i].disabled);
        let track = build_segment_track_shell(self.id.clone(), fw, dis, &visual)
            .child(stack_bounds_observer(Rc::clone(&book)))
            .when_some(gliding, |d, r| d.child(render_segment_glide(r, &visual)));
        let mut row = A11yProps {
            role: Some(Role::RadioGroup),
            orientation: Some(Orientation::Horizontal),
            ..Default::default()
        }
        .apply(track);
        let mut keys = ScopedItemKeys::new(&self.id, SEG_ITEM_NS, SEG_FOCUS_NS, total);
        let mut roving: Vec<RovingItem> = Vec::with_capacity(total);
        let show_settled = gliding.is_none();
        let ctx: SegCtx<'_> = (total, fw, metrics, &visual, &ring, &book, &self.on_change);
        for (idx, item) in self.items.into_iter().enumerate() {
            let (el_id, focus_key, occ) = keys.next_keys(&item.value, &roving, |e| &e.id);
            let handle = use_keyed_focus_handle(focus_key, stop == Some(idx), window, cx);
            let selection = RovingSelection::for_item(&item.value, &self.selected, occ);
            let item_dis = dis || item.disabled;
            let id = item.value.clone();
            let meta = (el_id, idx, selection, show_settled, item_dis, occ == 0);
            row = row.child(render_segment_item(ctx, meta, item, &handle, window));
            roving.push(RovingItem {
                handle,
                id,
                disabled: item_dis,
            });
        }
        if !dis && !roving.is_empty() {
            let axis = RovingAxis::Horizontal;
            row = attach_roving_key_handler(
                row,
                roving,
                sel_idx,
                self.selected,
                axis,
                self.on_change,
            );
        }
        row.style().refine(&self.style);
        row.when_some(visual.track_top_rim, |d, rim| {
            d.child(top_rim_overlay((visual.track_radius - 1.0).max(0.0), rim))
        })
        .a11y_disabled(self.disabled)
    }
}

#[cfg(test)]
#[path = "segmented_tests.rs"]
mod tests;
