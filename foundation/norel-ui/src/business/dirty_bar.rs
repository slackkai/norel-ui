//! Reusable `NorelExpand`-driven bottom form status & save bar ([`NorelDirtyBar`]) for
//! [`super::DraftController`] and [`super::FormState`] workflows.

use std::rc::Rc;

use gpui_kit::component::{Icon, IconName, h_flex};
use gpui_kit::{
    App, ClickEvent, Entity, FontWeight, IntoElement, ParentElement as _, Refineable as _,
    RenderOnce, SharedString, StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _,
    px,
};

use super::form::FormState;
use crate::button::NorelButton;
use crate::desktop::i18n::NorelLocaleStrings;
use crate::expand::NorelExpand;
use crate::patterns::{
    PatternEdge, PatternSurface, apply_chrome_divider, pattern_chrome_bg, resolve_pattern_chrome,
};
use crate::stable_slot::NorelStableSlot;
use crate::theme_bridge::{norel_mono_font, rgba_to_hsla, with_active_design_state};

type ActionCallback = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Reusable `NorelExpand`-driven bottom form bar displaying dirty, saving, or error state
/// along with optional Undo, Redo, Revert, and Save/Retry buttons.
#[derive(IntoElement)]
pub struct NorelDirtyBar {
    id: SharedString,
    visible: bool,
    saving: bool,
    can_undo: bool,
    can_redo: bool,
    status_badge: SharedString,
    saving_badge: SharedString,
    error_badge: SharedString,
    message: SharedString,
    error_message: Option<SharedString>,
    undo_label: SharedString,
    redo_label: SharedString,
    revert_label: SharedString,
    save_label: SharedString,
    saving_label: SharedString,
    retry_label: SharedString,
    on_undo: Option<ActionCallback>,
    on_redo: Option<ActionCallback>,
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
            can_redo: false,
            status_badge: "Unsaved".into(),
            saving_badge: "Saving...".into(),
            error_badge: "Error".into(),
            message: "Pending changes ready to save.".into(),
            error_message: None,
            undo_label: "Undo".into(),
            redo_label: "Redo".into(),
            revert_label: "Revert".into(),
            save_label: "Save".into(),
            saving_label: "Saving...".into(),
            retry_label: "Retry Save".into(),
            on_undo: None,
            on_redo: None,
            on_revert: None,
            on_save: None,
            style: StyleRefinement::default(),
        }
    }

    /// Builds a [`NorelDirtyBar`] directly wired to `form`'s dirty, saving, undo/redo, revert,
    /// and validation/save error state.
    #[must_use]
    pub fn from_form<T: Clone + PartialEq + 'static>(
        id: impl Into<SharedString>,
        form: &Entity<FormState<T>>,
        on_save: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> Self {
        let state = form.read(cx);
        let err = state
            .save_state()
            .error_message()
            .map(str::to_owned)
            .or_else(|| state.visible_errors().summary());
        let visible =
            state.is_dirty() || state.is_saving() || state.save_state().error_message().is_some();
        let (wu, wr, wv) = (form.downgrade(), form.downgrade(), form.downgrade());
        Self::new(id, visible)
            .saving(state.is_saving())
            .can_undo(state.can_undo())
            .can_redo(state.can_redo())
            .error_message(err)
            .on_undo(move |_, w, cx| {
                let _ = wu.update(cx, |f, cx| {
                    let _ = f.undo(w, cx);
                });
            })
            .on_redo(move |_, w, cx| {
                let _ = wr.update(cx, |f, cx| {
                    let _ = f.redo(w, cx);
                });
            })
            .on_revert(move |_, w, cx| {
                let _ = wv.update(cx, |f, cx| {
                    let _ = f.revert(w, cx);
                });
            })
            .on_save(on_save)
    }

    #[must_use]
    pub const fn saving(mut self, saving: bool) -> Self {
        self.saving = saving;
        self
    }

    #[must_use]
    pub const fn can_undo(mut self, can_undo: bool) -> Self {
        self.can_undo = can_undo;
        self
    }

    #[must_use]
    pub const fn can_redo(mut self, can_redo: bool) -> Self {
        self.can_redo = can_redo;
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

    /// Customizes action and badge labels for localization or domain copy.
    #[must_use]
    pub fn action_labels(
        mut self,
        undo: impl Into<SharedString>,
        redo: impl Into<SharedString>,
        revert: impl Into<SharedString>,
        saving: impl Into<SharedString>,
        retry: impl Into<SharedString>,
    ) -> Self {
        self.undo_label = undo.into();
        self.redo_label = redo.into();
        self.revert_label = revert.into();
        self.saving_label = saving.into();
        self.retry_label = retry.into();
        self
    }

    /// Applies standard localized button labels from [`NorelLocaleStrings`].
    #[must_use]
    pub fn with_locale(mut self, strings: &NorelLocaleStrings) -> Self {
        self.undo_label = strings.undo.clone();
        self.redo_label = strings.redo.clone();
        self.revert_label = strings.revert.clone();
        self.save_label = strings.save.clone();
        self.saving_label = strings.saving.clone();
        self.retry_label = strings.retry_save.clone();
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
    pub fn on_redo(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_redo = Some(Rc::new(handler));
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
        let (can_undo, can_redo, saving) = (self.can_undo, self.can_redo, self.saving);
        let (undo_lbl, redo_lbl, revert_lbl) = (
            self.undo_label.clone(),
            self.redo_label.clone(),
            self.revert_label.clone(),
        );
        let save_candidates = [
            self.save_label.clone(),
            self.saving_label.clone(),
            self.retry_label.clone(),
        ];
        h_flex()
            .items_center()
            .gap(px(6.0))
            .when_some(self.on_undo.clone(), |row, cb| {
                row.child(
                    NorelButton::new(SharedString::from(format!("{id}-undo")))
                        .ghost()
                        .small()
                        .icon(IconName::Undo2)
                        .label(undo_lbl)
                        .disabled(!can_undo || saving)
                        .on_click(move |ev, w, cx| cb(ev, w, cx)),
                )
            })
            .when_some(self.on_redo.clone(), |row, cb| {
                row.child(
                    NorelButton::new(SharedString::from(format!("{id}-redo")))
                        .ghost()
                        .small()
                        .icon(IconName::Redo2)
                        .label(redo_lbl)
                        .disabled(!can_redo || saving)
                        .on_click(move |ev, w, cx| cb(ev, w, cx)),
                )
            })
            .when_some(self.on_revert.clone(), |row, cb| {
                row.child(
                    NorelButton::new(SharedString::from(format!("{id}-revert")))
                        .outline()
                        .small()
                        .label(revert_lbl)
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
                        .stable_label(save_text, save_candidates)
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
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let visible = self.visible;
        let style_ref = self.style.clone();
        let mut expand = NorelExpand::new(id, visible)
            .flex_shrink_0()
            .child_with(move |_window, cx| self.render_body(cx));
        expand.style().refine(&style_ref);
        expand
    }
}

impl NorelDirtyBar {
    fn render_body(self, cx: &mut App) -> impl IntoElement + use<> {
        let has_error = self.error_message.is_some();
        let badge_text = if self.saving {
            self.saving_badge.clone()
        } else if has_error {
            self.error_badge.clone()
        } else {
            self.status_badge.clone()
        };
        let save_text = if self.saving {
            self.saving_label.clone()
        } else if has_error {
            self.retry_label.clone()
        } else {
            self.save_label.clone()
        };
        let badge_candidates = [
            self.status_badge.clone(),
            self.saving_badge.clone(),
            self.error_badge.clone(),
        ];
        let actions = self.render_actions(save_text);
        let summary = self.error_message.unwrap_or(self.message);
        let mono = norel_mono_font(cx);

        with_active_design_state(cx, |preset, _| {
            let style = &preset.style;
            let c = &style.colors;
            let chrome = resolve_pattern_chrome(style);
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
            apply_chrome_divider(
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
                        NorelStableSlot::label(badge_text, badge_candidates)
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
            .child(actions)
        })
    }
}
