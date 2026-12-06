//! Logical keybindings and searchable command registry built on [`crate::pal::PrimaryModifier`].

pub mod chord;
pub mod registry;

pub use chord::{KeyChord, KeyModifiers, LogicalKey};
pub use registry::{CommandDescriptor, CommandId, CommandRegistry};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pal::{PlatformKind, PrimaryModifier};

    #[test]
    fn primary_chords_format_per_platform_without_hardcoding_ctrl() {
        let palette = KeyChord::primary('k');
        assert_eq!(palette.format_for_platform(PlatformKind::MacOs), "⌘K");
        assert_eq!(palette.format_for_platform(PlatformKind::Windows), "Ctrl+K");
        assert_eq!(palette.format_for_platform(PlatformKind::Linux), "Ctrl+K");
        assert_eq!(palette.to_gpui_keystroke(PrimaryModifier::Cmd), "cmd-k");
        assert_eq!(palette.to_gpui_keystroke(PrimaryModifier::Ctrl), "ctrl-k");

        let cycle_theme = KeyChord::primary_shift('T');
        assert_eq!(cycle_theme, KeyChord::primary_shift('t'));
        assert_eq!(cycle_theme.format_for(PrimaryModifier::Cmd), "⇧⌘T");
        assert_eq!(
            cycle_theme.format_for(PrimaryModifier::Ctrl),
            "Ctrl+Shift+T"
        );
        assert_eq!(
            cycle_theme.to_gpui_keystroke(PrimaryModifier::Ctrl),
            "ctrl-shift-t"
        );
    }

    #[test]
    fn registry_supports_lookup_replacement_removal_and_cjk_search() {
        let mut registry = CommandRegistry::with_standard_commands();
        let initial_len = registry.len();
        assert!(initial_len >= 7);

        let palette_hits = registry.find_by_chord(KeyChord::primary('k'));
        assert_eq!(palette_hits.len(), 1);
        assert_eq!(palette_hits[0].id.as_str(), "norel.command_palette");

        let find_hits = registry.find_by_chord(KeyChord::primary('f'));
        assert_eq!(find_hits.len(), 1);
        assert_eq!(find_hits[0].id.as_str(), "norel.find");

        let cjk_hits = registry.search("命令面板");
        assert_eq!(cjk_hits.len(), 1);
        assert_eq!(cjk_hits[0].id.as_str(), "norel.command_palette");

        let preset_hits = registry.search("tonal preset");
        assert_eq!(preset_hits.len(), 1);
        assert_eq!(preset_hits[0].id.as_str(), "norel.switch_preset");

        let replaced = registry.register(
            CommandDescriptor::new("norel.find", "Find Text", "Navigation")
                .with_shortcut(KeyChord::primary('f')),
        );
        assert!(replaced.is_some());
        assert_eq!(registry.len(), initial_len);

        let removed = registry.unregister(&CommandId::new("norel.find"));
        assert!(removed.is_some());
        assert_eq!(registry.len(), initial_len - 1);
    }
}
