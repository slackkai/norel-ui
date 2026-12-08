//! Fluent, order-independent [`DesignPresetBuilder`] for composing custom brand design
//! languages on top of any of the 8 built-in [`PresetId`] foundations.

use std::fmt;

use crate::color::{ColorParseError, RgbaColor};
use crate::pal::{BackdropCapability, PlatformCapabilities};
use crate::preset::{ContrastReport, DesignConfig, DesignPreset, PresetId, SeedColor};
use crate::spec::backdrop_alpha::specular_rim_for_card_style;
use crate::spec::{
    BorderStyle, ButtonStyle, CardStyle, ColorRoles, DataPalette, Density, FeedbackSpec,
    InputStyle, InteractionSignature, MotionSpec, NavStyle, RadiusTokens, ShadowElevation,
    ShellLayoutKind, SwitchStyle, ThemeMode,
};

type ColorOverrideFn = Box<dyn Fn(&mut ColorRoles)>;

macro_rules! builder_opt_setter {
    ($(#[$meta:meta])* $fn_name:ident, $field:ident: $ty:ty) => {
        $(#[$meta])*
        #[must_use]
        pub fn $fn_name(mut self, value: $ty) -> Self {
            self.$field = Some(value);
            self
        }
    };
}

/// Fluent builder for creating customized or brand-new [`DesignPreset`] instances.
///
/// Resolution is **order-independent**: calling `.mode(...)`, `.seed(...)`, `.card_style(...)`,
/// and `.colors_override(...)` in any order always resolves the base HCT palette first, then
/// applies explicit style/motion/feedback axes, and finally applies `data_palette` and
/// `colors_override` hooks.
pub struct DesignPresetBuilder {
    config: DesignConfig,
    caps: PlatformCapabilities,
    custom_name: Option<String>,
    custom_slug: Option<String>,
    shell_layout: Option<ShellLayoutKind>,
    nav_style: Option<NavStyle>,
    card_style: Option<CardStyle>,
    button_style: Option<ButtonStyle>,
    input_style: Option<InputStyle>,
    switch_style: Option<SwitchStyle>,
    interaction_signature: Option<InteractionSignature>,
    border_style: Option<BorderStyle>,
    card_shadow: Option<ShadowElevation>,
    overlay_shadow: Option<ShadowElevation>,
    radii: Option<RadiusTokens>,
    use_serif_headings: Option<bool>,
    use_mono_ui: Option<bool>,
    motion: Option<MotionSpec>,
    feedback: Option<FeedbackSpec>,
    data_palette: Option<DataPalette>,
    color_overrides: Vec<ColorOverrideFn>,
}

impl fmt::Debug for DesignPresetBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DesignPresetBuilder")
            .field("config", &self.config)
            .field("custom_name", &self.custom_name)
            .field("custom_slug", &self.custom_slug)
            .field("card_style", &self.card_style)
            .field("button_style", &self.button_style)
            .field("border_style", &self.border_style)
            .field("color_overrides_len", &self.color_overrides.len())
            .finish()
    }
}

impl DesignPresetBuilder {
    /// Starts a builder from an explicit base [`PresetId`], [`DesignConfig`], and [`PlatformCapabilities`].
    #[must_use]
    pub fn from_preset(
        base: PresetId,
        mut config: DesignConfig,
        caps: PlatformCapabilities,
    ) -> Self {
        config.preset = base;
        Self {
            config,
            caps,
            custom_name: None,
            custom_slug: None,
            shell_layout: None,
            nav_style: None,
            card_style: None,
            button_style: None,
            input_style: None,
            switch_style: None,
            interaction_signature: None,
            border_style: None,
            card_shadow: None,
            overlay_shadow: None,
            radii: None,
            use_serif_headings: None,
            use_mono_ui: None,
            motion: None,
            feedback: None,
            data_palette: None,
            color_overrides: Vec::new(),
        }
    }

    /// Starts a builder from the canonical defaults of `base` and baseline host capabilities.
    #[must_use]
    pub fn from_base(base: PresetId) -> Self {
        Self::from_preset(
            base,
            DesignConfig::for_preset(base),
            PlatformCapabilities::detect_baseline(),
        )
    }

    /// Starts a named custom design language builder anchored on `config` and `caps`.
    #[must_use]
    pub fn new(name: impl Into<String>, config: DesignConfig, caps: PlatformCapabilities) -> Self {
        Self::from_preset(config.preset, config, caps).name(name)
    }

    /// Sets the custom display name for the built preset.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.custom_name = Some(name.into());
        self
    }

    /// Sets an explicit custom slug (otherwise derived from `name` or base `PresetId`).
    #[must_use]
    pub fn slug(mut self, slug: impl Into<String>) -> Self {
        self.custom_slug = Some(slug.into());
        self
    }

    builder_opt_setter!(/// Overrides the top-level shell layout topology.
        shell_layout, shell_layout: ShellLayoutKind);
    builder_opt_setter!(/// Overrides the navigation chrome presentation.
        nav_style, nav_style: NavStyle);
    builder_opt_setter!(/// Overrides the card container paradigm (syncs `border_style` & rim unless overridden).
        card_style, card_style: CardStyle);
    builder_opt_setter!(/// Overrides the action button paradigm.
        button_style, button_style: ButtonStyle);
    builder_opt_setter!(/// Overrides the single-line input & picker frame paradigm.
        input_style, input_style: InputStyle);
    builder_opt_setter!(/// Overrides the toggle switch paradigm.
        switch_style, switch_style: SwitchStyle);
    builder_opt_setter!(/// Overrides the primary interaction feedback signature.
        interaction_signature, interaction_signature: InteractionSignature);
    builder_opt_setter!(/// Overrides the structural container border paradigm.
        border_style, border_style: BorderStyle);
    builder_opt_setter!(/// Overrides card drop-shadow elevation.
        card_shadow, card_shadow: ShadowElevation);
    builder_opt_setter!(/// Overrides floating overlay drop-shadow elevation.
        overlay_shadow, overlay_shadow: ShadowElevation);
    builder_opt_setter!(/// Overrides the full corner radius scale.
        radii, radii: RadiusTokens);
    builder_opt_setter!(/// Enables or disables serif display/page headings.
        typography_serif, use_serif_headings: bool);
    builder_opt_setter!(/// Enables or disables monospace UI typography.
        mono_ui, use_mono_ui: bool);
    builder_opt_setter!(/// Replaces the full motion & spring specification.
        motion, motion: MotionSpec);
    builder_opt_setter!(/// Replaces the full hover/press/focus/ripple feedback specification.
        feedback, feedback: FeedbackSpec);
    builder_opt_setter!(/// Replaces the HCT 8-series data-visualization palette.
        data_palette, data_palette: DataPalette);

    /// Sets the HCT seed color (`SeedColor::*` or `SeedColor::Custom`).
    #[must_use]
    pub fn seed(mut self, seed: SeedColor) -> Self {
        self.config.seed = seed;
        self
    }

    /// Sets a custom hex seed color (`#RRGGBB` / `RRGGBB`), keeping the current seed on invalid input.
    #[must_use]
    pub fn custom_seed_hex(mut self, hex: &str) -> Self {
        if let Ok(color) = RgbaColor::from_hex_str(hex) {
            self.config.seed = SeedColor::Custom(color);
        }
        self
    }

    /// Parses and sets a custom hex seed color, returning [`ColorParseError`] on malformed input.
    pub fn try_custom_seed_hex(mut self, hex: &str) -> Result<Self, ColorParseError> {
        let color = RgbaColor::from_hex_str(hex)?;
        self.config.seed = SeedColor::Custom(color);
        Ok(self)
    }

    /// Sets the appearance mode (`Light`, `Dark`, or `Oled`).
    #[must_use]
    pub fn mode(mut self, mode: ThemeMode) -> Self {
        self.config.mode = mode;
        self
    }

    /// Sets the explicit density override (`Compact`, `Standard`, or `Comfortable`).
    #[must_use]
    pub fn density(mut self, density: Density) -> Self {
        self.config.density = Some(density);
        self
    }

    /// Sets the requested compositor window backdrop capability.
    #[must_use]
    pub fn backdrop(mut self, backdrop: BackdropCapability) -> Self {
        self.config.requested_backdrop = backdrop;
        self
    }

    /// Registers a reusable color-role post-processing hook applied after HCT base resolution.
    #[must_use]
    pub fn colors_override(mut self, override_fn: impl Fn(&mut ColorRoles) + 'static) -> Self {
        self.color_overrides.push(Box::new(override_fn));
        self
    }

    /// Evaluates WCAG 2.1 text, semantic, and data-palette contrast without consuming `self`.
    #[must_use]
    pub fn validate_contrast(&self) -> ContrastReport {
        let preview = self.resolve_preview();
        ContrastReport::evaluate(&preview.style)
    }

    /// Resolves and builds the final internally consistent [`DesignPreset`].
    #[must_use]
    pub fn build(self) -> DesignPreset {
        self.resolve_preview()
    }

    fn resolve_preview(&self) -> DesignPreset {
        let mut preset = DesignPreset::resolve(self.config.clone(), self.caps);
        self.apply_style_overrides(&mut preset);
        self.apply_behavior_and_color_overrides(&mut preset);
        preset.custom_name = self.custom_name.clone();
        preset.custom_slug = match (&self.custom_slug, &self.custom_name) {
            (Some(slug), _) => Some(slug.clone()),
            (None, Some(name)) => {
                let derived = slugify(name);
                if derived.is_empty() {
                    None
                } else {
                    Some(derived)
                }
            }
            (None, None) => None,
        };
        preset
    }

    fn apply_style_overrides(&self, preset: &mut DesignPreset) {
        if let Some(layout) = self.shell_layout {
            preset.style.shell_layout = layout;
        }
        if let Some(nav) = self.nav_style {
            preset.interaction.nav_style = nav;
        }
        if let Some(card) = self.card_style {
            preset.style.card_style = card;
            if self.border_style.is_none() {
                let synced = BorderStyle::for_card_style(card);
                preset.style.border_style = synced;
                preset.style.show_card_border = !matches!(synced, BorderStyle::None);
            }
            let (rim_color, rim_alpha) = specular_rim_for_card_style(
                card,
                preset.style.mode,
                preset.style.resolved_backdrop.is_translucent(),
            );
            preset.style.specular_rim_color = rim_color;
            preset.style.specular_rim_alpha = rim_alpha;
        }
        if let Some(border) = self.border_style {
            preset.style.border_style = border;
            preset.style.show_card_border = !matches!(border, BorderStyle::None);
        }
        if let Some(button) = self.button_style {
            preset.style.button_style = button;
            if self.radii.is_none() {
                preset.style.radius.button = button.canonical_radius_px();
            }
        }
        if let Some(input) = self.input_style {
            preset.style.input_style = input;
        }
        if let Some(switch) = self.switch_style {
            preset.style.switch_style = switch;
        }
        if let Some(shadow) = self.card_shadow {
            preset.style.card_shadow = shadow;
        }
        if let Some(shadow) = self.overlay_shadow {
            preset.style.overlay_shadow = shadow;
        }
        if let Some(radii) = self.radii {
            preset.style.radius = radii;
        }
        if let Some(serif) = self.use_serif_headings {
            preset.style.use_serif_headings = serif;
        }
        if let Some(mono) = self.use_mono_ui {
            preset.style.use_mono_ui = mono;
        }
    }

    fn apply_behavior_and_color_overrides(&self, preset: &mut DesignPreset) {
        if let Some(motion) = self.motion {
            preset.motion = motion;
        }
        if let Some(feedback) = self.feedback {
            preset.feedback = feedback;
        } else if let Some(sig) = self.interaction_signature {
            preset.feedback.signature = sig;
            preset.feedback.ripple_enabled = matches!(sig, InteractionSignature::ElasticRipple);
            preset.feedback.spotlight_alpha =
                if matches!(sig, InteractionSignature::SpecularSpotlight) {
                    if preset.style.mode.is_dark() {
                        0.18
                    } else {
                        0.24
                    }
                } else {
                    0.0
                };
        }
        if let Some(data) = self.data_palette {
            preset.style.colors.data = data;
        }
        for override_fn in &self.color_overrides {
            override_fn(&mut preset.style.colors);
        }
    }
}

fn slugify(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_dash = true;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}
