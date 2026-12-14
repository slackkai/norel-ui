//! Keyboard-only focus-visible rings, keyed focus handles, roving tabindex & AccessKit helpers.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::{
    App, BoxShadow, Div, ElementId, FocusHandle, InteractiveElement, Keystroke, Orientation, Role,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled, Toggled, Window, point,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::{FeedbackSpec, FocusRingSpec, StyleSpec};

use crate::theme_bridge::rgba_to_hsla;

/// Returns `true` only when `handle` is focused AND the last input modality was keyboard
/// (prevents mouse clicks from flashing keyboard focus rings).
#[must_use]
pub fn is_keyboard_focused(handle: &FocusHandle, window: &Window) -> bool {
    handle.is_focused(window) && window.last_input_was_keyboard()
}

/// Returns a keyed, render-stable [`FocusHandle`] configured with `tab_index(0)` and `tab_stop`.
pub fn use_keyed_focus_handle(
    id: impl Into<ElementId>,
    tab_stop: bool,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    window
        .use_keyed_state(id.into(), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
        .tab_index(0)
        .tab_stop(tab_stop)
}

/// Placement geometry for projected keyboard focus rings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusRingPlacement {
    /// Exterior ring (buttons, switches, checkboxes, chips, stepper).
    Outset,
    /// Interior ring (rows/segments/tabs inside clipped tracks or scroll views).
    Inset,
}

/// Projects [`FocusRingSpec`] into GPUI [`BoxShadow`] layers.
///
/// - [`FocusRingPlacement::Outset`]: `[halo?] -> ring(spread = offset + width, blur 0) -> gap(spread = offset, blur 0, gap_color)` — later layers paint on top; the gap is emitted whenever `offset_px > 0` (every kind except `LuminousHalo`, incl. the 1px `CrispPerimeter` gap).
/// - [`FocusRingPlacement::Inset`]: single `inset: true` ring (`spread = width`, `blur = 0`, `color`); offset, gap, and halo are ignored.
///
/// Returns an empty `Vec` when `!style.show_focus_ring`.
#[must_use]
pub fn focus_ring_box_shadows(
    style: &StyleSpec,
    feedback: &FeedbackSpec,
    placement: FocusRingPlacement,
) -> Vec<BoxShadow> {
    if !style.show_focus_ring {
        return Vec::new();
    }
    let spec = FocusRingSpec::resolve(style, feedback);
    let zero = point(px(0.0), px(0.0));
    match placement {
        FocusRingPlacement::Inset => vec![BoxShadow {
            color: rgba_to_hsla(spec.color),
            offset: zero,
            blur_radius: px(0.0),
            spread_radius: px(spec.width_px),
            inset: true,
        }],
        FocusRingPlacement::Outset => {
            let mut shadows = Vec::with_capacity(3);
            if let Some(halo) = spec.halo_color {
                shadows.push(BoxShadow {
                    color: rgba_to_hsla(halo),
                    offset: zero,
                    blur_radius: px(spec.halo_blur_px),
                    spread_radius: px(spec.halo_spread_px),
                    inset: false,
                });
            }
            shadows.push(BoxShadow {
                color: rgba_to_hsla(spec.color),
                offset: zero,
                blur_radius: px(0.0),
                spread_radius: px(spec.offset_px + spec.width_px),
                inset: false,
            });
            if let Some(gap) = spec.gap_color
                && spec.offset_px > 0.0
            {
                shadows.push(BoxShadow {
                    color: rgba_to_hsla(gap),
                    offset: zero,
                    blur_radius: px(0.0),
                    spread_radius: px(spec.offset_px),
                    inset: false,
                });
            }
            shadows
        }
    }
}

/// Composes `base` + `ring` shadows and applies them via GPUI's built-in keyboard-only
/// `.focus_visible(..)` refinement.
pub trait FocusRingExt: InteractiveElement + Styled + Sized {
    /// Applies keyboard-only focus ring shadows on top of `base` resting shadows.
    #[must_use]
    fn norel_focus_ring(self, base: Vec<BoxShadow>, ring: Vec<BoxShadow>) -> Self;
}

impl<E: InteractiveElement + Styled + Sized> FocusRingExt for E {
    fn norel_focus_ring(self, base: Vec<BoxShadow>, ring: Vec<BoxShadow>) -> Self {
        if ring.is_empty() {
            return self;
        }
        let mut combined = base;
        combined.extend(ring);
        self.focus_visible(move |s| s.shadow(combined))
    }
}

/// Calls `on_any_mouse_down(|_, window, _| window.prevent_default())` — preserves `on_click`
/// while preventing mouse clicks from acquiring focus or flashing focus rings.
pub trait SuppressMouseFocusExt: InteractiveElement + Sized {
    /// Prevents mouse-down events from focusing this interactive element.
    #[must_use]
    fn suppress_mouse_focus(self) -> Self;
}

impl<E: InteractiveElement + Sized> SuppressMouseFocusExt for E {
    fn suppress_mouse_focus(self) -> Self {
        self.on_any_mouse_down(|_, window, _| window.prevent_default())
    }
}

/// Compact AccessKit property bundle applied to a `Stateful<Div>` in one call.
#[derive(Debug, Clone, Default)]
pub struct A11yProps {
    /// Semantic AccessKit role (required for GPUI to emit an accessibility node).
    pub role: Option<Role>,
    /// Accessible name exposed to assistive technologies.
    pub label: Option<SharedString>,
    /// Selection state (`aria-selected`).
    pub selected: Option<bool>,
    /// Toggle/check state (`aria-checked` / `aria-pressed`).
    pub toggled: Option<Toggled>,
    /// Expansion state for disclosure/menu triggers (`aria-expanded`).
    pub expanded: Option<bool>,
    /// Keyboard shortcut hint (`aria-keyshortcuts`).
    pub keyshortcuts: Option<SharedString>,
    /// Composite container orientation (`aria-orientation`).
    pub orientation: Option<Orientation>,
    /// 1-based position and total count within a set: `(position_in_set, size_of_set)`.
    pub position: Option<(usize, usize)>,
}

impl A11yProps {
    /// Applies every populated AccessKit property to `el`.
    #[must_use]
    pub fn apply(self, el: Stateful<Div>) -> Stateful<Div> {
        el.when_some(self.role, |e, role| e.role(role))
            .when_some(self.label, |e, label| e.aria_label(label))
            .when_some(self.selected, |e, selected| e.aria_selected(selected))
            .when_some(self.toggled, |e, toggled| e.aria_toggled(toggled))
            .when_some(self.expanded, |e, expanded| e.aria_expanded(expanded))
            .when_some(self.keyshortcuts, |e, ks| e.aria_keyshortcuts(ks))
            .when_some(self.orientation, |e, o| e.aria_orientation(o))
            .when_some(self.position, |e, (pos, size)| {
                e.aria_position_in_set(pos).aria_size_of_set(size)
            })
    }
}

/// Navigation axis for roving-tabindex composite controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RovingAxis {
    /// Left / Right arrows.
    Horizontal,
    /// Up / Down arrows.
    Vertical,
    /// Left / Right / Up / Down arrows (e.g. radio groups).
    Both,
}

/// Normalized directional movement inside a roving-tabindex group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RovingMove {
    /// Previous enabled item.
    Prev,
    /// Next enabled item.
    Next,
    /// First enabled item (`Home`).
    First,
    /// Last enabled item (`End`).
    Last,
}

/// Maps `"left"`/`"right"` (`Horizontal | Both`), `"up"`/`"down"` (`Vertical | Both`),
/// `"home"`, and `"end"` to [`RovingMove`]; returns `None` whenever any modifier key is held.
#[must_use]
pub fn roving_move_for_key(keystroke: &Keystroke, axis: RovingAxis) -> Option<RovingMove> {
    if keystroke.modifiers.modified() {
        return None;
    }
    match (keystroke.key.as_str(), axis) {
        ("left", RovingAxis::Horizontal | RovingAxis::Both)
        | ("up", RovingAxis::Vertical | RovingAxis::Both) => Some(RovingMove::Prev),
        ("right", RovingAxis::Horizontal | RovingAxis::Both)
        | ("down", RovingAxis::Vertical | RovingAxis::Both) => Some(RovingMove::Next),
        ("home", _) => Some(RovingMove::First),
        ("end", _) => Some(RovingMove::Last),
        _ => None,
    }
}

/// Resolves the next enabled index (skipping indices where `is_disabled` is `true`),
/// wrapping around ends when `wrap` is `true`; returns `None` if no enabled target exists.
#[must_use]
pub fn roving_step_index(
    current: usize,
    len: usize,
    is_disabled: impl Fn(usize) -> bool,
    mv: RovingMove,
    wrap: bool,
) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match mv {
        RovingMove::First => (0..len).find(|&i| !is_disabled(i)),
        RovingMove::Last => (0..len).rev().find(|&i| !is_disabled(i)),
        RovingMove::Next if wrap => {
            let start = current.min(len - 1);
            (1..=len)
                .map(|off| (start + off) % len)
                .find(|&i| !is_disabled(i))
        }
        RovingMove::Next => {
            let start = current.saturating_add(1);
            (start..len).find(|&i| !is_disabled(i))
        }
        RovingMove::Prev if wrap => {
            let start = current.min(len - 1);
            (1..=len)
                .map(|off| (start + len - (off % len)) % len)
                .find(|&i| !is_disabled(i))
        }
        RovingMove::Prev => (0..current.min(len)).rev().find(|&i| !is_disabled(i)),
    }
}

/// Returns the single roving tab stop: `selected` when in bounds and enabled, else first enabled.
#[must_use]
pub fn roving_tab_stop_index(
    selected: Option<usize>,
    len: usize,
    is_disabled: impl Fn(usize) -> bool,
) -> Option<usize> {
    if let Some(ix) = selected
        && ix < len
        && !is_disabled(ix)
    {
        return Some(ix);
    }
    (0..len).find(|&i| !is_disabled(i))
}

const SMALL_DUPLICATE_SCAN_LIMIT: usize = 32;
const STATIC_DUP_SUFFIXES: [&str; 8] = ["1", "2", "3", "4", "5", "6", "7", "8"];

/// Parent-scoped namespace deriving stable, collision-free child [`ElementId`]s from logical IDs.
pub(crate) struct ScopedKeyNamespace {
    root: Arc<ElementId>,
}

impl ScopedKeyNamespace {
    #[must_use]
    pub(crate) fn new(parent: &ElementId, namespace: &'static str) -> Self {
        Self {
            root: Arc::new(ElementId::NamedChild(
                Arc::new(parent.clone()),
                SharedString::new_static(namespace),
            )),
        }
    }

    #[must_use]
    pub(crate) fn key(&self, logical_id: &SharedString, occurrence: usize) -> ElementId {
        let base = ElementId::NamedChild(Arc::clone(&self.root), logical_id.clone());
        if occurrence == 0 {
            base
        } else {
            let suffix = STATIC_DUP_SUFFIXES
                .get(occurrence - 1)
                .map(|&s| SharedString::new_static(s))
                .unwrap_or_else(|| SharedString::from(occurrence.to_string()));
            ElementId::NamedChild(Arc::new(base), suffix)
        }
    }
}

/// Parent-scoped generator yielding isolated `(item_el_id, focus_key, occurrence)` triples.
pub(crate) struct ScopedItemKeys {
    item_ns: ScopedKeyNamespace,
    focus_ns: ScopedKeyNamespace,
    large_counts: Option<HashMap<SharedString, usize>>,
}

impl ScopedItemKeys {
    #[must_use]
    pub(crate) fn new(
        parent: &ElementId,
        item_ns: &'static str,
        focus_ns: &'static str,
        item_count: usize,
    ) -> Self {
        Self {
            item_ns: ScopedKeyNamespace::new(parent, item_ns),
            focus_ns: ScopedKeyNamespace::new(parent, focus_ns),
            large_counts: (item_count > SMALL_DUPLICATE_SCAN_LIMIT)
                .then(|| HashMap::with_capacity(item_count)),
        }
    }

    pub(crate) fn next_keys<T>(
        &mut self,
        logical_id: &SharedString,
        prior: &[T],
        id_of: impl Fn(&T) -> &SharedString,
    ) -> (ElementId, ElementId, usize) {
        let occ = if let Some(counts) = &mut self.large_counts {
            let entry = counts.entry(logical_id.clone()).or_insert(0);
            let occ = *entry;
            *entry += 1;
            occ
        } else {
            prior.iter().filter(|it| id_of(it) == logical_id).count()
        };
        (
            self.item_ns.key(logical_id, occ),
            self.focus_ns.key(logical_id, occ),
            occ,
        )
    }
}

/// Single composite item's focus handle, logical key, and disabled flag for roving navigation.
pub(crate) struct RovingItem {
    pub handle: FocusHandle,
    pub id: SharedString,
    pub disabled: bool,
}

pub(crate) type RovingSelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

/// Only the first matching item owns the indicator and AccessKit selection.
/// Activating another occurrence of the same value is still a no-op.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RovingSelection {
    Active,
    Duplicate,
    Other,
}

impl RovingSelection {
    pub(crate) fn for_item(
        value: &SharedString,
        selected: &SharedString,
        occurrence: usize,
    ) -> Self {
        if value != selected {
            Self::Other
        } else if occurrence == 0 {
            Self::Active
        } else {
            Self::Duplicate
        }
    }
}

/// Attaches roving-tabindex keyboard navigation backed by a single [`RovingItem`] vector.
pub(crate) fn attach_roving_key_handler(
    container: Stateful<Div>,
    items: Vec<RovingItem>,
    active_idx: Option<usize>,
    current_active: SharedString,
    axis: RovingAxis,
    on_select: Option<RovingSelectHandler>,
) -> Stateful<Div> {
    container.on_key_down(move |ev, win, cx| {
        let Some(mv) = roving_move_for_key(&ev.keystroke, axis) else {
            return;
        };
        let cur = items
            .iter()
            .position(|it| it.handle.is_focused(win))
            .or(active_idx)
            .unwrap_or(0);
        let Some(next) = roving_step_index(cur, items.len(), |i| items[i].disabled, mv, true)
        else {
            return;
        };
        items[next].handle.focus(win, cx);
        if let Some(cb) = &on_select
            && items[next].id != current_active
        {
            cb(&items[next].id, win, cx);
        }
        cx.stop_propagation();
    })
}

/// Extracts a clean human-readable fallback accessible name from an [`ElementId`].
#[must_use]
pub(crate) fn element_id_fallback_label(id: &ElementId) -> SharedString {
    match id {
        ElementId::Name(name) => name.clone(),
        ElementId::NamedInteger(name, n) => SharedString::from(format!("{name}-{n}")),
        ElementId::NamedChild(_, child) => child.clone(),
        other => SharedString::from(format!("{other:?}")),
    }
}

#[cfg(test)]
#[path = "a11y_focus_tests.rs"]
mod tests;
