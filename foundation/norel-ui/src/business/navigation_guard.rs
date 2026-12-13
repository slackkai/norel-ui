//! Unsaved-changes navigation guard ([`SelectionGuard`]) and one-call 8-language confirmation
//! modal ([`open_unsaved_changes_dialog`]).

use std::rc::Rc;

use gpui_kit::{
    App, IntoElement as _, ParentElement as _, SharedString, Styled as _, Window, div, px,
};

use super::draft::SaveOutcome;
use crate::button::NorelButton;
use crate::overlays::{NorelDialog, norel_dialog_footer};
use crate::root::NorelRoot;
use crate::theme_bridge::{active_design_preset, rgba_to_hsla};

/// Decision returned by [`SelectionGuard::request_switch`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SwitchDecision<K> {
    /// Current record has no unsaved edits — switch immediately to `K`.
    Proceed(K),
    /// Current record is dirty — prompt the user to save, discard, or cancel before switching.
    ConfirmUnsaved(K),
}

/// Pure-Rust guard coordinating safe switching between records when unsaved draft edits exist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionGuard<K> {
    pending: Option<K>,
}

impl<K> Default for SelectionGuard<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K> SelectionGuard<K> {
    /// Creates an idle [`SelectionGuard`] with no pending target.
    #[must_use]
    pub const fn new() -> Self {
        Self { pending: None }
    }

    /// Currently deferred navigation target waiting for confirmation, if any.
    #[must_use]
    pub const fn pending(&self) -> Option<&K> {
        self.pending.as_ref()
    }

    /// Returns `true` when a guarded switch is awaiting user confirmation or save completion.
    #[must_use]
    pub const fn has_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// Requests switching to `target`. When `is_dirty` is `true`, retains `target` and returns
    /// [`SwitchDecision::ConfirmUnsaved`].
    pub fn request_switch(&mut self, target: K, is_dirty: bool) -> SwitchDecision<K>
    where
        K: Clone,
    {
        if !is_dirty {
            self.pending = None;
            return SwitchDecision::Proceed(target);
        }
        self.pending = Some(target.clone());
        SwitchDecision::ConfirmUnsaved(target)
    }

    /// Confirms discarding unsaved edits and returns the deferred target key.
    pub fn confirm_discard(&mut self) -> Option<K> {
        self.pending.take()
    }

    /// Completes a deferred switch ONLY if the save committed cleanly with no newer pending edits.
    pub fn confirm_after_save(&mut self, outcome: &SaveOutcome) -> Option<K> {
        if matches!(outcome, SaveOutcome::CommittedClean) {
            self.pending.take()
        } else {
            None
        }
    }

    /// Cancels the deferred switch and keeps the user on the current record.
    pub fn cancel(&mut self) {
        self.pending = None;
    }
}

/// Copy options for [`open_unsaved_changes_dialog`].
#[derive(Clone, Debug)]
pub struct UnsavedDialogOptions {
    pub title: SharedString,
    pub message: SharedString,
    pub save_label: SharedString,
    pub discard_label: SharedString,
    pub cancel_label: SharedString,
}

impl Default for UnsavedDialogOptions {
    fn default() -> Self {
        Self {
            title: "Unsaved Changes".into(),
            message: "You have unsaved edits. Save before leaving this record?".into(),
            save_label: "Save & Continue".into(),
            discard_label: "Discard".into(),
            cancel_label: "Cancel".into(),
        }
    }
}

/// Opens a standard 8-language confirmation [`NorelDialog`] via [`NorelRoot::open_norel_dialog`]
/// with `Cancel`, `Discard` (danger), and `Save & Continue` (primary) actions.
pub fn open_unsaved_changes_dialog(
    options: UnsavedDialogOptions,
    on_save: impl Fn(&mut Window, &mut App) + 'static,
    on_discard: impl Fn(&mut Window, &mut App) + 'static,
    on_cancel: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let message = options.message;
    let cancel_label = options.cancel_label;
    let discard_label = options.discard_label;
    let save_label = options.save_label;
    let on_save = Rc::new(on_save);
    let on_discard = Rc::new(on_discard);
    let on_cancel = Rc::new(on_cancel);

    let dialog = NorelDialog::new(options.title)
        .width(px(440.0))
        .body(move |_, cx| {
            let style = active_design_preset(cx).style;
            div()
                .text_size(px(style.typography.body_px))
                .text_color(rgba_to_hsla(style.colors.on_surface_muted))
                .child(message.clone())
        })
        .footer(move |_, _| {
            let on_cancel = Rc::clone(&on_cancel);
            let on_discard = Rc::clone(&on_discard);
            let on_save = Rc::clone(&on_save);
            norel_dialog_footer([
                NorelButton::new("unsaved-cancel")
                    .ghost()
                    .small()
                    .label(cancel_label.clone())
                    .on_click(move |_, window, cx| {
                        NorelRoot::close_dialog(window, cx);
                        on_cancel(window, cx);
                    })
                    .into_any_element(),
                NorelButton::new("unsaved-discard")
                    .danger()
                    .small()
                    .label(discard_label.clone())
                    .on_click(move |_, window, cx| {
                        NorelRoot::close_dialog(window, cx);
                        on_discard(window, cx);
                    })
                    .into_any_element(),
                NorelButton::new("unsaved-save")
                    .primary()
                    .small()
                    .label(save_label.clone())
                    .on_click(move |_, window, cx| {
                        NorelRoot::close_dialog(window, cx);
                        on_save(window, cx);
                    })
                    .into_any_element(),
            ])
        });

    NorelRoot::open_norel_dialog(dialog, window, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_guard_gates_dirty_switches_and_requires_clean_commit() {
        let mut guard = SelectionGuard::new();
        assert_eq!(
            guard.request_switch(2_u64, false),
            SwitchDecision::Proceed(2)
        );
        assert!(!guard.has_pending());

        assert_eq!(
            guard.request_switch(3_u64, true),
            SwitchDecision::ConfirmUnsaved(3)
        );
        assert_eq!(guard.pending(), Some(&3));

        // Failed or partial saves must NOT discard the guard or jump away.
        assert_eq!(
            guard.confirm_after_save(&SaveOutcome::Failed("offline".into())),
            None
        );
        assert_eq!(
            guard.confirm_after_save(&SaveOutcome::CommittedWithPendingEdits),
            None
        );
        assert_eq!(guard.pending(), Some(&3));

        // Clean commit releases the deferred target.
        assert_eq!(
            guard.confirm_after_save(&SaveOutcome::CommittedClean),
            Some(3)
        );
        assert!(!guard.has_pending());

        // Discard and cancel paths.
        assert_eq!(
            guard.request_switch(4_u64, true),
            SwitchDecision::ConfirmUnsaved(4)
        );
        assert_eq!(guard.confirm_discard(), Some(4));

        assert_eq!(
            guard.request_switch(5_u64, true),
            SwitchDecision::ConfirmUnsaved(5)
        );
        guard.cancel();
        assert!(!guard.has_pending());
    }
}
