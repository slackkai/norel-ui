//! Preset-coherent keyboard shortcut badge (`NorelKbd`) formatting `norel_design::KeyChord`
//! into discrete platform-aware keycaps (`⌘` `K` on macOS vs `Ctrl` `K` on Windows/Linux).

use gpui_kit::{
    App, IntoElement, ParentElement as _, Refineable as _, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px, relative,
};
use norel_design::keymap::KeyChord;
use norel_design::pal::{PlatformKind, PrimaryModifier};
use norel_design::spec::{NorelScope, SurfaceLevel, SurfacePolicy};

use crate::theme_bridge::{
    active_backdrop_status, active_design_preset, color_with_alpha, norel_mono_font, rgba_to_hsla,
};

#[derive(Clone, Debug)]
enum KbdSource {
    Chord(KeyChord),
    Label(SharedString),
}

/// Platform- and preset-aware keycap badge for shortcuts, menus, toolbars, and command palettes.
#[derive(IntoElement)]
pub struct NorelKbd {
    source: KbdSource,
    platform: Option<PlatformKind>,
    compact: bool,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

impl NorelKbd {
    /// Creates a keycap badge from a logical [`KeyChord`].
    #[must_use]
    pub fn chord(chord: KeyChord) -> Self {
        Self {
            source: KbdSource::Chord(chord),
            platform: None,
            compact: false,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Creates a keycap badge from an explicit literal label (e.g. `"Esc"`, `"↑↓"`, `"Enter"`).
    #[must_use]
    pub fn label(label: impl Into<SharedString>) -> Self {
        Self {
            source: KbdSource::Label(label.into()),
            platform: None,
            compact: false,
            scope: None,
            style: StyleRefinement::default(),
        }
    }

    /// Overrides the display platform (defaults to `active_design_preset(cx).capabilities.platform`).
    #[must_use]
    pub fn platform(mut self, platform: PlatformKind) -> Self {
        self.platform = Some(platform);
        self
    }

    /// Enables compact keycap sizing for tight titlebars or command palette rows (default `false`).
    #[must_use]
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Applies an optional local [`NorelScope`] override for policy, radius, border, or accent.
    #[must_use]
    pub fn scope(mut self, scope: NorelScope) -> Self {
        self.scope = Some(scope);
        self
    }

    /// Splits a logical [`KeyChord`] into discrete keycap tokens for `platform`.
    ///
    /// Matches [`KeyChord::format_for_platform`] modifier order:
    /// - macOS (`Cmd`): `⌃`, `⌥`, `⇧`, `⌘`, then key label;
    /// - Windows / Linux / Android (`Ctrl`): `Ctrl`, `Meta`, `Alt`, `Shift`, then key label.
    #[must_use]
    pub fn split_chord_tokens(chord: KeyChord, platform: PlatformKind) -> Vec<String> {
        let primary = platform.primary_modifier();
        let key_label = chord.key.display_label();
        let mut tokens = Vec::with_capacity(5);

        match primary {
            PrimaryModifier::Cmd => {
                if chord.modifiers.secondary {
                    tokens.push("⌃".to_string());
                }
                if chord.modifiers.alt {
                    tokens.push("⌥".to_string());
                }
                if chord.modifiers.shift {
                    tokens.push("⇧".to_string());
                }
                if chord.modifiers.primary {
                    tokens.push(primary.symbol().to_string());
                }
                tokens.push(key_label);
            }
            PrimaryModifier::Ctrl => {
                if chord.modifiers.primary {
                    tokens.push(primary.label().to_string());
                }
                if chord.modifiers.secondary {
                    tokens.push("Meta".to_string());
                }
                if chord.modifiers.alt {
                    tokens.push("Alt".to_string());
                }
                if chord.modifiers.shift {
                    tokens.push("Shift".to_string());
                }
                tokens.push(key_label);
            }
        }

        tokens
    }
}

impl Styled for NorelKbd {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NorelKbd {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let style = &preset.style;
        let scope = self.scope.unwrap_or_default();
        let policy = scope.surface_policy.unwrap_or(style.surface_policy);
        let mono_font = norel_mono_font(cx);

        let tokens: Vec<SharedString> = match self.source {
            KbdSource::Chord(chord) => {
                let platform = self.platform.unwrap_or(preset.capabilities.platform);
                Self::split_chord_tokens(chord, platform)
                    .into_iter()
                    .map(SharedString::from)
                    .collect()
            }
            KbdSource::Label(label) => vec![label],
        };

        let bg_level = scope.surface_level.unwrap_or(match policy {
            SurfacePolicy::TonalElevation => SurfaceLevel::Highest,
            SurfacePolicy::Hairline | SurfacePolicy::TranslucentBackdrop => SurfaceLevel::Low,
        });
        let bg = rgba_to_hsla(style.colors.surfaces.at(bg_level));
        let fg = scope
            .accent_override
            .map(rgba_to_hsla)
            .unwrap_or_else(|| rgba_to_hsla(style.colors.on_surface_muted));

        let default_border = !matches!(policy, SurfacePolicy::TonalElevation);
        let show_border = scope.show_border.unwrap_or(default_border);
        let border_alpha = if active_backdrop_status(cx).0.is_translucent() {
            style.backdrop_alpha.border_alpha
        } else {
            1.0
        };
        let border_color = scope
            .accent_override
            .map(|accent| color_with_alpha(accent, 0.45 * border_alpha))
            .unwrap_or_else(|| color_with_alpha(style.colors.outline_variant, border_alpha));

        let max_radius = if self.compact { 4.0 } else { 6.0 };
        let radius = scope
            .radius_override
            .unwrap_or_else(|| style.radius.sm.min(max_radius));
        let font_px = if self.compact {
            (style.typography.caption_px - 0.5).max(10.0)
        } else {
            style.typography.caption_px
        };
        let (pad_x, pad_y, min_w, gap) = if self.compact {
            (4.0, 1.5, 18.0, 2.0)
        } else {
            (6.0, 2.5, 22.0, 3.0)
        };

        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .flex_shrink_0()
            .gap(px(gap));
        row.style().refine(&self.style);

        row.children(tokens.into_iter().map(move |token| {
            div()
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .min_w(px(min_w))
                .px(px(pad_x))
                .py(px(pad_y))
                .rounded(px(radius))
                .bg(bg)
                .text_color(fg)
                .font_family(mono_font.clone())
                .text_size(px(font_px))
                .line_height(relative(1.1))
                .whitespace_nowrap()
                .when(show_border, |this| {
                    this.border_1().border_color(border_color)
                })
                .child(token)
        }))
    }
}

#[cfg(test)]
mod tests {
    use norel_design::keymap::{KeyModifiers, LogicalKey};

    use super::*;

    #[test]
    fn split_chord_tokens_formats_macos_and_windows_conventions() {
        let palette = KeyChord::primary('k');
        assert_eq!(
            NorelKbd::split_chord_tokens(palette, PlatformKind::MacOs),
            vec!["⌘", "K"]
        );
        assert_eq!(
            NorelKbd::split_chord_tokens(palette, PlatformKind::Windows),
            vec!["Ctrl", "K"]
        );
        assert_eq!(
            NorelKbd::split_chord_tokens(palette, PlatformKind::Linux),
            vec!["Ctrl", "K"]
        );

        let preset = KeyChord::primary_shift('p');
        assert_eq!(
            NorelKbd::split_chord_tokens(preset, PlatformKind::MacOs),
            vec!["⇧", "⌘", "P"]
        );
        assert_eq!(
            NorelKbd::split_chord_tokens(preset, PlatformKind::Windows),
            vec!["Ctrl", "Shift", "P"]
        );
    }

    #[test]
    fn split_chord_tokens_matches_design_chord_formatting_for_all_modifiers() {
        let chord = KeyChord::new(
            KeyModifiers {
                primary: true,
                shift: true,
                alt: true,
                secondary: true,
            },
            LogicalKey::F(10),
        );

        let mac_tokens = NorelKbd::split_chord_tokens(chord, PlatformKind::MacOs);
        assert_eq!(mac_tokens, vec!["⌃", "⌥", "⇧", "⌘", "F10"]);
        assert_eq!(
            mac_tokens.join(""),
            chord.format_for_platform(PlatformKind::MacOs)
        );

        let win_tokens = NorelKbd::split_chord_tokens(chord, PlatformKind::Windows);
        assert_eq!(win_tokens, vec!["Ctrl", "Meta", "Alt", "Shift", "F10"]);
        assert_eq!(
            win_tokens.join("+"),
            chord.format_for_platform(PlatformKind::Windows)
        );

        let esc = KeyChord::plain(LogicalKey::Escape);
        assert_eq!(
            NorelKbd::split_chord_tokens(esc, PlatformKind::Windows),
            vec!["Esc"]
        );
        assert_eq!(
            NorelKbd::split_chord_tokens(esc, PlatformKind::MacOs),
            vec!["Esc"]
        );
    }

    #[test]
    fn kbd_builders_preserve_configuration() {
        let kbd = NorelKbd::chord(KeyChord::primary('k'))
            .platform(PlatformKind::MacOs)
            .compact(true)
            .scope(NorelScope::new().with_border(true));
        assert_eq!(kbd.platform, Some(PlatformKind::MacOs));
        assert!(kbd.compact);
        assert_eq!(kbd.scope.and_then(|s| s.show_border), Some(true));

        let literal = NorelKbd::label("Enter");
        assert!(!literal.compact);
        assert!(matches!(literal.source, KbdSource::Label(ref s) if s.as_ref() == "Enter"));
    }
}
