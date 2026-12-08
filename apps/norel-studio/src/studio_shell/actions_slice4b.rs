//! Slice 4B Heavy Desktop Kit action handlers and fine-grained lazy observer wiring for
//! [`StudioShell`].

use gpui_kit::{Context, Entity, Window};
use norel_ui::upstream::DiffState;

use super::StudioShell;
use crate::pages::{DateTimeColorEntities, DemoAction, DockEntities};

impl StudioShell {
    /// Lazily initializes the diff viewer entity and subscribes its redraw observer once.
    pub(super) fn ensure_diff_entity(&mut self, cx: &mut Context<Self>) -> Entity<DiffState> {
        let (diff, newly_created) = self.demo.ensure_diff(cx);
        if newly_created {
            self.subscriptions
                .push(cx.observe(&diff, |_, _, cx| cx.notify()));
        }
        diff
    }

    /// Lazily initializes date, time, and color pickers for `Controls & Inputs` once.
    pub(super) fn ensure_datetime_color_entities(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> DateTimeColorEntities {
        let (entities, newly_created) = self.demo.ensure_datetime_color(window, cx);
        if newly_created {
            self.subscriptions.extend([
                cx.observe(&entities.calendar, |_, _, cx| cx.notify()),
                cx.observe(&entities.date, |_, _, cx| cx.notify()),
                cx.observe(&entities.time, |_, _, cx| cx.notify()),
                cx.observe(&entities.color, |_, _, cx| cx.notify()),
            ]);
        }
        entities
    }

    /// Lazily initializes the `NorelDockSkin` workspace (and its own `Unified` editor diff) for
    /// `Layout` once; the `Lists` `Split` diff is never allocated by this page.
    pub(super) fn ensure_dock_entities(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> DockEntities {
        let (dock, newly_created) = self.demo.ensure_dock(window, cx);
        if newly_created {
            dock.dock_handle
                .set_close_buttons(self.demo.dock_close_buttons, cx);
            self.subscriptions
                .push(cx.observe(&dock.dock, |_, _, cx| cx.notify()));
        }
        dock
    }

    /// Handles Slice 4B desktop pagination, rating, dock close-button, and FAQ actions.
    pub(super) fn handle_slice4b_demo_action(
        &mut self,
        action: DemoAction,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            DemoAction::SetDesktopPage(page) => {
                let clamped = page.clamp(1, 12);
                self.demo.lists_desktop_page = clamped;
                self.demo.lists_last_action = format!("Pagination page: {clamped} / 12").into();
            }
            DemoAction::SetDesktopRating(rating) => {
                let clamped = rating.min(5);
                self.demo.controls_rating = clamped;
                self.demo.last_control_event = format!("NorelRating updated: {clamped} / 5").into();
            }
            DemoAction::ToggleDockCloseButtons(visible) => {
                self.demo.dock_close_buttons = visible;
                if let Some(dock) = &self.demo.dock {
                    dock.dock_handle.set_close_buttons(visible, cx);
                }
            }
            DemoAction::SetListsFaqOpen(flags) => {
                self.demo.lists_faq_open = flags;
            }
            _ => return,
        }
        cx.notify();
    }
}
