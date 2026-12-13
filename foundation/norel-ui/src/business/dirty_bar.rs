//! Reusable `NorelExpand`-driven bottom form status & save bar ([`NorelDirtyBar`]) for
//! [`super::DraftController`] workflows.

use std::rc::Rc;

use gpui_kit::component::{Icon, IconName, h_flex};
use gpui_kit::{
    App, ClickEvent, FontWeight, IntoElement, ParentElement as _, Refineable as _, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};

use crate::button::NorelButton;
use crate::expand::NorelExpand;
use crate::patterns::{
    PatternEdge, PatternSurface, apply_chrome_divider, pattern_chrome_bg, resolve_pattern_chrome,
};
use crate::stable_slot::NorelStableSlot;
use crate::theme_bridge::{active_design_preset, norel_mono_font, rgba_to_hsla};

type ActionCallback = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Reusable `NorelExpand`-driven bottom form bar displaying dirty, saving, or error state
/// along with optional Undo, Revert, and Save/Retry buttons.
#[derive(IntoElement)]
pub struct NorelDirtyBar {
    id: SharedString,
    visible: bool,
    saving: bool,
    can_undo: bool,
    status_badge: SharedString,
    message: SharedString,
    error_message: Option<SharedString>,
    save_label: SharedString,
    on_undo: Option<ActionCallback>,
    on_revert: Option<ActionCallback>,
    on_save: Option<ActionCallback>,
    style: StyleRefinement,
}

impl NorelDirtyBar {
    /// Creates a dirty-state form bar keyed by `id`.
    #[must_use]
    pub fn new(id: impl Into<SharedString>, visible: bool) -> Self {
        Self {
            id: id.into(),
            visible,
            saving: false,
            can_undo: false,
            status_badge: "Unsaved".into(),
            message: "Pending changes ready to save.".into(),
            error_message: None,
            save_label: "Save".into(),
            on_undo: None,
            on_revert: None,
            on_save: None,
            style: StyleRefinement::default(),
        }
    }

    #[must_use]
    pub fn saving(mut self, saving: bool) -> Self {
        self.saving = saving;
        self
    }

    #[must_use]
    pub fn can_undo(mut self, can_undo: bool) -> Self {
        self.can_undo = can_undo;
        self
    }

    #[must_use]
    pub fn status_badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.status_badge = badge.into();
        self
    }

    #[must_use]
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = message.into();
        self
    }

    #[must_use]
    pub fn error_message(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error_message = error.map(Into::into);
        self
    }

    #[must_use]
    pub fn save_label(mut self, label: impl Into<SharedString>) -> Self {
        self.save_label = label.into();
        self
    }

    #[must_use]
    pub fn on_undo(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_undo = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_revert(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_revert = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_save(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_save = Some(Rc::new(handler));
        self
    }

    fn render_actions(&self, save_text: SharedString) -> impl IntoElement + use<> {
        let id = self.id.clone();
        let can_undo = self.can_undo;
        let saving = self.saving;
        h_flex()
            .items_center()
            .gap(px(6.0))
            .when_some(self.on_undo.clone(), |row, cb| {
                row.child(
                    NorelButton::new(SharedString::from(format!("{id}-undo")))
                        .ghost()
                        .small()
                        .icon(IconName::Undo2)
                        .label("Undo")
                        .disabled(!can_undo || saving)
                        .on_click(move |ev, w, cx| cb(ev, w, cx)),
                )
            })
            .when_some(self.on_revert.clone(), |row, cb| {
                row.child(
                    NorelButton::new(SharedString::from(format!("{id}-revert")))
                        .outline()
                        .small()
                        .label("Revert")
                        .disabled(saving)
                        .on_click(move |ev, w, cx| cb(ev, w, cx)),
                )
            })
            .when_some(self.on_save.clone(), |row, cb| {
                row.child(
                    NorelButton::new(SharedString::from(format!("{id}-save")))
                        .primary()
                        .small()
                        .icon(IconName::Check)
                        .stable_label(save_text, ["Save", "Saving...", "Retry Save"])
                        .disabled(saving)
                        .on_click(move |ev, w, cx| cb(ev, w, cx)),
                )
            })
    }
}

impl Styled for NorelDirtyBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelDirtyBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let style = &preset.style;
        let c = &style.colors;
        let chrome = resolve_pattern_chrome(style);
        let mono = norel_mono_font(cx);

        let has_error = self.error_message.is_some();
        let (badge_bg, badge_fg, icon, icon_color) = if has_error {
            (
                rgba_to_hsla(c.danger_container),
                rgba_to_hsla(c.on_danger_container),
                IconName::TriangleAlert,
                rgba_to_hsla(c.danger),
            )
        } else {
            (
                rgba_to_hsla(c.primary_container),
                rgba_to_hsla(c.on_primary_container),
                IconName::Info,
                rgba_to_hsla(c.primary),
            )
        };
        let badge_text = if self.saving {
            SharedString::from("Saving...")
        } else if has_error {
            SharedString::from("Error")
        } else {
            self.status_badge.clone()
        };
        let save_text = if self.saving {
            SharedString::from("Saving...")
        } else if has_error {
            SharedString::from("Retry Save")
        } else {
            self.save_label.clone()
        };
        let actions = self.render_actions(save_text);
        let summary = self.error_message.unwrap_or(self.message);

        let bar = apply_chrome_divider(
            h_flex()
                .w_full()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .px(px(14.0))
                .py(px(8.0))
                .bg(pattern_chrome_bg(
                    PatternSurface::Raised,
                    &chrome,
                    style,
                    cx,
                )),
            PatternEdge::Top,
            &chrome,
            style,
        )
        .child(
            h_flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .min_w(px(0.0))
                .child(Icon::new(icon).size(px(14.0)).text_color(icon_color))
                .child(
                    NorelStableSlot::label(badge_text, ["Unsaved", "Saving...", "Error"])
                        .center()
                        .px(px(8.0))
                        .py(px(2.0))
                        .rounded(px(style.radius.sm))
                        .bg(badge_bg)
                        .font_family(mono)
                        .text_size(px(11.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(badge_fg),
                )
                .child(
                    div()
                        .text_size(px(style.typography.caption_px))
                        .text_color(if has_error {
                            rgba_to_hsla(c.danger)
                        } else {
                            rgba_to_hsla(c.on_surface)
                        })
                        .child(summary),
                ),
        )
        .child(actions);

        let mut expand = NorelExpand::new(self.id, self.visible)
            .flex_shrink_0()
            .child(bar);
        expand.style().refine(&self.style);
        expand
    }
}
