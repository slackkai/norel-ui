//! Unsaved-changes navigation guard ([`SelectionGuard`]) and one-call 8-language confirmation
//! modal ([`open_unsaved_changes_dialog`]).

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::dialog::Confirm;
use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement as _, ParentElement as _, SharedString,
    Styled as _, Window, div, px,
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

impl UnsavedDialogOptions {
    /// Preset copy for closing a window or document with unsaved edits.
    #[must_use]
    pub fn for_window_close() -> Self {
        Self {
            title: "Unsaved Changes".into(),
            message: "You have unsaved edits. Save before closing?".into(),
            save_label: "Save & Close".into(),
            discard_label: "Discard & Close".into(),
            cancel_label: "Cancel".into(),
        }
    }
}

type DialogActionFn = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// Single-shot settlement latch shared by footer buttons and upstream [`NorelDialog::on_close`]
/// so one unsaved-changes dialog resolves at most once across all user-close paths.
#[derive(Clone, Default)]
struct DialogSettlement {
    settled: Rc<Cell<bool>>,
}

impl DialogSettlement {
    fn new() -> Self {
        Self {
            settled: Rc::new(Cell::new(false)),
        }
    }

    /// Programmatically closes the dialog (which does not invoke upstream `Dialog::on_close`)
    /// and runs the chosen footer action once; subsequent triggers are ignored.
    fn settle_footer<C>(
        &self,
        ctx: &mut C,
        close_programmatically: impl FnOnce(&mut C),
        action: impl FnOnce(&mut C),
    ) -> bool {
        if self.settled.replace(true) {
            return false;
        }
        close_programmatically(ctx);
        action(ctx);
        true
    }

    /// Runs `on_cancel` once when upstream closes the dialog via user dismissal (`Esc`,
    /// top-right `X`, backdrop click, or unhandled `Enter`/`Confirm`).
    ///
    /// Upstream closes the dialog before firing `Dialog::on_close`, so no extra programmatic
    /// close is issued here.
    fn settle_upstream_close(&self, on_cancel: impl FnOnce()) -> bool {
        if self.settled.replace(true) {
            return false;
        }
        on_cancel();
        true
    }
}

/// Wraps a footer [`NorelButton`] so pointer click, focused `Space`, and focused `Enter`
/// (`Confirm` action bound in upstream `"Dialog"` key context) all invoke the focused button's
/// action rather than bubbling `Confirm` to the dialog host.
fn unsaved_action_button(
    button: NorelButton,
    settlement: DialogSettlement,
    action: DialogActionFn,
) -> AnyElement {
    let confirm_settlement = settlement.clone();
    let confirm_action = Rc::clone(&action);
    div()
        .flex_shrink_0()
        .on_action(move |_: &Confirm, window, cx| {
            confirm_settlement.settle_footer(
                &mut (window, cx),
                |(w, cx)| NorelRoot::close_dialog(w, cx),
                |(w, cx)| confirm_action(w, cx),
            );
        })
        .child(button.on_click(move |_, window, cx| {
            settlement.settle_footer(
                &mut (window, cx),
                |(w, cx)| NorelRoot::close_dialog(w, cx),
                |(w, cx)| action(w, cx),
            );
        }))
        .into_any_element()
}

/// Opens a standard 8-language confirmation [`NorelDialog`] via [`NorelRoot::open_norel_dialog`]
/// with `Cancel`, `Discard` (danger), and `Save & Continue` (primary) actions.
///
/// ## Close semantics
/// - **Footer actions** (`Cancel`, `Discard`, `Save & Continue` via mouse click, focused `Space`,
///   or focused `Enter`/`Confirm`): close the dialog programmatically via
///   [`NorelRoot::close_dialog`] (which does **not** invoke upstream `Dialog::on_close`) and run
///   the chosen callback once.
/// - **Upstream user dismissals** (`Esc`, top-right `X`, backdrop click, or `Enter`/`Confirm`
///   when no footer button is focused): upstream closes the dialog first and then fires
///   [`NorelDialog::on_close`], which routes to `on_cancel` once so callers can clear
///   [`SelectionGuard::pending`].
/// - **External programmatic closes** (`NorelRoot::close_dialog` / `window.close_dialog` called
///   directly by host code): upstream closes the dialog without invoking `Dialog::on_close`, so
///   `on_cancel` is not triggered automatically.
/// - A per-dialog single-settlement latch ensures at most one of `on_save`, `on_discard`, or
///   `on_cancel` runs, preventing duplicate cancellations or `on_cancel` overriding a footer
///   `Save`/`Discard`.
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
    let on_save: DialogActionFn = Rc::new(on_save);
    let on_discard: DialogActionFn = Rc::new(on_discard);
    let on_cancel: DialogActionFn = Rc::new(on_cancel);
    let settlement = DialogSettlement::new();
    let close_settlement = settlement.clone();
    let close_cancel = Rc::clone(&on_cancel);

    let dialog = NorelDialog::new(options.title)
        .width(px(440.0))
        .on_close(move |window, cx| {
            close_settlement.settle_upstream_close(|| close_cancel(window, cx));
        })
        .body(move |_, cx| {
            let style = active_design_preset(cx).style;
            div()
                .text_size(px(style.typography.body_px))
                .text_color(rgba_to_hsla(style.colors.on_surface_muted))
                .child(message.clone())
        })
        .footer(move |_, _| {
            norel_dialog_footer([
                unsaved_action_button(
                    NorelButton::new("unsaved-cancel")
                        .ghost()
                        .small()
                        .label(cancel_label.clone()),
                    settlement.clone(),
                    Rc::clone(&on_cancel),
                ),
                unsaved_action_button(
                    NorelButton::new("unsaved-discard")
                        .danger()
                        .small()
                        .label(discard_label.clone()),
                    settlement.clone(),
                    Rc::clone(&on_discard),
                ),
                unsaved_action_button(
                    NorelButton::new("unsaved-save")
                        .primary()
                        .small()
                        .label(save_label.clone()),
                    settlement.clone(),
                    Rc::clone(&on_save),
                ),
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

    #[test]
    fn upstream_dismissal_cancels_pending_once_without_programmatic_reclose() {
        let mut guard = SelectionGuard::new();
        assert_eq!(
            guard.request_switch(10_u64, true),
            SwitchDecision::ConfirmUnsaved(10)
        );

        let settlement = DialogSettlement::new();
        let mut cancel_calls = 0usize;
        let mut save_calls = 0usize;
        let mut programmatic_closes = 0usize;

        assert!(settlement.settle_upstream_close(|| {
            cancel_calls += 1;
            guard.cancel();
        }));
        // Repeated upstream close or late footer trigger after dismissal must be ignored.
        assert!(!settlement.settle_upstream_close(|| cancel_calls += 1));
        assert!(!settlement.settle_footer(
            &mut (),
            |()| programmatic_closes += 1,
            |()| save_calls += 1,
        ));

        assert_eq!(cancel_calls, 1);
        assert_eq!(save_calls, 0);
        assert_eq!(programmatic_closes, 0);
        assert!(!guard.has_pending());
    }

    #[test]
    fn footer_actions_close_first_and_block_cancel_override_or_double_fire() {
        // Save path: preserves pending when save fails or has newer edits; upstream on_close
        // must never override or clear pending afterward.
        let mut guard = SelectionGuard::new();
        assert_eq!(
            guard.request_switch(20_u64, true),
            SwitchDecision::ConfirmUnsaved(20)
        );
        let settlement = DialogSettlement::new();
        let mut events: Vec<&'static str> = Vec::new();
        let inner = settlement.clone();

        assert!(settlement.settle_footer(
            &mut events,
            |log| log.push("close_dialog"),
            |log| {
                log.push("save");
                // Re-entrant upstream close during save callback must be a no-op.
                assert!(!inner.settle_upstream_close(|| log.push("cancel")));
                assert_eq!(
                    guard.confirm_after_save(&SaveOutcome::CommittedWithPendingEdits),
                    None
                );
            },
        ));
        // Duplicate click / Enter or late upstream on_close must not fire again.
        assert!(!settlement.settle_footer(
            &mut events,
            |log| log.push("close_dialog"),
            |log| log.push("save"),
        ));
        assert!(!settlement.settle_upstream_close(|| {
            events.push("cancel");
            guard.cancel();
        }));
        assert_eq!(events, vec!["close_dialog", "save"]);
        assert_eq!(guard.pending(), Some(&20));

        // Discard path: releases pending once and suppresses subsequent cancel.
        let mut guard = SelectionGuard::new();
        assert_eq!(
            guard.request_switch(30_u64, true),
            SwitchDecision::ConfirmUnsaved(30)
        );
        let settlement = DialogSettlement::new();
        let mut discarded = None;
        let mut cancel_calls = 0usize;
        assert!(settlement.settle_footer(
            &mut (),
            |()| {},
            |()| discarded = guard.confirm_discard(),
        ));
        assert!(!settlement.settle_upstream_close(|| cancel_calls += 1));
        assert_eq!(discarded, Some(30));
        assert_eq!(cancel_calls, 0);
        assert!(!guard.has_pending());

        // Footer Cancel path: cancels exactly once even if upstream on_close were invoked too.
        let mut guard = SelectionGuard::new();
        assert_eq!(
            guard.request_switch(40_u64, true),
            SwitchDecision::ConfirmUnsaved(40)
        );
        let settlement = DialogSettlement::new();
        let mut cancel_calls = 0usize;
        assert!(settlement.settle_footer(
            &mut (),
            |()| {},
            |()| {
                cancel_calls += 1;
                guard.cancel();
            },
        ));
        assert!(!settlement.settle_upstream_close(|| cancel_calls += 1));
        assert_eq!(cancel_calls, 1);
        assert!(!guard.has_pending());
    }
}
