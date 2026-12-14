//! Reusable command orchestrator ([`CommandHub`]) pairing [`CommandRegistry`] metadata,
//! executable handlers, dynamic enabled predicates, shortcut conflict inspection, MRU ordering,
//! and one-line [`NorelCommandPalette`] launch — without forcing global state.

use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use gpui_kit::{App, SharedString, Window};
use norel_design::keymap::{CommandDescriptor, CommandId, CommandRegistry, ShortcutConflict};

use crate::command_palette::NorelCommandPalette;

const MAX_RECENT_COMMANDS: usize = 8;

type CommandHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type CommandEnabledFn = Rc<dyn Fn(&App) -> bool>;

#[derive(Clone)]
struct RegisteredCommand {
    handler: CommandHandler,
    enabled: Option<CommandEnabledFn>,
}

/// Composable command registry + dispatcher + MRU command palette orchestrator.
///
/// Hosts own a `CommandHub` directly (in a root view, entity, or optional `Global`), register
/// commands with handlers and optional `enabled` predicates, inspect shortcut conflicts via
/// [`Self::conflicts`], and open the palette in one call via [`Self::open_palette`].
#[derive(Clone, Default)]
pub struct CommandHub {
    registry: CommandRegistry,
    handlers: HashMap<CommandId, RegisteredCommand>,
    recent: VecDeque<CommandId>,
}

impl CommandHub {
    /// Creates an empty [`CommandHub`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a command descriptor with its executable handler.
    pub fn register(
        &mut self,
        descriptor: CommandDescriptor,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> &mut Self {
        let id = descriptor.id.clone();
        self.registry.register(descriptor);
        self.handlers.insert(
            id,
            RegisteredCommand {
                handler: Rc::new(handler),
                enabled: None,
            },
        );
        self
    }

    /// Registers a command with a dynamic `is_enabled(&App) -> bool` guard; disabled commands are
    /// hidden from the palette and rejected by [`Self::execute`].
    pub fn register_guarded(
        &mut self,
        descriptor: CommandDescriptor,
        is_enabled: impl Fn(&App) -> bool + 'static,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> &mut Self {
        let id = descriptor.id.clone();
        self.registry.register(descriptor);
        self.handlers.insert(
            id,
            RegisteredCommand {
                handler: Rc::new(handler),
                enabled: Some(Rc::new(is_enabled)),
            },
        );
        self
    }

    /// Unregisters a command and removes its handler and MRU entry.
    pub fn unregister(&mut self, id: &CommandId) -> bool {
        let removed = self.registry.unregister(id).is_some();
        let _ = self.handlers.remove(id);
        self.recent.retain(|r| r != id);
        removed
    }

    /// Immutable access to the underlying [`CommandRegistry`].
    #[must_use]
    pub const fn registry(&self) -> &CommandRegistry {
        &self.registry
    }

    /// Detects overlapping shortcut conflicts across registered commands.
    #[must_use]
    pub fn conflicts(&self) -> Vec<ShortcutConflict> {
        self.registry.detect_conflicts()
    }

    /// Returns recently executed command IDs in most-recently-used order.
    #[must_use]
    pub fn recent_ids(&self) -> Vec<CommandId> {
        self.recent.iter().cloned().collect()
    }

    /// Checks whether `id` is registered and currently enabled.
    #[must_use]
    pub fn is_enabled(&self, id: &CommandId, cx: &App) -> bool {
        let Some(entry) = self.handlers.get(id) else {
            return false;
        };
        entry.enabled.as_ref().is_none_or(|check| check(cx))
    }

    /// Executes `id` if registered and enabled, recording it in MRU history.
    pub fn execute(&mut self, id: &CommandId, window: &mut Window, cx: &mut App) -> bool {
        let Some(entry) = self.handlers.get(id).cloned() else {
            return false;
        };
        if let Some(check) = &entry.enabled
            && !check(cx)
        {
            return false;
        }
        self.record_recent(id.clone());
        (entry.handler)(window, cx);
        true
    }

    /// Builds a filtered [`CommandRegistry`] containing only currently enabled commands (excluding
    /// self-referential `"norel.command_palette"`), with recently used commands ordered first.
    #[must_use]
    pub fn palette_registry(&self, cx: &App) -> CommandRegistry {
        let mut out = CommandRegistry::new();
        for recent_id in &self.recent {
            if recent_id.as_str() == "norel.command_palette" {
                continue;
            }
            if let Some(desc) = self.registry.get(recent_id)
                && self.is_enabled(&desc.id, cx)
            {
                let mut recent_desc = desc.clone();
                recent_desc.category = "Recent".to_string();
                out.register(recent_desc);
            }
        }
        for desc in self.registry.all() {
            if desc.id.as_str() == "norel.command_palette" || out.get(&desc.id).is_some() {
                continue;
            }
            if self.is_enabled(&desc.id, cx) {
                out.register(desc.clone());
            }
        }
        out
    }

    /// Opens [`NorelCommandPalette`] backed by this hub's enabled commands + MRU history and
    /// routes confirmed selections through `on_execute` (typically invoking `hub.execute`).
    pub fn open_palette(
        &self,
        placeholder: impl Into<SharedString>,
        on_execute: impl Fn(&CommandId, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) {
        let reg = self.palette_registry(cx);
        NorelCommandPalette::open(reg, placeholder, on_execute, window, cx);
    }

    fn record_recent(&mut self, id: CommandId) {
        self.recent.retain(|existing| existing != &id);
        self.recent.push_front(id);
        while self.recent.len() > MAX_RECENT_COMMANDS {
            let _ = self.recent.pop_back();
        }
    }
}

#[cfg(test)]
mod tests {
    use norel_design::keymap::KeyChord;

    use super::*;

    #[test]
    fn command_hub_tracks_conflicts_registration_and_mru() {
        let mut hub = CommandHub::new();
        hub.register(
            CommandDescriptor::new("file.save", "Save", "File")
                .with_shortcut(KeyChord::primary('s'))
                .with_when("Editor"),
            |_, _| {},
        );
        hub.register(
            CommandDescriptor::new("file.save_alt", "Save Alt", "File")
                .with_shortcut(KeyChord::primary('s'))
                .with_when("Editor"),
            |_, _| {},
        );
        assert_eq!(hub.conflicts().len(), 1);
        assert!(hub.unregister(&CommandId::new("file.save_alt")));
        assert!(hub.conflicts().is_empty());

        hub.record_recent(CommandId::new("a"));
        hub.record_recent(CommandId::new("b"));
        hub.record_recent(CommandId::new("a"));
        assert_eq!(
            hub.recent_ids(),
            vec![CommandId::new("a"), CommandId::new("b")]
        );
    }
}
