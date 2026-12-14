//! Platform-agnostic logical keybinding chords built on [`PrimaryModifier`].

use serde::{Deserialize, Serialize};

use crate::pal::{PlatformKind, PrimaryModifier};

/// Logical modifier flags decoupled from OS-specific Cmd/Ctrl conventions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct KeyModifiers {
    /// Primary shortcut modifier (`Cmd` on macOS, `Ctrl` on Windows/Linux/Android).
    pub primary: bool,
    /// Shift modifier.
    pub shift: bool,
    /// Alt / Option modifier.
    pub alt: bool,
    /// Secondary platform modifier (`Ctrl` on macOS when `primary` is `Cmd`).
    pub secondary: bool,
}

impl KeyModifiers {
    /// No modifier keys pressed.
    pub const NONE: Self = Self {
        primary: false,
        shift: false,
        alt: false,
        secondary: false,
    };

    /// Primary shortcut modifier only (`Cmd` on macOS, `Ctrl` elsewhere).
    pub const PRIMARY: Self = Self {
        primary: true,
        shift: false,
        alt: false,
        secondary: false,
    };

    /// `Primary + Shift`.
    pub const PRIMARY_SHIFT: Self = Self {
        primary: true,
        shift: true,
        alt: false,
        secondary: false,
    };

    /// `Primary + Alt`.
    pub const PRIMARY_ALT: Self = Self {
        primary: true,
        shift: false,
        alt: true,
        secondary: false,
    };

    /// `Shift` only.
    pub const SHIFT: Self = Self {
        primary: false,
        shift: true,
        alt: false,
        secondary: false,
    };

    /// `Alt` / `Option` only.
    pub const ALT: Self = Self {
        primary: false,
        shift: false,
        alt: true,
        secondary: false,
    };
}

/// Logical key identifier independent of any GUI framework.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LogicalKey {
    /// Printable character key (normalized lowercase ASCII where applicable).
    Char(char),
    /// Return / Enter key.
    Enter,
    /// Escape key.
    Escape,
    /// Tab key.
    Tab,
    /// Backspace key.
    Backspace,
    /// Forward delete key.
    Delete,
    /// Home navigation key.
    Home,
    /// End navigation key.
    End,
    /// PageUp navigation key.
    PageUp,
    /// PageDown navigation key.
    PageDown,
    /// Insert key.
    Insert,
    /// Space bar.
    Space,
    /// Up arrow key.
    Up,
    /// Down arrow key.
    Down,
    /// Left arrow key.
    Left,
    /// Right arrow key.
    Right,
    /// Function key (`F1..=F12`).
    F(u8),
}

impl LogicalKey {
    /// Normalizes ASCII characters to lowercase so `Char('K')` and `Char('k')` match.
    #[must_use]
    pub const fn char_key(ch: char) -> Self {
        Self::Char(ch.to_ascii_lowercase())
    }

    /// Human-readable key label shown in menus and command palettes.
    #[must_use]
    pub fn display_label(self) -> String {
        match self {
            Self::Char(ch) => ch.to_ascii_uppercase().to_string(),
            Self::Enter => "Enter".to_string(),
            Self::Escape => "Esc".to_string(),
            Self::Tab => "Tab".to_string(),
            Self::Backspace => "Backspace".to_string(),
            Self::Delete => "Delete".to_string(),
            Self::Home => "Home".to_string(),
            Self::End => "End".to_string(),
            Self::PageUp => "PageUp".to_string(),
            Self::PageDown => "PageDown".to_string(),
            Self::Insert => "Insert".to_string(),
            Self::Space => "Space".to_string(),
            Self::Up => "Up".to_string(),
            Self::Down => "Down".to_string(),
            Self::Left => "Left".to_string(),
            Self::Right => "Right".to_string(),
            Self::F(n) => format!("F{n}"),
        }
    }

    /// Canonical lowercase key name compatible with GPUI keystroke specs.
    #[must_use]
    pub fn gpui_key_name(self) -> String {
        match self {
            Self::Char(ch) => ch.to_ascii_lowercase().to_string(),
            Self::Enter => "enter".to_string(),
            Self::Escape => "escape".to_string(),
            Self::Tab => "tab".to_string(),
            Self::Backspace => "backspace".to_string(),
            Self::Delete => "delete".to_string(),
            Self::Home => "home".to_string(),
            Self::End => "end".to_string(),
            Self::PageUp => "pageup".to_string(),
            Self::PageDown => "pagedown".to_string(),
            Self::Insert => "insert".to_string(),
            Self::Space => "space".to_string(),
            Self::Up => "up".to_string(),
            Self::Down => "down".to_string(),
            Self::Left => "left".to_string(),
            Self::Right => "right".to_string(),
            Self::F(n) => format!("f{n}"),
        }
    }
}

/// A logical single-step keyboard shortcut (`modifiers + key`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KeyChord {
    /// Logical modifiers.
    pub modifiers: KeyModifiers,
    /// Trigger key.
    pub key: LogicalKey,
}

impl KeyChord {
    /// Creates a chord from explicit modifiers and a [`LogicalKey`].
    #[must_use]
    pub const fn new(modifiers: KeyModifiers, key: LogicalKey) -> Self {
        Self { modifiers, key }
    }

    /// Creates a `Primary + <char>` chord (e.g. `Primary + K`, `Primary + F`, `Primary + W`).
    #[must_use]
    pub const fn primary(ch: char) -> Self {
        Self {
            modifiers: KeyModifiers::PRIMARY,
            key: LogicalKey::char_key(ch),
        }
    }

    /// Creates a `Primary + Shift + <char>` chord.
    #[must_use]
    pub const fn primary_shift(ch: char) -> Self {
        Self {
            modifiers: KeyModifiers::PRIMARY_SHIFT,
            key: LogicalKey::char_key(ch),
        }
    }

    /// Creates an unmodified key chord (e.g. `Escape`).
    #[must_use]
    pub const fn plain(key: LogicalKey) -> Self {
        Self {
            modifiers: KeyModifiers::NONE,
            key,
        }
    }

    /// Formats this chord for display using `primary` (`⌘K` on macOS, `Ctrl+K` on Win/Linux).
    #[must_use]
    pub fn format_for(self, primary: PrimaryModifier) -> String {
        let key_label = self.key.display_label();
        match primary {
            PrimaryModifier::Cmd => {
                let mut out = String::new();
                if self.modifiers.secondary {
                    out.push('⌃');
                }
                if self.modifiers.alt {
                    out.push('⌥');
                }
                if self.modifiers.shift {
                    out.push('⇧');
                }
                if self.modifiers.primary {
                    out.push_str(primary.symbol());
                }
                out.push_str(&key_label);
                out
            }
            PrimaryModifier::Ctrl => {
                let mut parts: Vec<&str> = Vec::with_capacity(5);
                if self.modifiers.primary {
                    parts.push(primary.label());
                }
                if self.modifiers.secondary {
                    parts.push("Meta");
                }
                if self.modifiers.alt {
                    parts.push("Alt");
                }
                if self.modifiers.shift {
                    parts.push("Shift");
                }
                parts.push(&key_label);
                parts.join("+")
            }
        }
    }

    /// Formats this chord for display on a specific [`PlatformKind`].
    #[must_use]
    pub fn format_for_platform(self, platform: PlatformKind) -> String {
        self.format_for(platform.primary_modifier())
    }

    /// Formats this chord for the current compile-time platform.
    #[must_use]
    pub fn format_current(self) -> String {
        self.format_for(PrimaryModifier::current())
    }

    /// Converts this chord into a GPUI keystroke string (`"cmd-k"` or `"ctrl-k"`).
    #[must_use]
    pub fn to_gpui_keystroke(self, primary: PrimaryModifier) -> String {
        let key_name = self.key.gpui_key_name();
        let mut parts: Vec<&str> = Vec::with_capacity(5);
        if self.modifiers.primary {
            parts.push(primary.gpui_key_prefix());
        }
        if self.modifiers.secondary {
            let secondary = match primary {
                PrimaryModifier::Cmd => "ctrl",
                PrimaryModifier::Ctrl => "cmd",
            };
            parts.push(secondary);
        }
        if self.modifiers.alt {
            parts.push("alt");
        }
        if self.modifiers.shift {
            parts.push("shift");
        }
        parts.push(&key_name);
        parts.join("-")
    }
}
