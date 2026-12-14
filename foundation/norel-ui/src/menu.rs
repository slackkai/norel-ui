//! Six-language dropdown menu (`NorelDropdownMenu` & `NorelMenuItem`) built on [`NorelPopover`]
//! (`appearance(false).arrow(false)`), attaching to any trigger (including all 6 `NorelButton`
//! styles) with zero `paint_path`, zero `PresetId`, and auto-dismiss on item activation.

use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::component::{Icon, IconName, h_flex, popover::PopoverState, v_flex};
use gpui_kit::{
    Anchor, AnyElement, App, BoxShadow, ElementId, Entity, FocusHandle, Focusable as _, FontWeight,
    Hsla, InteractiveElement as _, IntoElement, Orientation, ParentElement as _, Pixels,
    Refineable as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Toggled, Window, div, prelude::FluentBuilder as _, px,
};
use norel_design::{
    preset::DesignPreset,
    spec::{BorderStyle, NorelScope},
};

use crate::{
    a11y_focus::{
        A11yProps, FocusRingExt as _, FocusRingPlacement, RovingAxis, RovingMove,
        focus_ring_box_shadows, roving_move_for_key, roving_step_index, use_keyed_focus_handle,
    },
    kbd::NorelKbd,
    overlays::NorelPopover,
    scope,
    theme_bridge::{color_with_alpha, rgba_to_hsla},
};

/// Default minimum width of a [`NorelDropdownMenu`] surface in logical pixels.
pub const DEFAULT_MENU_MIN_WIDTH_PX: f32 = 196.0;

type ClickFn = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

#[derive(Clone, Default)]
struct ActionData {
    label: SharedString,
    icon: Option<IconName>,
    shortcut: Option<SharedString>,
    checked: Option<bool>,
    danger: bool,
    disabled: bool,
    on_click: Option<ClickFn>,
}

#[derive(Clone)]
enum EntryKind {
    Action(ActionData),
    Separator,
    Section(SharedString),
}

macro_rules! ops {
    ($($(#[$m:meta])* $f:ident($a:ident: $t:ty) => $b:expr;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(mut self, $a: $t) -> Self { $b(&mut self, $a); self })*
    };
    (act $($(#[$m:meta])* $f:ident($a:ident: $t:ty) => $b:expr;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(mut self, $a: $t) -> Self {
            if let EntryKind::Action(ref mut d) = self.0 { $b(d, $a); } self
        })*
    };
}

/// Declarative entry inside a [`NorelDropdownMenu`]: clickable action, separator, or section label.
#[derive(Clone)]
pub struct NorelMenuItem(EntryKind);

impl NorelMenuItem {
    /// Creates an interactive action row with `label`.
    #[must_use]
    pub fn action(label: impl Into<SharedString>) -> Self {
        let label = label.into();
        Self(EntryKind::Action(ActionData {
            label,
            ..Default::default()
        }))
    }
    /// Creates a horizontal menu divider adapted to the active [`BorderStyle`].
    #[must_use]
    pub const fn separator() -> Self {
        Self(EntryKind::Separator)
    }
    /// Creates a non-interactive section heading grouping subsequent actions.
    #[must_use]
    pub fn section(label: impl Into<SharedString>) -> Self {
        Self(EntryKind::Section(label.into()))
    }
    ops! { act
        /// Attaches a leading icon to an action item.
        icon(v: IconName) => |d: &mut ActionData, v| d.icon = Some(v);
        /// Displays a compact [`NorelKbd`] shortcut badge on the trailing edge of an action item.
        shortcut(v: impl Into<SharedString>) => |d: &mut ActionData, v| d.shortcut = Some(Into::into(v));
        /// Marks an action item as checked, showing a leading check mark indicator.
        checked(v: bool) => |d: &mut ActionData, v| d.checked = Some(v);
        /// Styles an action item with destructive/danger emphasis.
        danger(v: bool) => |d: &mut ActionData, v| d.danger = v;
        /// Disables hover and click interaction on an action item.
        disabled(v: bool) => |d: &mut ActionData, v| d.disabled = v;
        /// Registers a click callback fired immediately after the menu popover dismisses.
        on_click(f: impl Fn(&mut Window, &mut App) + 'static) => |d: &mut ActionData, f| d.on_click = Some(Rc::new(f));
    }

    const fn has_leading(&self) -> bool {
        matches!(&self.0, EntryKind::Action(d) if matches!(d.checked, Some(true)) || d.icon.is_some())
    }
}

/// Six-language anchored dropdown menu built atop [`NorelPopover`].
///
/// Accepts any GPUI trigger element (including `NorelButton`) and automatically dismisses
/// the menu via [`PopoverState::dismiss`] before invoking the selected item's callback.
#[derive(IntoElement)]
pub struct NorelDropdownMenu {
    id: ElementId,
    anchor: Anchor,
    min_width: Pixels,
    trigger: Option<AnyElement>,
    items: Vec<NorelMenuItem>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelDropdownMenu {
    /// Creates a new dropdown menu with a stable [`ElementId`] and default `196px` min width.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            anchor: Anchor::TopLeft,
            min_width: px(DEFAULT_MENU_MIN_WIDTH_PX),
            trigger: None,
            items: Vec::new(),
            scope: None,
            style: StyleRefinement::default(),
        }
    }
    ops! {
        /// Sets any GPUI element (such as `NorelButton`) as the menu trigger.
        trigger(v: impl IntoElement) => |s: &mut Self, v| s.trigger = Some(IntoElement::into_any_element(v));
        /// Sets the popover anchor corner (default [`Anchor::TopLeft`]).
        anchor(v: impl Into<Anchor>) => |s: &mut Self, v| s.anchor = Into::into(v);
        /// Overrides the minimum menu panel width (default `196px`).
        min_width(v: Pixels) => |s: &mut Self, v| s.min_width = v;
        /// Appends a single [`NorelMenuItem`] to the menu.
        item(v: NorelMenuItem) => |s: &mut Self, v| s.items.push(v);
        /// Appends multiple [`NorelMenuItem`] entries to the menu.
        items(v: impl IntoIterator<Item = NorelMenuItem>) => |s: &mut Self, v| s.items.extend(v);
        /// Applies an optional local [`NorelScope`] override to the menu surface and rows.
        scope(v: NorelScope) => |s: &mut Self, v| s.scope = Some(v);
    }
}

impl Styled for NorelDropdownMenu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Clone, Copy, Debug)]
struct MenuMetrics {
    row_r: f32,
    sep_h: f32,
    sep: Hsla,
    hover: (Hsla, Hsla),
    danger_hover: (Hsla, Hsla),
    /// `[on_surface, muted, danger, primary]`
    ink: [Hsla; 4],
    sizes: (f32, f32),
}

fn resolve_menu_metrics(p: &DesignPreset, translucent: bool) -> MenuMetrics {
    let (st, c, h) = (&p.style, &p.style.colors, rgba_to_hsla);
    let bold = st.border_style == BorderStyle::BoldInk;
    let a = [1.0, st.backdrop_alpha.border_alpha][usize::from(translucent && !bold)];
    let h_op = p.feedback.hover_opacity.max(0.10);
    let hbg = h(if p.feedback.use_state_layer_tint {
        c.surfaces.surface_container_high.blend(c.primary, h_op)
    } else {
        c.surfaces.surface_container_highest
    });
    let (fg, r) = (h(c.on_surface), st.radius.sm.min(st.radius.md));
    let sep = [color_with_alpha(c.outline_variant, a), h(c.outline)][usize::from(bold)];
    let cap = (st.typography.caption_px - 0.5).max(10.0);
    MenuMetrics {
        row_r: if bold { 0.0 } else { r },
        sep_h: if bold { 2.0 } else { 1.0 },
        sep,
        hover: (hbg, fg),
        danger_hover: (h(c.danger_container), h(c.on_danger_container)),
        ink: [fg, h(c.on_surface_muted), h(c.danger), h(c.primary)],
        sizes: (st.typography.body_px, cap),
    }
}

fn initial_menu_focus_index(items: &[NorelMenuItem]) -> Option<usize> {
    let (mut first, mut ax) = (None, 0);
    for item in items {
        if let EntryKind::Action(d) = &item.0 {
            if !d.disabled {
                if d.checked == Some(true) {
                    return Some(ax);
                }
                first.get_or_insert(ax);
            }
            ax += 1;
        }
    }
    first
}

fn leading_slot(d: &ActionData, m: MenuMetrics, reserve: bool) -> Option<AnyElement> {
    let (s, checked) = (px(14.0), d.checked == Some(true));
    let col = m.ink[[1 + usize::from(checked) * 2, 2][usize::from(d.danger)]];
    let ic = checked
        .then_some(IconName::Check)
        .or_else(|| d.icon.clone());
    ic.map(|n| Icon::new(n).size(s).text_color(col).into_any_element())
        .or_else(|| reserve.then(|| div().size(s).flex_shrink_0().into_any_element()))
}

fn render_action_row(
    idx: usize,
    d: &ActionData,
    handle: &FocusHandle,
    (menu_id, m, ring): (&ElementId, MenuMetrics, &[BoxShadow]),
    (reserve, sc, pop): (bool, Option<NorelScope>, &Entity<PopoverState>),
    window: &Window,
) -> AnyElement {
    let fg = m.ink[if d.danger { 2 } else { 0 }];
    let (hbg, hfg) = if d.danger { m.danger_hover } else { m.hover };
    let (cb, pop) = (d.on_click.clone(), pop.clone());
    let (role, toggled) = match d.checked {
        Some(true) => (Role::MenuItemCheckBox, Some(Toggled::True)),
        Some(false) => (Role::MenuItemCheckBox, Some(Toggled::False)),
        None => (Role::MenuItem, None),
    };
    let id = (menu_id.clone(), format!("row-{idx}"));
    let r = h_flex()
        .id(id)
        .w_full()
        .min_w(px(0.0))
        .gap(px(8.0))
        .px(px(8.0))
        .py(px(6.0));
    let r = r
        .rounded(px(m.row_r))
        .text_size(px(m.sizes.0))
        .text_color(fg);
    let lbl = div()
        .flex_1()
        .min_w(px(0.0))
        .whitespace_nowrap()
        .child(d.label.clone());
    let mk_kbd = |s| {
        NorelKbd::label(s)
            .compact(true)
            .when_some(sc, NorelKbd::scope)
    };
    let kbd = d.shortcut.clone().map(mk_kbd);
    let row = if d.disabled {
        r.when(handle.is_focused(window), |r| r.track_focus(handle))
            .opacity(0.45)
            .cursor_default()
    } else {
        r.track_focus(handle)
            .norel_focus_ring(vec![], ring.to_vec())
            .cursor_pointer()
            .hover(move |s| s.bg(hbg).text_color(hfg))
            .on_click(move |_, w, cx| {
                pop.update(cx, |s, cx| s.dismiss(w, cx));
                w.refresh();
                if let Some(ref f) = cb {
                    f(w, cx);
                }
            })
    }
    .when_some(leading_slot(d, m, reserve), |r, el| r.child(el))
    .child(lbl)
    .when_some(kbd, |r, k| r.child(k));
    let a11y = A11yProps {
        role: Some(role),
        label: Some(d.label.clone()),
        toggled,
        keyshortcuts: d.shortcut.clone(),
        ..Default::default()
    };
    a11y.apply(row).a11y_disabled(d.disabled).into_any_element()
}

fn attach_menu_keys(
    el: gpui_kit::Stateful<gpui_kit::Div>,
    handles: Vec<FocusHandle>,
    disabled: Vec<bool>,
    pop: Entity<PopoverState>,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    el.on_key_down(move |ev, win, cx| {
        if !ev.keystroke.modifiers.modified() && ev.keystroke.key.as_str() == "escape" {
            pop.update(cx, |s, cx| s.dismiss(win, cx));
            win.refresh();
            cx.stop_propagation();
            return;
        }
        let Some(mv) = roving_move_for_key(&ev.keystroke, RovingAxis::Vertical) else {
            return;
        };
        let (cur, step) = match handles.iter().position(|h| h.is_focused(win)) {
            Some(i) => (i, mv),
            None if matches!(mv, RovingMove::Prev | RovingMove::Last) => (0, RovingMove::Last),
            None => (0, RovingMove::First),
        };
        if let Some(ix) = roving_step_index(cur, handles.len(), |i| disabled[i], step, true) {
            handles[ix].focus(win, cx);
        }
        cx.stop_propagation();
    })
}

fn render_menu_content(
    menu_id: &ElementId,
    items: &[NorelMenuItem],
    sc: Option<NorelScope>,
    state: &PopoverState,
    window: &mut Window,
    cx: &mut gpui_kit::Context<PopoverState>,
) -> impl IntoElement + use<> {
    let (pop_focus, pop_entity) = (state.focus_handle(cx), cx.entity());
    let (m, ring) = scope::with_scoped_preset(sc.as_ref(), cx, |sd| {
        let p = sd.preset();
        let tr = sd.backdrop().is_translucent();
        (
            resolve_menu_metrics(p, tr),
            focus_ring_box_shadows(&p.style, &p.feedback, FocusRingPlacement::Inset),
        )
    });
    let reserve = items.iter().any(NorelMenuItem::has_leading);
    let (mut nav_h, mut nav_dis, mut rows) = (Vec::new(), Vec::new(), Vec::new());
    let env = (menu_id, m, ring.as_slice());
    let opt = (reserve, sc, &pop_entity);
    for (i, it) in items.iter().enumerate() {
        rows.push(match &it.0 {
            EntryKind::Action(d) => {
                let k = (menu_id.clone(), format!("menu-focus-{i}"));
                let h = use_keyed_focus_handle(k, false, window, cx);
                nav_h.push(h.clone());
                nav_dis.push(d.disabled);
                render_action_row(i, d, &h, env, opt, window)
            }
            EntryKind::Separator => {
                let d = div().w_full().my(px(4.0)).h(px(m.sep_h));
                d.bg(m.sep).into_any_element()
            }
            EntryKind::Section(l) => {
                let s = div().w_full().px(px(8.0)).pt(px(6.0)).pb(px(2.0));
                let s = s.text_size(px(m.sizes.1)).font_weight(FontWeight::SEMIBOLD);
                s.text_color(m.ink[1]).child(l.clone()).into_any_element()
            }
        });
    }
    if pop_focus.is_focused(window)
        && let Some(h) = initial_menu_focus_index(items)
            .and_then(|ix| nav_h.get(ix))
            .cloned()
    {
        window.defer(cx, move |w, cx| h.focus(w, cx));
    }
    let id = (menu_id.clone(), "menu");
    let list = v_flex().id(id).w_full().gap(px(1.0)).children(rows);
    let a11y = A11yProps {
        role: Some(Role::Menu),
        orientation: Some(Orientation::Vertical),
        ..Default::default()
    };
    attach_menu_keys(a11y.apply(list), nav_h, nav_dis, pop_entity)
}

impl RenderOnce for NorelDropdownMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (items, sc, menu_id) = (Rc::new(self.items), self.scope, self.id.clone());
        let st = window.use_keyed_state(self.id.clone(), cx, |_, cx| PopoverState::new(false, cx));
        let open = st.read(cx).is_open();
        let trigger = self.trigger.map(|tr| {
            let a11y = A11yProps {
                role: Some(Role::Group),
                expanded: Some(open),
                ..Default::default()
            };
            a11y.apply(div().id((menu_id.clone(), "trigger"))).child(tr)
        });
        let p = NorelPopover::new(self.id).anchor(self.anchor).p(px(4.0));
        let mut pop = p
            .min_w(self.min_width)
            .when_some(trigger, |p, tr| p.trigger(tr))
            .when_some(sc, |p, s| p.scope(s));
        pop.style().refine(&self.style);
        pop.content(move |st, w, cx| render_menu_content(&menu_id, &items, sc, st, w, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::{NorelMenuItem as I, *};
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignConfig as Dc, PresetId as P};
    use norel_design::spec::ThemeMode;

    #[test]
    fn menu_builders_focus_and_metrics_cover_all_presets() {
        let act = I::action("Duplicate")
            .icon(IconName::Copy)
            .shortcut("Ctrl+D")
            .checked(true);
        let act = act.danger(true).disabled(true).on_click(|_, _| {});
        assert!(act.has_leading());
        assert!(
            matches!(&act.0, EntryKind::Action(d) if d.label == "Duplicate"
            && d.shortcut.as_deref() == Some("Ctrl+D") && matches!(d.icon, Some(IconName::Copy))
            && d.checked == Some(true) && d.danger && d.disabled && d.on_click.is_some())
        );
        let (sep, sec) = (I::separator(), I::section("Workspace"));
        assert!(!sep.has_leading() && !sec.has_leading() && matches!(sep.0, EntryKind::Separator));
        assert!(matches!(sec.0, EntryKind::Section(ref s) if s.as_ref() == "Workspace"));
        let m = NorelDropdownMenu::new("ctx")
            .trigger(div())
            .anchor(Anchor::TopRight);
        let m = m.item(sec).items([act, sep]).scope(NorelScope::new());
        assert!(m.min_width == px(DEFAULT_MENU_MIN_WIDTH_PX) && m.anchor == Anchor::TopRight);
        assert!(m.items.len() == 3 && m.trigger.is_some() && m.scope.is_some());
        assert_eq!(m.min_width(px(240.0)).min_width, px(240.0));
        let ch = [
            I::section("P"),
            I::action("Dis").checked(true).disabled(true),
            I::action("A").checked(false),
            I::separator(),
            I::action("B").checked(true),
        ];
        assert_eq!(initial_menu_focus_index(&ch), Some(2));
        let fb = [I::action("Off").disabled(true), I::action("On")];
        assert_eq!(initial_menu_focus_index(&fb), Some(1));
        assert_eq!(initial_menu_focus_index(&fb[..1]), None);
        let w = PlatformCapabilities::windows_runtime(26_100, false, true);
        for pid in P::ALL {
            let mm = resolve_menu_metrics(&DesignPreset::resolve(Dc::for_preset(pid), w), false);
            assert_eq!(mm.row_r.abs() < 1e-6, matches!(pid, P::Swiss | P::Terminal));
            assert_eq!((mm.sep_h - 2.0).abs() < 1e-6, pid == P::Swiss);
        }
        let dk = resolve_menu_metrics(&DesignPreset::swiss(ThemeMode::Dark), true);
        assert!((dk.sep_h - 2.0).abs() < 1e-6);
    }
}
