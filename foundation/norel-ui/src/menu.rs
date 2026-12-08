//! Six-language dropdown menu (`NorelDropdownMenu` & `NorelMenuItem`) built on [`NorelPopover`]
//! (`appearance(false).arrow(false)`), attaching to any trigger (including all 6 `NorelButton`
//! styles) with zero `paint_path`, zero `PresetId`, and auto-dismiss on item activation.

use std::rc::Rc;

use gpui_kit::component::{Icon, IconName, h_flex, popover::PopoverState, v_flex};
use gpui_kit::{
    Anchor, AnyElement, App, ElementId, Entity, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, Pixels, Refineable as _, RenderOnce, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::{BorderStyle, NorelScope};

use crate::{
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
    checked: bool,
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
}

macro_rules! action_ops {
    ($($(#[$m:meta])* $f:ident($a:ident: $t:ty) => $b:expr;)*) => {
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
        Self(EntryKind::Action(ActionData {
            label: label.into(),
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
    action_ops! {
        /// Attaches a leading icon to an action item.
        icon(v: IconName) => |d: &mut ActionData, v| d.icon = Some(v);
        /// Displays a compact [`NorelKbd`] shortcut badge on the trailing edge of an action item.
        shortcut(v: impl Into<SharedString>) => |d: &mut ActionData, v| d.shortcut = Some(Into::into(v));
        /// Marks an action item as checked, showing a leading check mark indicator.
        checked(v: bool) => |d: &mut ActionData, v| d.checked = v;
        /// Styles an action item with destructive/danger emphasis.
        danger(v: bool) => |d: &mut ActionData, v| d.danger = v;
        /// Disables hover and click interaction on an action item.
        disabled(v: bool) => |d: &mut ActionData, v| d.disabled = v;
        /// Registers a click callback fired immediately after the menu popover dismisses.
        on_click(f: impl Fn(&mut Window, &mut App) + 'static) => |d: &mut ActionData, f| d.on_click = Some(Rc::new(f));
    }

    const fn has_leading(&self) -> bool {
        matches!(
            self.0,
            EntryKind::Action(ActionData { checked: true, .. } | ActionData { icon: Some(_), .. })
        )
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
    let a = if translucent && !bold {
        st.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let hbg = if p.feedback.use_state_layer_tint {
        let base = c.surfaces.surface_container_high;
        h(base.blend(c.primary, p.feedback.hover_opacity.max(0.10)))
    } else {
        h(c.surfaces.surface_container_highest)
    };
    let fg = h(c.on_surface);
    let sep = if bold {
        h(c.outline)
    } else {
        color_with_alpha(c.outline_variant, a)
    };
    let row_r = if bold {
        0.0
    } else {
        st.radius.sm.min(st.radius.md)
    };
    MenuMetrics {
        row_r,
        sep_h: if bold { 2.0 } else { 1.0 },
        sep,
        hover: (hbg, fg),
        danger_hover: (h(c.danger_container), h(c.on_danger_container)),
        ink: [fg, h(c.on_surface_muted), h(c.danger), h(c.primary)],
        sizes: (
            st.typography.body_px,
            (st.typography.caption_px - 0.5).max(10.0),
        ),
    }
}

struct RowCtx {
    m: MenuMetrics,
    reserve: bool,
    scope: Option<NorelScope>,
    pop: Entity<PopoverState>,
}

fn leading_slot(d: &ActionData, m: MenuMetrics, reserve: bool) -> Option<AnyElement> {
    let s = px(14.0);
    let col = m.ink[if d.danger {
        2
    } else if d.checked {
        3
    } else {
        1
    }];
    let ic = if d.checked {
        Some(IconName::Check)
    } else {
        d.icon.clone()
    };
    if let Some(n) = ic {
        return Some(Icon::new(n).size(s).text_color(col).into_any_element());
    }
    reserve.then(|| div().size(s).flex_shrink_0().into_any_element())
}

fn render_action_row(idx: usize, d: &ActionData, ctx: &RowCtx) -> AnyElement {
    let m = ctx.m;
    let (fg, (hbg, hfg)) = if d.danger {
        (m.ink[2], m.danger_hover)
    } else {
        (m.ink[0], m.hover)
    };
    let (cb, pop, sc_opt) = (d.on_click.clone(), ctx.pop.clone(), ctx.scope);
    let lbl = div()
        .flex_1()
        .min_w(px(0.0))
        .whitespace_nowrap()
        .child(d.label.clone());
    let row = h_flex()
        .id(("norel-menu-item", idx))
        .w_full()
        .min_w(px(0.0))
        .items_center();
    row.gap(px(8.0))
        .px(px(8.0))
        .py(px(6.0))
        .rounded(px(m.row_r))
        .text_size(px(m.sizes.0))
        .text_color(fg)
        .when(d.disabled, |r| r.opacity(0.45).cursor_default())
        .when(!d.disabled, |r| {
            r.cursor_pointer()
                .hover(move |s| s.bg(hbg).text_color(hfg))
                .on_click(move |_, w, cx| {
                    pop.update(cx, |state, cx| state.dismiss(w, cx));
                    w.refresh();
                    if let Some(ref f) = cb {
                        f(w, cx);
                    }
                })
        })
        .when_some(leading_slot(d, m, ctx.reserve), |r, el| r.child(el))
        .child(lbl)
        .when_some(d.shortcut.clone(), |r, sc| {
            let k = NorelKbd::label(sc)
                .compact(true)
                .when_some(sc_opt, |k, s| k.scope(s));
            r.child(k)
        })
        .into_any_element()
}

impl RenderOnce for NorelDropdownMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (items, sc) = (Rc::new(self.items), self.scope);
        let mut pop = NorelPopover::new(self.id)
            .anchor(self.anchor)
            .when_some(self.trigger, |p, tr| p.trigger(tr))
            .when_some(sc, |p, s| p.scope(s))
            .p(px(4.0))
            .min_w(self.min_width);
        pop.style().refine(&self.style);
        pop.content(move |_, _, cx| {
            let p = scope::resolve_scoped_preset(sc.as_ref(), cx);
            let tr = scope::scoped_backdrop(&p, sc.as_ref(), cx).is_translucent();
            let m = resolve_menu_metrics(&p, tr);
            let reserve = items.iter().any(NorelMenuItem::has_leading);
            let ctx = RowCtx {
                m,
                reserve,
                scope: sc,
                pop: cx.entity(),
            };
            let rows = items.iter().enumerate().map(|(i, it)| match &it.0 {
                EntryKind::Action(d) => render_action_row(i, d, &ctx),
                EntryKind::Separator => div()
                    .w_full()
                    .my(px(4.0))
                    .h(px(m.sep_h))
                    .bg(m.sep)
                    .into_any_element(),
                EntryKind::Section(l) => {
                    let s = div().w_full().px(px(8.0)).pt(px(6.0)).pb(px(2.0));
                    s.text_size(px(m.sizes.1))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(m.ink[1])
                        .child(l.clone())
                        .into_any_element()
                }
            });
            v_flex().w_full().gap(px(1.0)).children(rows)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use norel_design::{
        pal::PlatformCapabilities,
        preset::{DesignConfig, PresetId as P},
        spec::ThemeMode,
    };

    #[test]
    fn menu_item_and_dropdown_builders_preserve_defaults_and_options() {
        let act = NorelMenuItem::action("Duplicate")
            .icon(IconName::Copy)
            .shortcut("Ctrl+D");
        let act = act
            .checked(true)
            .danger(true)
            .disabled(true)
            .on_click(|_, _| {});
        assert!(act.has_leading());
        let EntryKind::Action(ref d) = act.0 else {
            panic!("expected Action");
        };
        assert!(d.label == "Duplicate" && d.shortcut.as_deref() == Some("Ctrl+D"));
        assert!(matches!(d.icon, Some(IconName::Copy)) && d.checked && d.danger && d.disabled);
        assert!(d.on_click.is_some());
        let (sep, sec) = (
            NorelMenuItem::separator(),
            NorelMenuItem::section("Workspace"),
        );
        assert!(!sep.has_leading() && !sec.has_leading() && matches!(sep.0, EntryKind::Separator));
        assert!(matches!(sec.0, EntryKind::Section(ref s) if s.as_ref() == "Workspace"));
        let m = NorelDropdownMenu::new("ctx")
            .trigger(div())
            .anchor(Anchor::TopRight);
        let m = m.item(sec).items([act, sep]).scope(NorelScope::new());
        assert!(m.min_width == px(DEFAULT_MENU_MIN_WIDTH_PX) && m.anchor == Anchor::TopRight);
        assert!(m.items.len() == 3 && m.trigger.is_some() && m.scope.is_some());
        assert_eq!(m.min_width(px(240.0)).min_width, px(240.0));
    }

    #[test]
    fn menu_metrics_adapt_across_all_six_presets() {
        let w = PlatformCapabilities::windows_runtime(26_100, false, true);
        for pid in P::ALL {
            let p = DesignPreset::resolve(DesignConfig::for_preset(pid), w);
            let m = resolve_menu_metrics(&p, false);
            assert_eq!(m.row_r.abs() < 1e-6, pid == P::Swiss);
            assert_eq!((m.sep_h - 2.0).abs() < 1e-6, pid == P::Swiss);
        }
        let dk = resolve_menu_metrics(&DesignPreset::swiss(ThemeMode::Dark), true);
        assert!((dk.sep_h - 2.0).abs() < 1e-6);
    }
}
