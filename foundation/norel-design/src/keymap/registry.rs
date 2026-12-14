//! Command descriptor model and searchable [`CommandRegistry`].

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::keymap::chord::KeyChord;

/// Stable, dot-namespaced identifier for a command (e.g. `"norel.command_palette"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CommandId(String);

impl CommandId {
    /// Creates a new [`CommandId`].
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Returns the raw string identifier.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for CommandId {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for CommandId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl fmt::Display for CommandId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Metadata describing an invocable command exposed to keybindings, toolbars,
/// and the command palette.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandDescriptor {
    /// Unique stable command ID.
    pub id: CommandId,
    /// Human-readable command title.
    pub title: String,
    /// Grouping category (e.g. `"Navigation"`, `"Appearance"`, `"Pane"`).
    pub category: String,
    /// Optional longer description shown as secondary text.
    pub description: String,
    /// Optional logical keybinding chord.
    pub shortcut: Option<KeyChord>,
    /// Optional GPUI key-context scope predicate (e.g. `"Workbench"`, `"!Input"`).
    /// `None` binds globally.
    #[serde(default)]
    pub when: Option<String>,
    /// Extra search aliases (e.g. Chinese/English synonyms).
    pub keywords: Vec<String>,
}

/// Detected shortcut conflict between two commands bound to the same [`KeyChord`] in overlapping
/// key-context scopes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShortcutConflict {
    pub chord: KeyChord,
    pub first: CommandId,
    pub second: CommandId,
    pub first_when: Option<String>,
    pub second_when: Option<String>,
}

impl CommandDescriptor {
    /// Creates a new [`CommandDescriptor`] with required identity fields.
    #[must_use]
    pub fn new(
        id: impl Into<CommandId>,
        title: impl Into<String>,
        category: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            category: category.into(),
            description: String::new(),
            shortcut: None,
            when: None,
            keywords: Vec::new(),
        }
    }

    /// Attaches a human-readable description.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// Attaches a logical [`KeyChord`] shortcut.
    #[must_use]
    pub const fn with_shortcut(mut self, shortcut: KeyChord) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    /// Attaches a GPUI key-context scope expression (e.g. `"Editor"`, `"Workbench && !Input"`).
    #[must_use]
    pub fn with_when(mut self, scope: impl Into<String>) -> Self {
        let s = scope.into();
        self.when = (!s.trim().is_empty()).then_some(s);
        self
    }

    /// Attaches additional search keywords/aliases.
    #[must_use]
    pub fn with_keywords<I, S>(mut self, keywords: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }
}

/// Ordered, searchable registry of suite commands and their logical shortcuts.
#[derive(Debug, Default, Clone)]
pub struct CommandRegistry {
    commands: Vec<CommandDescriptor>,
}

impl CommandRegistry {
    /// Creates an empty [`CommandRegistry`].
    #[must_use]
    pub const fn new() -> Self {
        Self {
            commands: Vec::new(),
        }
    }

    /// Creates a [`CommandRegistry`] pre-populated with standard Norel commands
    /// (`Primary+K`, `Primary+F`, `Primary+W`, preset/theme/density/sidebar toggles).
    #[must_use]
    pub fn with_standard_commands() -> Self {
        let mut registry = Self::new();
        registry.register(
            CommandDescriptor::new(
                "norel.command_palette",
                "Open Command Palette",
                "Navigation",
            )
            .with_description("Search and run any command across the active workspace")
            .with_shortcut(KeyChord::primary('k'))
            .with_keywords(["palette", "search", "命令面板", "搜索命令"]),
        );
        registry.register(
            CommandDescriptor::new("norel.find", "Find in Active View", "Navigation")
                .with_description("Focus incremental search inside the current pane")
                .with_shortcut(KeyChord::primary('f'))
                .with_keywords(["search", "filter", "查找"]),
        );
        registry.register(
            CommandDescriptor::new("norel.close_pane", "Close Active Pane", "Pane")
                .with_description("Close the currently focused tab or pane")
                .with_shortcut(KeyChord::primary('w'))
                .with_keywords(["tab", "close", "关闭面板"]),
        );
        registry.register(
            CommandDescriptor::new("norel.switch_preset", "Switch Design Preset", "Appearance")
                .with_description(
                    "Cycle between Precision, Tonal, Paper, Atmosphere, Tactile, and Swiss design presets",
                )
                .with_shortcut(KeyChord::primary_shift('p'))
                .with_keywords([
                    "precision",
                    "tonal",
                    "paper",
                    "atmosphere",
                    "tactile",
                    "swiss",
                    "preset",
                    "预设",
                    "设计语言",
                    "纸张",
                    "半透明",
                    "硬件",
                    "工业",
                    "瑞士",
                    "网格",
                    "野兽派",
                ]),
        );
        registry.register(
            CommandDescriptor::new(
                "norel.reset_defaults",
                "Reset Preset Defaults",
                "Appearance",
            )
            .with_description(
                "Restore mode, seed, density, reduced motion, and backdrop to preset defaults",
            )
            .with_keywords(["reset", "defaults", "restore", "重置", "默认"]),
        );
        registry.register(
            CommandDescriptor::new("norel.cycle_theme", "Cycle Theme Mode", "Appearance")
                .with_description("Cycle between Light, Dark, and OLED appearance modes")
                .with_shortcut(KeyChord::primary_shift('t'))
                .with_keywords(["dark", "light", "oled", "theme", "主题", "明暗"]),
        );
        registry.register(
            CommandDescriptor::new("norel.toggle_inspector", "Toggle Inspector Panel", "Layout")
                .with_description("Show or hide the right-hand design inspector")
                .with_shortcut(KeyChord::primary('i'))
                .with_keywords(["inspector", "properties", "检查器"]),
        );
        registry.register(
            CommandDescriptor::new("norel.toggle_sidebar", "Toggle Navigation Rail", "Layout")
                .with_description("Expand or collapse the navigation sidebar/rail")
                .with_shortcut(KeyChord::primary('b'))
                .with_keywords(["sidebar", "nav", "侧边栏"]),
        );
        registry
    }

    /// Inserts `command`, replacing any existing entry with the same [`CommandId`].
    pub fn register(&mut self, command: CommandDescriptor) -> Option<CommandDescriptor> {
        if let Some(existing) = self.commands.iter_mut().find(|item| item.id == command.id) {
            return Some(std::mem::replace(existing, command));
        }
        self.commands.push(command);
        None
    }

    /// Removes the command matching `id`, if present.
    pub fn unregister(&mut self, id: &CommandId) -> Option<CommandDescriptor> {
        let index = self.commands.iter().position(|item| &item.id == id)?;
        Some(self.commands.remove(index))
    }

    /// Looks up a command by its [`CommandId`].
    #[must_use]
    pub fn get(&self, id: &CommandId) -> Option<&CommandDescriptor> {
        self.commands.iter().find(|item| &item.id == id)
    }

    /// Returns the number of registered commands.
    #[must_use]
    pub fn len(&self) -> usize {
        self.commands.len()
    }

    /// Returns `true` if no commands are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// Returns all registered commands in registration order.
    #[must_use]
    pub fn all(&self) -> Vec<&CommandDescriptor> {
        self.commands.iter().collect()
    }

    /// Returns all commands bound to `chord`.
    #[must_use]
    pub fn find_by_chord(&self, chord: KeyChord) -> Vec<&CommandDescriptor> {
        self.commands
            .iter()
            .filter(|cmd| cmd.shortcut == Some(chord))
            .collect()
    }

    /// Returns all commands bound to `chord` whose scope matches `scope` (including global `None`
    /// bindings that overlap any scope).
    #[must_use]
    pub fn find_by_chord_in_scope(
        &self,
        chord: KeyChord,
        scope: Option<&str>,
    ) -> Vec<&CommandDescriptor> {
        self.commands
            .iter()
            .filter(|cmd| cmd.shortcut == Some(chord) && scopes_overlap(cmd.when.as_deref(), scope))
            .collect()
    }

    /// Detects pairwise shortcut collisions where two commands share the same [`KeyChord`] in
    /// overlapping key-context scopes (global `None` overlaps any scope; two distinct non-empty
    /// scopes like `"Editor"` vs `"Sidebar"` do not conflict).
    #[must_use]
    pub fn detect_conflicts(&self) -> Vec<ShortcutConflict> {
        let mut conflicts = Vec::new();
        for (ix, a) in self.commands.iter().enumerate() {
            let Some(chord) = a.shortcut else {
                continue;
            };
            for b in &self.commands[ix + 1..] {
                if b.shortcut == Some(chord) && scopes_overlap(a.when.as_deref(), b.when.as_deref())
                {
                    conflicts.push(ShortcutConflict {
                        chord,
                        first: a.id.clone(),
                        second: b.id.clone(),
                        first_when: a.when.clone(),
                        second_when: b.when.clone(),
                    });
                }
            }
        }
        conflicts
    }

    /// Filters and ranks commands matching `query`.
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<&CommandDescriptor> {
        let tokens: Vec<String> = query
            .split_whitespace()
            .map(str::to_lowercase)
            .filter(|token| !token.is_empty())
            .collect();

        if tokens.is_empty() {
            return self.all();
        }

        let mut scored: Vec<(u32, usize, &CommandDescriptor)> = self
            .commands
            .iter()
            .enumerate()
            .filter_map(|(idx, cmd)| {
                let score = score_command(cmd, &tokens)?;
                Some((score, idx, cmd))
            })
            .collect();

        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        scored.into_iter().map(|(_, _, cmd)| cmd).collect()
    }
}

fn score_command(cmd: &CommandDescriptor, tokens: &[String]) -> Option<u32> {
    let title = cmd.title.to_lowercase();
    let category = cmd.category.to_lowercase();
    let id = cmd.id.as_str().to_lowercase();
    let description = cmd.description.to_lowercase();
    let keywords: Vec<String> = cmd.keywords.iter().map(|k| k.to_lowercase()).collect();

    let mut total_score: u32 = 0;

    for token in tokens {
        let token_score = if title == *token {
            100
        } else if title.starts_with(token.as_str()) {
            80
        } else if title.contains(token.as_str()) {
            60
        } else if keywords.iter().any(|kw| kw.contains(token.as_str())) {
            45
        } else if category.contains(token.as_str()) {
            35
        } else if id.contains(token.as_str()) {
            25
        } else if description.contains(token.as_str()) {
            15
        } else {
            return None;
        };
        total_score = total_score.saturating_add(token_score);
    }

    Some(total_score)
}

fn scopes_overlap(a: Option<&str>, b: Option<&str>) -> bool {
    match (a.map(str::trim), b.map(str::trim)) {
        (None | Some(""), _) | (_, None | Some("")) => true,
        (Some(x), Some(y)) => x == y,
    }
}
