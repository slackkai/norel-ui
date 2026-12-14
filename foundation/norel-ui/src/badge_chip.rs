//! Private interaction, accessibility, and rendering implementation for [`super::NorelChip`].

use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::component::Icon;
use gpui_kit::{
    AccessibleAction, App, BoxShadow, ClickEvent, ElementId, Hsla, InteractiveElement as _,
    IntoElement, Keystroke, ParentElement as _, Refineable as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled as _, Toggled, Window, div,
    prelude::FluentBuilder as _, px,
};

use crate::a11y_focus::{
    A11yProps, FocusRingPlacement, focus_ring_box_shadows, use_keyed_focus_handle,
};
use crate::badge_style::{
    BadgePaint, badge_rim_overlay, render_chip_remove_button, resolve_badge_paint,
};
use crate::feedback::NorelFeedbackLayer;
use crate::scope::{control_scope, with_scoped_preset};

use super::{ChipClickHandler, NorelChip, render_truncating_label};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ChipInteractionPlan {
    pub clickable: bool,
    pub removable: bool,
    pub focusable: bool,
    pub press_feedback: bool,
    pub toggled: Option<Toggled>,
}

pub(crate) const fn resolve_chip_interaction(
    disabled: bool,
    selected: bool,
    has_on_click: bool,
    has_on_remove: bool,
) -> ChipInteractionPlan {
    let clickable = !disabled && has_on_click;
    let removable = !disabled && has_on_remove;
    let focusable = clickable || removable;
    let toggled = if has_on_click || selected {
        Some(if selected {
            Toggled::True
        } else {
            Toggled::False
        })
    } else {
        None
    };
    ChipInteractionPlan {
        clickable,
        removable,
        focusable,
        press_feedback: clickable,
        toggled,
    }
}

pub(crate) fn chip_a11y_label(
    label: &SharedString,
    aria_label: Option<&SharedString>,
) -> SharedString {
    aria_label.cloned().unwrap_or_else(|| label.clone())
}

pub(crate) fn chip_remove_a11y_label(
    label: &SharedString,
    aria_label: Option<&SharedString>,
) -> SharedString {
    let target = if !label.trim().is_empty() {
        label.as_ref()
    } else if let Some(explicit) = aria_label
        && !explicit.trim().is_empty()
    {
        explicit.as_ref()
    } else {
        "chip"
    };
    SharedString::from(format!("Remove {target}"))
}

pub(crate) fn is_chip_remove_key(keystroke: &Keystroke, is_held: bool) -> bool {
    !is_held
        && !keystroke.modifiers.modified()
        && matches!(keystroke.key.as_str(), "backspace" | "delete")
}

pub(crate) fn has_explicit_corner_radii(style: &StyleRefinement) -> bool {
    let c = &style.corner_radii;
    c.top_left.is_some()
        || c.top_right.is_some()
        || c.bottom_right.is_some()
        || c.bottom_left.is_some()
}

impl NorelChip {
    fn resolve_tokens(&self, focusable: bool, cx: &App) -> (BadgePaint, Vec<BoxShadow>) {
        let scope = self.scope;
        with_scoped_preset(scope.as_ref(), cx, |resolved| {
            let preset = resolved.preset();
            let paint = resolve_badge_paint(
                self.variant,
                self.selected,
                true,
                &preset.style,
                control_scope(scope).as_ref(),
            );
            let focus_ring = if focusable {
                focus_ring_box_shadows(&preset.style, &preset.feedback, FocusRingPlacement::Outset)
            } else {
                Vec::new()
            };
            (paint, focus_ring)
        })
    }

    pub(crate) fn apply_chip_shell_style(
        layer: &mut NorelFeedbackLayer,
        paint: &BadgePaint,
        has_remove: bool,
        disabled: bool,
        host_style: &StyleRefinement,
    ) {
        let mut defaults = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .min_w(px(0.0))
            .max_w_full()
            .gap(px(5.0))
            .h(px(26.0))
            .pl(px(10.0))
            .pr(px(if has_remove { 5.0 } else { 10.0 }))
            .rounded(px(paint.radius))
            .bg(paint.bg)
            .text_color(paint.fg)
            .text_size(px(12.0))
            .font_weight(paint.weight)
            .when_some(paint.border, |d, (w, c)| d.border(px(w)).border_color(c))
            .when(!paint.shadows.is_empty(), |d| {
                d.shadow(paint.shadows.clone())
            })
            .when(disabled, |d| d.cursor_not_allowed().opacity(0.48));
        defaults.style().refine(host_style);
        layer.style().refine(defaults.style());
    }
}

impl RenderOnce for NorelChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = self.scope;
        let has_remove = self.on_remove.is_some();
        let interaction = resolve_chip_interaction(
            self.disabled,
            self.selected,
            self.on_click.is_some(),
            has_remove,
        );
        let (paint, focus_ring) = self.resolve_tokens(interaction.focusable, cx);
        let focus_handle =
            use_keyed_focus_handle((self.id.clone(), "chip"), interaction.focusable, window, cx);
        let is_focused = focus_handle.is_focused(window);
        let a11y_name = chip_a11y_label(&self.label, self.aria_label.as_ref());
        let a11y = A11yProps {
            role: Some(Role::Button),
            label: Some(a11y_name),
            toggled: interaction.toggled,
            ..A11yProps::default()
        };
        let key_remove = interaction
            .removable
            .then(|| self.on_remove.clone())
            .flatten();
        let active_click = interaction.clickable.then_some(self.on_click).flatten();
        let content_fg = self.style.text.color.unwrap_or(paint.fg);
        let explicit_radii = has_explicit_corner_radii(&self.style);
        let remove_button = self.on_remove.map(|cb| {
            render_accessible_chip_remove(
                ElementId::from((self.id.clone(), "chip-remove")),
                chip_remove_a11y_label(&self.label, self.aria_label.as_ref()),
                content_fg,
                paint.radius,
                self.disabled,
                cb,
            )
        });

        let mut layer = NorelFeedbackLayer::new(self.id)
            .when(!explicit_radii, |l| l.corner_radius(px(paint.radius)))
            .ripple_color(content_fg)
            .press_feedback(interaction.press_feedback)
            .suppress_mouse_focus(true)
            .focus_ring(focus_ring)
            .a11y(a11y)
            .a11y_disabled(self.disabled)
            .when(interaction.focusable || is_focused, |t| {
                t.track_focus_handle(focus_handle, interaction.focusable)
            })
            .when_some(scope, |this, sc| this.scope(sc))
            .when_some(key_remove, |this, cb| {
                this.on_key_down(move |ev, win, cx| {
                    if is_chip_remove_key(&ev.keystroke, ev.is_held) {
                        cb(&ClickEvent::default(), win, cx);
                        cx.stop_propagation();
                    }
                })
            })
            .when_some(active_click, |this, cb| {
                this.on_click(move |ev, win, cx| cb(ev, win, cx))
            });

        Self::apply_chip_shell_style(&mut layer, &paint, has_remove, self.disabled, &self.style);
        layer
            .when_some(self.icon, |d, ic| {
                d.child(
                    Icon::new(ic)
                        .flex_shrink_0()
                        .size(px(13.0))
                        .text_color(content_fg),
                )
            })
            .child(render_truncating_label(self.label))
            .when_some(remove_button, |d, button| d.child(button))
            .when_some(paint.top_rim, |d, rim| {
                d.child(badge_rim_overlay(paint.radius, rim))
            })
    }
}

fn render_accessible_chip_remove(
    id: ElementId,
    remove_a11y_label: SharedString,
    fg: Hsla,
    radius: f32,
    disabled: bool,
    cb: ChipClickHandler,
) -> impl IntoElement {
    let inner = render_chip_remove_button(
        ElementId::from((id.clone(), "btn")),
        fg,
        radius,
        disabled,
        cb.clone(),
    );
    A11yProps {
        role: Some(Role::Button),
        label: Some(remove_a11y_label),
        ..A11yProps::default()
    }
    .apply(
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .tab_stop(false)
            .when(!disabled, move |d| {
                d.on_a11y_action(AccessibleAction::Click, move |_, win, cx| {
                    cb(&ClickEvent::default(), win, cx);
                })
            })
            .child(inner),
    )
    .a11y_disabled(disabled)
}
