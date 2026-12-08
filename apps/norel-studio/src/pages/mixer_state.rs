//! Live Custom Theme Mixer and nested `NorelScope` split state for `Foundations / Styles & Materials`.

use norel_design::{
    ButtonStyle, CardStyle, DesignConfig, DesignPreset, DesignPresetBuilder, InteractionSignature,
    PlatformCapabilities, PresetId, ThemeMode,
};

/// Interactive state backing the Slice 3 Live Custom Theme Mixer and Nested `NorelScope` split.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomMixerState {
    pub base_preset: PresetId,
    pub card_style: CardStyle,
    pub button_style: ButtonStyle,
    pub interaction_signature: InteractionSignature,
    pub serif_headings: bool,
    pub mode: ThemeMode,
    pub active_custom_applied: bool,
    pub nested_tactile_switch: bool,
    pub nested_paper_switch: bool,
}

impl Default for CustomMixerState {
    fn default() -> Self {
        Self {
            base_preset: PresetId::Tactile,
            card_style: CardStyle::BeveledChassis,
            button_style: ButtonStyle::HardOffsetBlock,
            interaction_signature: InteractionSignature::PhysicalDetent,
            serif_headings: true,
            mode: ThemeMode::Dark,
            active_custom_applied: false,
            nested_tactile_switch: true,
            nested_paper_switch: true,
        }
    }
}

impl CustomMixerState {
    /// Human-readable custom display title for the active mixer recipe.
    #[must_use]
    pub fn display_title(&self) -> String {
        format!("Custom {}", self.base_preset.label())
    }

    /// Composes a live custom [`DesignPreset`] from the current mixer axes using [`DesignPresetBuilder`].
    #[must_use]
    pub fn build_preset(&self, caps: PlatformCapabilities) -> DesignPreset {
        let mut config = DesignConfig::for_preset(self.base_preset);
        config.mode = self.mode;

        DesignPresetBuilder::from_preset(self.base_preset, config, caps)
            .name(self.display_title())
            .card_style(self.card_style)
            .button_style(self.button_style)
            .interaction_signature(self.interaction_signature)
            .typography_serif(self.serif_headings)
            .mode(self.mode)
            .build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_mixer_builds_custom_preset_passing_full_contrast_audit() {
        let caps = PlatformCapabilities::detect_baseline();
        let mixer = CustomMixerState::default();
        let preset = mixer.build_preset(caps);

        assert!(preset.is_custom());
        assert_eq!(preset.id, PresetId::Tactile);
        assert_eq!(preset.display_name(), "Custom Tactile");
        assert_eq!(preset.style.card_style, CardStyle::BeveledChassis);
        assert_eq!(preset.style.button_style, ButtonStyle::HardOffsetBlock);
        assert_eq!(
            preset.feedback.signature,
            InteractionSignature::PhysicalDetent
        );
        assert!(preset.style.use_serif_headings);
        assert_eq!(preset.style.mode, ThemeMode::Dark);

        let report = preset.validate_contrast();
        assert!(
            report.is_all_pass(),
            "expected all contrast gates to pass, got issues: {:?}",
            report.issues
        );
    }

    #[test]
    fn cross_mixed_presets_across_modes_pass_contrast_audit() {
        let caps = PlatformCapabilities::detect_baseline();
        assert_eq!(PresetId::ALL.len(), 8);
        let mut combos = 0usize;
        for base in PresetId::ALL {
            for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
                let mixer = CustomMixerState {
                    base_preset: base,
                    card_style: CardStyle::HardOffsetCard,
                    button_style: ButtonStyle::TonalPill,
                    interaction_signature: InteractionSignature::ElasticRipple,
                    serif_headings: true,
                    mode,
                    ..CustomMixerState::default()
                };
                let preset = mixer.build_preset(caps);
                let report = preset.validate_contrast();
                assert!(
                    report.is_all_pass(),
                    "failed contrast for {base:?} / {mode:?}: {:?}",
                    report.issues
                );
                combos += 1;
            }
        }
        assert_eq!(combos, 24);
    }

    #[test]
    fn terminal_and_ceramic_mixer_presets_preserve_language_identity() {
        use norel_design::{ShadowElevation, ShellLayoutKind};

        let caps = PlatformCapabilities::detect_baseline();
        for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
            let terminal = CustomMixerState {
                base_preset: PresetId::Terminal,
                card_style: CardStyle::HairlineBox,
                button_style: ButtonStyle::SharpOutlined,
                interaction_signature: InteractionSignature::MechanicalCrisp,
                serif_headings: false,
                mode,
                ..CustomMixerState::default()
            }
            .build_preset(caps);
            assert_eq!(terminal.display_name(), "Custom Terminal");
            assert!(terminal.style.use_mono_ui);
            assert!(terminal.validate_contrast().is_all_pass());

            let ceramic = CustomMixerState {
                base_preset: PresetId::Ceramic,
                card_style: CardStyle::BorderlessTonal,
                button_style: ButtonStyle::RaisedKeycap,
                interaction_signature: InteractionSignature::PhysicalDetent,
                serif_headings: false,
                mode,
                ..CustomMixerState::default()
            }
            .build_preset(caps);
            assert_eq!(ceramic.display_name(), "Custom Ceramic");
            assert_eq!(ceramic.style.shell_layout, ShellLayoutKind::FloatingIsland);
            assert_eq!(ceramic.style.card_shadow, ShadowElevation::SoftSculpted);
            assert_eq!(ceramic.style.overlay_shadow, ShadowElevation::SoftSculpted);
            assert!(ceramic.validate_contrast().is_all_pass());
        }
    }
}
