//! Slice 4 Code & Contract right-drawer action handlers, `Primary+Shift+E` keybinding, and
//! toggle state transitions for [`super::StudioShell`].

use gpui_kit::{App, ClipboardItem, Context, Window};
use norel_design::{CommandId, CommandRegistry, DesignPreset, ToastLevel};
use norel_ui::{NorelRoot, active_design_preset, bind_registry_actions};

use super::StudioShell;
use crate::inspector::{
    CodeView, InspectorAction, RightDrawerTab, refresh_code_contract_cache, select_code_component,
    toggle_show_all_components,
};

gpui_kit::actions!(norel_studio, [ToggleCodeContract]);

/// Binds Slice 4 Studio-specific command shortcuts (`studio.toggle_code_contract` -> `Primary+Shift+E`).
pub fn bind_studio_slice4_keys(registry: &CommandRegistry, cx: &mut App) -> usize {
    bind_registry_actions(
        registry,
        vec![(
            CommandId::new("studio.toggle_code_contract"),
            Box::new(ToggleCodeContract),
        )],
        None,
        cx,
    )
}

/// Pure toggle state machine for `Code & Contract`:
/// - closed => open on `CodeAndContract`;
/// - open on `Customize` => switch to `CodeAndContract`;
/// - open on `CodeAndContract` => close drawer.
pub(super) fn apply_toggle_code_contract(open: &mut bool, right_tab: &mut RightDrawerTab) {
    if !*open {
        *open = true;
        *right_tab = RightDrawerTab::CodeAndContract;
    } else if *right_tab == RightDrawerTab::Customize {
        *right_tab = RightDrawerTab::CodeAndContract;
    } else {
        *open = false;
    }
}

impl StudioShell {
    /// Applies §4.2 `Code & Contract` toggle semantics (Titlebar button, `Primary+Shift+E`, Palette).
    pub(super) fn toggle_code_contract(&mut self, cx: &mut Context<Self>) {
        apply_toggle_code_contract(&mut self.inspector.open, &mut self.inspector.right_tab);
        if self.inspector.open && self.inspector.right_tab == RightDrawerTab::CodeAndContract {
            self.inspector.code.dirty = true;
        }
        cx.notify();
    }

    /// Opens the right drawer directly on `Code & Contract` -> `norel.toml`.
    pub(super) fn open_norel_toml_view(&mut self, cx: &mut Context<Self>) {
        self.inspector.open = true;
        self.inspector.right_tab = RightDrawerTab::CodeAndContract;
        self.inspector.code.view = CodeView::Toml;
        self.inspector.code.dirty = true;
        cx.notify();
    }

    /// Lazily refreshes `Code & Contract` cached text & validation report ONLY while visible.
    pub(super) fn ensure_code_contract_cache(&mut self, preset: &DesignPreset) {
        if !self.inspector.open || self.inspector.right_tab != RightDrawerTab::CodeAndContract {
            return;
        }
        let page_slug = self.active_page.meta().slug;
        refresh_code_contract_cache(
            &mut self.inspector.code,
            preset,
            self.inspector.capabilities,
            page_slug,
        );
    }

    /// Handles Slice 4 right-drawer tab, component chip, view tab, and clipboard actions.
    pub(super) fn handle_code_contract_action(
        &mut self,
        action: InspectorAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let page_slug = self.active_page.meta().slug;
        match action {
            InspectorAction::SetRightTab(tab) => {
                if self.inspector.right_tab != tab {
                    self.inspector.right_tab = tab;
                    if tab == RightDrawerTab::CodeAndContract {
                        self.inspector.code.dirty = true;
                    }
                    cx.notify();
                }
            }
            InspectorAction::ToggleShowAllComponents => {
                toggle_show_all_components(&mut self.inspector.code, page_slug);
                cx.notify();
            }
            InspectorAction::SelectCodeComponent(id) => {
                select_code_component(&mut self.inspector.code, id, page_slug);
                cx.notify();
            }
            InspectorAction::SetCodeView(view) => {
                if self.inspector.code.view != view {
                    self.inspector.code.view = view;
                    self.inspector.code.dirty = true;
                    cx.notify();
                }
            }
            InspectorAction::CopyCodeContract => {
                let live_preset = active_design_preset(cx);
                refresh_code_contract_cache(
                    &mut self.inspector.code,
                    &live_preset,
                    self.inspector.capabilities,
                    page_slug,
                );
                let text = self.inspector.code.cached_text.to_string();
                let view_label = self.inspector.code.view.label();
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                NorelRoot::push_toast(
                    ToastLevel::Success,
                    format!("Copied {view_label}"),
                    "Copied Code & Contract output to clipboard.",
                    window,
                    cx,
                );
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_code_contract_follows_three_state_drawer_semantics() {
        let mut open = false;
        let mut tab = RightDrawerTab::Customize;

        // Closed -> open on Code & Contract.
        apply_toggle_code_contract(&mut open, &mut tab);
        assert!(open);
        assert_eq!(tab, RightDrawerTab::CodeAndContract);

        // Open on Code & Contract -> close.
        apply_toggle_code_contract(&mut open, &mut tab);
        assert!(!open);
        assert_eq!(tab, RightDrawerTab::CodeAndContract);

        // Open on Customize -> switch to Code & Contract without closing.
        open = true;
        tab = RightDrawerTab::Customize;
        apply_toggle_code_contract(&mut open, &mut tab);
        assert!(open);
        assert_eq!(tab, RightDrawerTab::CodeAndContract);

        // Open on Code & Contract again -> close.
        apply_toggle_code_contract(&mut open, &mut tab);
        assert!(!open);
    }

    #[test]
    fn lazy_code_contract_cache_syncs_pages_and_reflects_custom_mixer() {
        use norel_design::{
            CardStyle, DesignConfig, DesignPresetBuilder, PlatformCapabilities, PresetId,
        };

        use crate::inspector::{CodeContractState, sync_code_contract_for_page};

        let caps = PlatformCapabilities::detect_baseline();
        let ceramic = DesignPreset::resolve(DesignConfig::ceramic(), caps);
        let mut code = CodeContractState::default();

        sync_code_contract_for_page(&mut code, "colors");
        assert!(code.show_all && code.dirty && code.cached_report.is_none());

        refresh_code_contract_cache(&mut code, &ceramic, caps, "colors");
        assert!(!code.dirty && !code.cached_text.is_empty());
        assert!(code.cached_report.as_ref().is_some_and(|r| r.passed()));

        sync_code_contract_for_page(&mut code, "controls");
        assert!(!code.show_all && code.selected_id == Some("button"));

        select_code_component(&mut code, "toolbar", "controls");
        assert!(code.show_all && code.selected_id == Some("toolbar"));

        code.view = CodeView::Toml;
        code.dirty = true;
        let mixed =
            DesignPresetBuilder::from_preset(PresetId::Ceramic, DesignConfig::ceramic(), caps)
                .card_style(CardStyle::HardOffsetCard)
                .build();
        refresh_code_contract_cache(&mut code, &mixed, caps, "controls");
        assert!(code.cached_text.contains("[overrides]"));
        assert!(code.cached_text.contains("hard_offset_card"));
    }
}
