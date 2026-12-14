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

use crate::desktop::i18n::NorelLocaleStrings;
use crate::empty_state::NorelEmptyState;
use crate::kbd::NorelKbd;
use crate::root::NorelRoot;
use crate::theme_bridge::{color_with_alpha, rgba_to_hsla, with_active_design_state};

/// Shared callback invoked when a user confirms an item in [`NorelCommandPalette`].
pub type CommandExecuteHandler = Rc<dyn Fn(&CommandId, &mut Window, &mut App)>;

struct PreparedPaletteItem {
    id: CommandId,
    title: SharedString,
    description: SharedString,
    shortcut: Option<KeyChord>,
    search_terms: Vec<SharedString>,
}

struct PreparedPaletteGroup {
    category: SharedString,
    items: Vec<PreparedPaletteItem>,
}

fn prepare_groups(groups: Vec<(String, Vec<CommandDescriptor>)>) -> Vec<PreparedPaletteGroup> {
    groups
        .into_iter()
        .map(|(category, items)| PreparedPaletteGroup {
            category: SharedString::from(category),
            items: items.into_iter().map(prepare_item).collect(),
        })
        .collect()
}

fn prepare_item(cmd: CommandDescriptor) -> PreparedPaletteItem {
    let mut search_terms = Vec::with_capacity(cmd.keywords.len() + 3);
    search_terms.push(SharedString::from(cmd.category));
    if !cmd.description.is_empty() {
        search_terms.push(SharedString::from(cmd.description.clone()));
    }
    search_terms.push(SharedString::from(cmd.id.as_str().to_owned()));
    search_terms.extend(cmd.keywords.into_iter().map(SharedString::from));
    PreparedPaletteItem {
        id: cmd.id,
        title: SharedString::from(cmd.title),
        description: SharedString::from(cmd.description),
        shortcut: cmd.shortcut,
        search_terms,
    }
}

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
        let mut strings = NorelLocaleStrings::current();
        strings.palette_placeholder = placeholder.into();
        Self::open_with_strings(registry, strings, on_execute, window, cx);
    }

    /// Opens a localized command palette using [`NorelLocaleStrings`], pre-building item strings
    /// once so typing in the search field allocates zero redundant descriptor copies.
    pub fn open_with_strings(
        registry: CommandRegistry,
        strings: NorelLocaleStrings,
        on_execute: impl Fn(&CommandId, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) {
        let prepared = Rc::new(prepare_groups(Self::group_commands(&registry)));
        let strings = Rc::new(strings);
        let on_execute: CommandExecuteHandler = Rc::new(on_execute);
        let command_state = cx.new(|cx| CommandState::new(window, cx));

        let dialog_state = command_state.clone();
        NorelRoot::open_dialog(window, cx, move |dialog, window, cx| {
            let radius = with_active_design_state(cx, |p, _| p.style.radius.lg);
            let viewport = window.viewport_size();
            let viewport_w = f32::from(viewport.width);
            let viewport_h = f32::from(viewport.height);
            let dialog_w = (viewport_w - 48.0).clamp(300.0, 560.0);
            let list_max_h = (viewport_h - 196.0).clamp(150.0, 340.0);
            let margin_top = (viewport_h * 0.11).clamp(28.0, 88.0);

            let state_for_content = dialog_state.clone();
            let groups_for_content = prepared.clone();
            let strings_for_content = strings.clone();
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
                        &strings_for_content,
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
    groups: &Rc<Vec<PreparedPaletteGroup>>,
    strings: &Rc<NorelLocaleStrings>,
    list_max_h: f32,
    on_execute: CommandExecuteHandler,
) -> Command {
    let groups_for_confirm = groups.clone();
    let empty_title = strings.palette_empty_title.clone();
    let footer_strings = strings.clone();
    let mut command = Command::new(state)
        // Always borderless inside Dialog to prevent permanent FastRoundedClip.
        .bordered(false)
        .bg(transparent_black())
        .placeholder(strings.palette_placeholder.clone())
        .max_h(px(list_max_h))
        .empty(move |state, _window, cx| render_palette_empty(&empty_title, state.query(cx)))
        .footer(move |state, _window, cx| {
            render_palette_footer(state.matched_count(), &footer_strings, cx)
        })
        .on_confirm(move |path, window, cx| {
            let cmd_id = groups_for_confirm
                .get(path.section)
                .and_then(|g| g.items.get(path.row))
                .map(|item| item.id.clone());
            if let Some(cmd_id) = cmd_id {
                NorelRoot::close_dialog(window, cx);
                on_execute(&cmd_id, window, cx);
            }
        });

    for group_data in groups.iter() {
        let mut group = CommandGroup::new().label(group_data.category.clone());
        for cmd in &group_data.items {
            group = group.item(build_command_item(cmd));
        }
        command = command.group(group);
    }
    command
}

fn build_command_item(cmd: &PreparedPaletteItem) -> CommandItem {
    let title = cmd.title.clone();
    let description = cmd.description.clone();
    let shortcut = cmd.shortcut;

    CommandItem::new()
        .label(title.clone())
        .keywords(cmd.search_terms.clone())
        .child(move |_window, cx| render_palette_row(&title, &description, shortcut, cx))
}

fn render_palette_row(
    title: &SharedString,
    description: &SharedString,
    shortcut: Option<KeyChord>,
    cx: &App,
) -> impl IntoElement + use<> {
    let (body_px, caption_px) = with_active_design_state(cx, |p, _| {
        (p.style.typography.body_px, p.style.typography.caption_px)
    });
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
                        .text_size(px(body_px))
                        .font_weight(FontWeight::MEDIUM)
                        .child(title.clone()),
                )
                .when(has_description, |this| {
                    this.child(
                        div()
                            .w_full()
                            .min_w(px(0.0))
                            .text_size(px(caption_px))
                            .opacity(0.72)
                            .child(description.clone()),
                    )
                }),
        )
        .when_some(shortcut, |this, chord| {
            this.child(NorelKbd::chord(chord).compact(true))
        })
}

fn render_palette_empty(
    empty_title: &SharedString,
    query: SharedString,
) -> impl IntoElement + use<> {
    let trimmed = query.trim();
    let description = if trimmed.is_empty() {
        "No commands are currently registered in this workspace.".to_string()
    } else {
        format!("No command matched \"{trimmed}\". Try another keyword or press Esc to clear.")
    };

    NorelEmptyState::new(empty_title.clone())
        .description(description)
        .icon(IconName::Search)
        .compact(true)
        .framed(false)
}

fn render_palette_footer(
    matched_count: usize,
    strings: &NorelLocaleStrings,
    cx: &App,
) -> impl IntoElement + use<> {
    let (border, muted, caption_px) = with_active_design_state(cx, |p, backdrop| {
        let style = &p.style;
        let border_alpha = if backdrop.is_translucent() {
            style.backdrop_alpha.border_alpha
        } else {
            1.0
        };
        (
            color_with_alpha(style.colors.outline_variant, border_alpha),
            rgba_to_hsla(style.colors.on_surface_muted),
            style.typography.caption_px,
        )
    });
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
                .child(footer_hint("↑↓", strings.palette_nav_hint.clone()))
                .child(footer_hint("Enter", strings.palette_run_hint.clone()))
                .child(footer_hint("Esc", strings.palette_close_hint.clone())),
        )
        .child(div().whitespace_nowrap().child(count_label))
}

fn footer_hint(keys: &'static str, action: SharedString) -> impl IntoElement {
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
