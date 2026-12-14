//! Bridge from zero-UI `norel_design::keymap` logical chords and [`CommandRegistry`]
//! into panic-free GPUI keybindings via [`KeyBinding::load`].

use std::rc::Rc;

use gpui_kit::{Action, App, KeyBinding, KeyBindingContextPredicate, OperatingSystem};
use norel_design::keymap::{CommandId, CommandRegistry, KeyChord};
use norel_design::pal::PrimaryModifier;

gpui_kit::actions!(
    norel_ui,
    [
        OpenCommandPalette,
        FocusSearch,
        CloseActivePane,
        CyclePreset,
        CycleThemeMode,
        ToggleInspector,
        ToggleSidebar,
        ResetPresetDefaults,
    ]
);

/// Converts a logical [`KeyChord`] into a GPUI keystroke specification using `primary`
/// (`"cmd-k"` on macOS, `"ctrl-k"` on Windows/Linux).
#[must_use]
pub fn chord_to_gpui_spec(chord: KeyChord, primary: PrimaryModifier) -> String {
    chord.to_gpui_keystroke(primary)
}

/// Maps GPUI's runtime [`OperatingSystem`] to the matching Norel [`PrimaryModifier`].
#[must_use]
const fn primary_modifier_for_os(os: OperatingSystem) -> PrimaryModifier {
    match os {
        OperatingSystem::Mac => PrimaryModifier::Cmd,
        OperatingSystem::Windows
        | OperatingSystem::Linux
        | OperatingSystem::FreeBsd
        | OperatingSystem::Ios
        | OperatingSystem::Android
        | OperatingSystem::Unknown => PrimaryModifier::Ctrl,
    }
}

/// Parses an optional GPUI keybinding context predicate safely without panicking.
fn parse_context_predicate(
    context: Option<&str>,
) -> Result<Option<Rc<KeyBindingContextPredicate>>, String> {
    match context {
        Some(raw) => KeyBindingContextPredicate::parse(raw)
            .map(|predicate| Some(Rc::new(predicate)))
            .map_err(|err| format!("invalid keybinding context `{raw}`: {err}")),
        None => Ok(None),
    }
}

/// Builds a GPUI [`KeyBinding`] via [`KeyBinding::load`] (zero panics, parses optional
/// context predicate safely).
///
/// # Errors
/// Returns an error description if `context` is not a valid predicate or if the
/// formatted keystroke cannot be parsed by GPUI.
pub fn build_key_binding(
    chord: KeyChord,
    action: Box<dyn Action>,
    context: Option<&str>,
    cx: &App,
) -> Result<KeyBinding, String> {
    let predicate = parse_context_predicate(context)?;
    let primary = primary_modifier_for_os(cx.platform_info().os);
    let spec = chord_to_gpui_spec(chord, primary);
    KeyBinding::load(&spec, action, predicate, false, None, cx)
        .map_err(|err| format!("invalid GPUI keystroke `{spec}`: {err}"))
}

/// Binds `(CommandId, Box<dyn Action>)` entries whose shortcuts exist in `registry` via
/// `cx.bind_keys`, honoring per-command [`CommandDescriptor::when`] scopes (falling back to
/// `context`). Returns `(bound_count, errors)` so callers can surface invalid specs explicitly.
pub fn bind_registry_actions_checked(
    registry: &CommandRegistry,
    bindings: Vec<(CommandId, Box<dyn Action>)>,
    context: Option<&str>,
    cx: &mut App,
) -> (usize, Vec<String>) {
    let mut loaded = Vec::with_capacity(bindings.len());
    let mut errors = Vec::new();
    for (command_id, action) in bindings {
        let Some(descriptor) = registry.get(&command_id) else {
            continue;
        };
        let Some(chord) = descriptor.shortcut else {
            continue;
        };
        let effective_context = descriptor.when.as_deref().or(context);
        match build_key_binding(chord, action, effective_context, cx) {
            Ok(binding) => loaded.push(binding),
            Err(err) => errors.push(format!("{command_id}: {err}")),
        }
    }

    let count = loaded.len();
    if count > 0 {
        cx.bind_keys(loaded);
    }
    (count, errors)
}

/// Binds `(CommandId, Box<dyn Action>)` entries whose shortcuts exist in `registry` via
/// `cx.bind_keys`, honoring per-command [`CommandDescriptor::when`] scopes (falling back to
/// `context`). Returns the number of bindings registered.
pub fn bind_registry_actions(
    registry: &CommandRegistry,
    bindings: Vec<(CommandId, Box<dyn Action>)>,
    context: Option<&str>,
    cx: &mut App,
) -> usize {
    bind_registry_actions_checked(registry, bindings, context, cx).0
}

fn standard_norel_action_bindings() -> Vec<(CommandId, Box<dyn Action>)> {
    vec![
        (
            CommandId::new("norel.command_palette"),
            Box::new(OpenCommandPalette),
        ),
        (CommandId::new("norel.find"), Box::new(FocusSearch)),
        (
            CommandId::new("norel.close_pane"),
            Box::new(CloseActivePane),
        ),
        (CommandId::new("norel.switch_preset"), Box::new(CyclePreset)),
        (
            CommandId::new("norel.cycle_theme"),
            Box::new(CycleThemeMode),
        ),
        (
            CommandId::new("norel.toggle_inspector"),
            Box::new(ToggleInspector),
        ),
        (
            CommandId::new("norel.toggle_sidebar"),
            Box::new(ToggleSidebar),
        ),
        (
            CommandId::new("norel.reset_defaults"),
            Box::new(ResetPresetDefaults),
        ),
    ]
}

/// Binds Norel's standard suite actions (`OpenCommandPalette` -> `Primary+K`, `FocusSearch`,
/// `CloseActivePane`, `CyclePreset`, `CycleThemeMode`, `ToggleInspector`, `ToggleSidebar`,
/// and `ResetPresetDefaults` when bound) from `registry` globally (`context: None`).
pub fn bind_standard_norel_keys(registry: &CommandRegistry, cx: &mut App) -> usize {
    bind_registry_actions(registry, standard_norel_action_bindings(), None, cx)
}

#[cfg(test)]
mod tests {
    use gpui_kit::Keystroke;
    use norel_design::keymap::{KeyModifiers, LogicalKey};

    use super::*;

    #[test]
    fn chord_to_gpui_spec_maps_primary_and_special_keys_across_platforms() {
        let palette = KeyChord::primary('k');
        assert_eq!(chord_to_gpui_spec(palette, PrimaryModifier::Cmd), "cmd-k");
        assert_eq!(chord_to_gpui_spec(palette, PrimaryModifier::Ctrl), "ctrl-k");

        let preset = KeyChord::primary_shift('P');
        assert_eq!(
            chord_to_gpui_spec(preset, PrimaryModifier::Cmd),
            "cmd-shift-p"
        );
        assert_eq!(
            chord_to_gpui_spec(preset, PrimaryModifier::Ctrl),
            "ctrl-shift-p"
        );

        let complex = KeyChord::new(
            KeyModifiers {
                primary: true,
                secondary: true,
                alt: true,
                shift: false,
            },
            LogicalKey::F(5),
        );
        assert_eq!(
            chord_to_gpui_spec(complex, PrimaryModifier::Cmd),
            "cmd-ctrl-alt-f5"
        );
        assert_eq!(
            chord_to_gpui_spec(complex, PrimaryModifier::Ctrl),
            "ctrl-cmd-alt-f5"
        );

        let escape = KeyChord::plain(LogicalKey::Escape);
        assert_eq!(chord_to_gpui_spec(escape, PrimaryModifier::Ctrl), "escape");
    }

    #[test]
    fn standard_registry_shortcuts_parse_cleanly_as_gpui_keystrokes() {
        let registry = CommandRegistry::with_standard_commands();
        let bindings = standard_norel_action_bindings();
        let mut bound_count = 0usize;

        for (id, _action) in &bindings {
            let descriptor = registry.get(id);
            assert!(
                descriptor.is_some(),
                "standard command `{id}` should exist in CommandRegistry"
            );
            if let Some(chord) = descriptor.and_then(|cmd| cmd.shortcut) {
                bound_count += 1;
                for (primary, os) in [
                    (PrimaryModifier::Cmd, OperatingSystem::Mac),
                    (PrimaryModifier::Ctrl, OperatingSystem::Windows),
                ] {
                    let spec = chord_to_gpui_spec(chord, primary);
                    assert!(
                        Keystroke::parse_with_os(&spec, os).is_ok(),
                        "GPUI must parse generated spec `{spec}` for `{id}`"
                    );
                }
            }
        }

        assert!(bound_count >= 7);
    }

    #[test]
    fn context_predicate_parser_handles_valid_and_invalid_inputs_without_panicking() {
        assert!(parse_context_predicate(None).is_ok());
        assert!(parse_context_predicate(Some("NorelStudio")).is_ok());
        assert!(parse_context_predicate(Some("NorelStudio && !Input")).is_ok());
        assert!(parse_context_predicate(Some("mode == !invalid")).is_err());
        assert!(parse_context_predicate(Some("")).is_err());
    }

    #[test]
    fn operating_system_maps_to_expected_primary_modifier() {
        assert_eq!(
            primary_modifier_for_os(OperatingSystem::Mac),
            PrimaryModifier::Cmd
        );
        assert_eq!(
            primary_modifier_for_os(OperatingSystem::Windows),
            PrimaryModifier::Ctrl
        );
        assert_eq!(
            primary_modifier_for_os(OperatingSystem::Linux),
            PrimaryModifier::Ctrl
        );
        assert_eq!(
            primary_modifier_for_os(OperatingSystem::Android),
            PrimaryModifier::Ctrl
        );
    }
}
