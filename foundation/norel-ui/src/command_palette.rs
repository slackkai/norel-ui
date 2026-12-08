//! Modal command palette (`NorelCommandPalette`) wrapping borderless upstream `Command`
//! inside [`NorelRoot::open_dialog`] with auto-focus, keyboard navigation, `NorelKbd`
//! shortcut badges, and zero scroll/click bleed-through.

use std::rc::Rc;

use gpui_kit::component::command::{Command, CommandGroup, CommandItem, CommandState};
use gpui_kit::component::{ActiveTheme as _, IconName, IndexPath};
use gpui_kit::{
    App, AppContext as _, Entity, Focusable as _, FontWeight, IntoElement, ParentElement as _,
    SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px, transparent_black,
};
use norel_design::keymap::{CommandDescriptor, CommandId, CommandRegistry, KeyChord};

use crate::empty_state::NorelEmptyState;
use crate::kbd::NorelKbd;
use crate::root::NorelRoot;
use crate::theme_bridge::{
    active_backdrop_status, active_design_preset, color_with_alpha, rgba_to_hsla,
};

/// Shared callback invoked when a user confirms an item in [`NorelCommandPalette`].
pub type CommandExecuteHandler = Rc<dyn Fn(&CommandId, &mut Window, &mut App)>;

/// Modal command palette facade backed by `NorelRoot::open_dialog` and borderless upstream `Command`.
pub struct NorelCommandPalette;

impl NorelCommandPalette {
    /// Opens a modal command palette backed by [`NorelRoot::open_dialog`] + borderless upstream `Command`.
    ///
    /// - Groups commands by [`CommandDescriptor::category`] preserving first-seen order;
    /// - Passes title, category, description, id, and all keywords into upstream [`CommandItem`];
    /// - Renders each row via `CommandItem::child` with title, muted description, and right-aligned [`NorelKbd`];
    /// - On `Enter`/click (`on_confirm`), closes dialog cleanly via [`NorelRoot::close_dialog`] and invokes `on_execute`;
    /// - Auto-focuses the search field via `window.defer` so typing starts immediately after `Ctrl/Cmd+K`;
    /// - `Esc` clears a non-empty query first or dismisses the dialog cleanly.
    pub fn open(
        registry: CommandRegistry,
        placeholder: impl Into<SharedString>,
        on_execute: impl Fn(&CommandId, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) {
        let groups = Rc::new(Self::group_commands(&registry));
        let placeholder: SharedString = placeholder.into();
        let on_execute: CommandExecuteHandler = Rc::new(on_execute);
        let command_state = cx.new(|cx| CommandState::new(window, cx));

        let dialog_state = command_state.clone();
        NorelRoot::open_dialog(window, cx, move |dialog, window, cx| {
            let preset = active_design_preset(cx);
            let viewport = window.viewport_size();
            let viewport_w = f32::from(viewport.width);
            let viewport_h = f32::from(viewport.height);
            let dialog_w = (viewport_w - 48.0).clamp(300.0, 560.0);
            let list_max_h = (viewport_h - 196.0).clamp(150.0, 340.0);
            let margin_top = (viewport_h * 0.11).clamp(28.0, 88.0);
            let radius = preset.style.radius.lg;

            let state_for_content = dialog_state.clone();
            let groups_for_content = groups.clone();
            let placeholder_for_content = placeholder.clone();
            let on_execute_for_content = on_execute.clone();

            dialog
                .width(px(dialog_w))
                .margin_top(px(margin_top))
                .p_0()
                .close_button(false)
                .overlay(true)
                .overlay_closable(true)
                .keyboard(true)
                .bg(cx.theme().popover)
                .rounded(px(radius))
                .content(move |content, _window, _cx| {
                    let command = build_palette_command(
                        &state_for_content,
                        &groups_for_content,
                        &placeholder_for_content,
                        list_max_h,
                        on_execute_for_content.clone(),
                    );
                    content.p_0().child(command)
                })
        });

        window.defer(cx, move |window, cx| {
            let focus_handle = command_state.read(cx).focus_handle(cx);
            focus_handle.focus(window, cx);
        });
    }

    /// Groups registered commands by [`CommandDescriptor::category`] while preserving
    /// deterministic first-seen category and command registration order.
    #[must_use]
    pub fn group_commands(registry: &CommandRegistry) -> Vec<(String, Vec<CommandDescriptor>)> {
        let mut groups: Vec<(String, Vec<CommandDescriptor>)> = Vec::new();
        for cmd in registry.all() {
            let category = if cmd.category.trim().is_empty() {
                "General".to_string()
            } else {
                cmd.category.clone()
            };
            if let Some((_, items)) = groups.iter_mut().find(|(name, _)| name == &category) {
                items.push(cmd.clone());
            } else {
                groups.push((category, vec![cmd.clone()]));
            }
        }
        groups
    }

    /// Resolves an upstream [`IndexPath`] (`section`, `row`) from a grouped `Command` back
    /// to its [`CommandId`].
    #[must_use]
    pub fn resolve_command_id(
        groups: &[(String, Vec<CommandDescriptor>)],
        path: IndexPath,
    ) -> Option<CommandId> {
        groups
            .get(path.section)
            .and_then(|(_, items)| items.get(path.row))
            .map(|cmd| cmd.id.clone())
    }
}

fn build_palette_command(
    state: &Entity<CommandState>,
    groups: &Rc<Vec<(String, Vec<CommandDescriptor>)>>,
    placeholder: &SharedString,
    list_max_h: f32,
    on_execute: CommandExecuteHandler,
) -> Command {
    let groups_for_confirm = groups.clone();
    let mut command = Command::new(state)
        // Always borderless inside Dialog to prevent permanent FastRoundedClip.
        .bordered(false)
        .bg(transparent_black())
        .placeholder(placeholder.clone())
        .max_h(px(list_max_h))
        .empty(|state, _window, cx| render_palette_empty(state.query(cx)))
        .footer(|state, _window, cx| render_palette_footer(state.matched_count(), cx))
        .on_confirm(move |path, window, cx| {
            if let Some(cmd_id) = NorelCommandPalette::resolve_command_id(&groups_for_confirm, path)
            {
                NorelRoot::close_dialog(window, cx);
                on_execute(&cmd_id, window, cx);
            }
        });

    for (category, items) in groups.iter() {
        let mut group = CommandGroup::new().label(category.clone());
        for cmd in items {
            group = group.item(build_command_item(cmd));
        }
        command = command.group(group);
    }
    command
}

fn build_command_item(cmd: &CommandDescriptor) -> CommandItem {
    let mut search_terms: Vec<SharedString> = Vec::with_capacity(cmd.keywords.len() + 3);
    search_terms.push(SharedString::from(cmd.category.clone()));
    if !cmd.description.is_empty() {
        search_terms.push(SharedString::from(cmd.description.clone()));
    }
    search_terms.push(SharedString::from(cmd.id.as_str().to_owned()));
    search_terms.extend(cmd.keywords.iter().cloned().map(SharedString::from));

    let title = SharedString::from(cmd.title.clone());
    let description = SharedString::from(cmd.description.clone());
    let shortcut = cmd.shortcut;

    CommandItem::new()
        .label(title.clone())
        .keywords(search_terms)
        .child(move |_window, cx| render_palette_row(&title, &description, shortcut, cx))
}

fn render_palette_row(
    title: &SharedString,
    description: &SharedString,
    shortcut: Option<KeyChord>,
    cx: &App,
) -> impl IntoElement + use<> {
    let preset = active_design_preset(cx);
    let typography = &preset.style.typography;
    let has_description = !description.is_empty();

    div()
        .w_full()
        .min_w(px(0.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .py(px(2.0))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .w_full()
                        .min_w(px(0.0))
                        .text_size(px(typography.body_px))
                        .font_weight(FontWeight::MEDIUM)
                        .child(title.clone()),
                )
                .when(has_description, |this| {
                    this.child(
                        div()
                            .w_full()
                            .min_w(px(0.0))
                            .text_size(px(typography.caption_px))
                            .opacity(0.72)
                            .child(description.clone()),
                    )
                }),
        )
        .when_some(shortcut, |this, chord| {
            this.child(NorelKbd::chord(chord).compact(true))
        })
}

fn render_palette_empty(query: SharedString) -> impl IntoElement {
    let trimmed = query.trim();
    let description = if trimmed.is_empty() {
        "No commands are currently registered in this workspace.".to_string()
    } else {
        format!("No command matched \"{trimmed}\". Try another keyword or press Esc to clear.")
    };

    NorelEmptyState::new("No matching commands")
        .description(description)
        .icon(IconName::Search)
        .compact(true)
        .framed(false)
}

fn render_palette_footer(matched_count: usize, cx: &App) -> impl IntoElement + use<> {
    let preset = active_design_preset(cx);
    let style = &preset.style;
    let border_alpha = if active_backdrop_status(cx).0.is_translucent() {
        style.backdrop_alpha.border_alpha
    } else {
        1.0
    };
    let border = color_with_alpha(style.colors.outline_variant, border_alpha);
    let muted = rgba_to_hsla(style.colors.on_surface_muted);
    let caption_px = style.typography.caption_px;
    let count_label = if matched_count == 1 {
        "1 command".to_string()
    } else {
        format!("{matched_count} commands")
    };

    div()
        .w_full()
        .min_w(px(0.0))
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .px(px(12.0))
        .py(px(8.0))
        .border_t_1()
        .border_color(border)
        .text_size(px(caption_px))
        .text_color(muted)
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .child(footer_hint("↑↓", "Navigate"))
                .child(footer_hint("Enter", "Run"))
                .child(footer_hint("Esc", "Clear / Close")),
        )
        .child(div().whitespace_nowrap().child(count_label))
}

fn footer_hint(keys: &'static str, action: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(4.0))
        .child(NorelKbd::label(keys).compact(true))
        .child(div().whitespace_nowrap().child(action))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_commands_preserves_first_seen_category_and_item_order() {
        let mut registry = CommandRegistry::new();
        registry.register(CommandDescriptor::new(
            "cmd.nav_1",
            "Open Home",
            "Navigation",
        ));
        registry.register(CommandDescriptor::new(
            "cmd.app_1",
            "Dark Mode",
            "Appearance",
        ));
        registry.register(CommandDescriptor::new(
            "cmd.nav_2",
            "Open Settings",
            "Navigation",
        ));
        registry.register(CommandDescriptor::new("cmd.misc", "Uncategorized", "   "));

        let groups = NorelCommandPalette::group_commands(&registry);
        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].0, "Navigation");
        assert_eq!(groups[0].1.len(), 2);
        assert_eq!(groups[0].1[0].id.as_str(), "cmd.nav_1");
        assert_eq!(groups[0].1[1].id.as_str(), "cmd.nav_2");

        assert_eq!(groups[1].0, "Appearance");
        assert_eq!(groups[1].1.len(), 1);
        assert_eq!(groups[1].1[0].id.as_str(), "cmd.app_1");

        assert_eq!(groups[2].0, "General");
        assert_eq!(groups[2].1.len(), 1);
        assert_eq!(groups[2].1[0].id.as_str(), "cmd.misc");
    }

    #[test]
    fn resolve_command_id_maps_index_path_and_rejects_out_of_bounds() {
        let registry = CommandRegistry::with_standard_commands();
        let groups = NorelCommandPalette::group_commands(&registry);
        assert!(!groups.is_empty());

        let first = NorelCommandPalette::resolve_command_id(&groups, IndexPath::new(0).section(0));
        assert_eq!(first, Some(CommandId::new("norel.command_palette")));

        let second_in_nav =
            NorelCommandPalette::resolve_command_id(&groups, IndexPath::new(1).section(0));
        assert_eq!(second_in_nav, Some(CommandId::new("norel.find")));

        let out_of_range_row =
            NorelCommandPalette::resolve_command_id(&groups, IndexPath::new(99).section(0));
        assert!(out_of_range_row.is_none());

        let out_of_range_section =
            NorelCommandPalette::resolve_command_id(&groups, IndexPath::new(0).section(99));
        assert!(out_of_range_section.is_none());
    }
}
