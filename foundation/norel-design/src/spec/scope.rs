//! Composable subtree-level [`NorelScope`] overrides for Norel-owned containers and controls.

use serde::{Deserialize, Serialize};

use crate::color::RgbaColor;
use crate::pal::BackdropCapability;
use crate::preset::DesignPreset;
use crate::spec::backdrop_alpha::{BackdropSurfaceAlpha, specular_rim_for_card_style};
use crate::spec::behavior::NavStyle;
use crate::spec::differentiation::{
    BorderStyle, ButtonStyle, CardStyle, InputStyle, InteractionSignature, SwitchStyle,
};
use crate::spec::style::{
    ColorRoles, Density, ShadowElevation, SurfaceLevel, SurfacePolicy, ThemeMode,
};

macro_rules! set_if {
    ($($opt:expr => $dst:expr;)+) => { $(if let Some(v) = $opt { $dst = v; })+ };
}

macro_rules! impl_scope_ops {
    ($($field:ident),+ $(,)?) => {
        /// Creates an empty scope that inherits everything from the global [`DesignPreset`].
        #[must_use]
        pub const fn new() -> Self { Self { $($field: None),+ } }

        /// Merges child scope `self` over `parent`, letting `self`'s explicit axes win.
        #[must_use]
        pub const fn merge(&self, parent: &Self) -> Self {
            Self { $($field: if let Some(v) = self.$field { Some(v) } else { parent.$field }),+ }
        }

        /// Returns `true` when no local overrides are configured.
        #[must_use]
        pub const fn is_empty(&self) -> bool { $(self.$field.is_none())&&+ }
    };
}

macro_rules! scope_setters {
    ($($(#[$m:meta])* $f:ident => $k:ident: $t:ty;)*) => {
        $($(#[$m])* #[must_use] pub const fn $f(mut self, value: $t) -> Self { self.$k = Some(value); self })*
    };
}

/// Explicit local scope overrides for Norel-owned containers and controls
/// (e.g. `NorelSurface`, `NorelButton`, `NorelNavRail`, `NorelScopeBox`).
///
/// Honors the 4-tier override priority:
/// `Global DesignPreset -> Local NorelScope -> Component Defaults -> Instance Styled`.
/// Upstream `gpui-component` controls remain driven by global `Theme` plus instance overrides.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NorelScope {
    /// Override surface separation policy for this subtree.
    pub surface_policy: Option<SurfacePolicy>,
    /// Override surface elevation rung for this container.
    pub surface_level: Option<SurfaceLevel>,
    /// Override local control density.
    pub density: Option<Density>,
    /// Override corner radius in logical pixels.
    pub radius_override: Option<f32>,
    /// Override whether a structural card border is painted.
    pub show_border: Option<bool>,
    /// Override primary accent tint locally.
    pub accent_override: Option<RgbaColor>,
    /// Override click-origin ink ripple feedback locally.
    pub ripple_enabled: Option<bool>,
    /// Override elastic M3 switch thumb morphing locally.
    pub elastic_switch_thumb: Option<bool>,
    /// Override card container geometry/style locally.
    pub card_style: Option<CardStyle>,
    /// Override `NorelSwitch` geometry/motion paradigm locally.
    pub switch_style: Option<SwitchStyle>,
    /// Override primary interaction feedback signature locally.
    pub interaction_signature: Option<InteractionSignature>,
    /// Override `NorelButton` geometry/surface paradigm locally.
    pub button_style: Option<ButtonStyle>,
    /// Override `NorelInputFrame` / picker frame paradigm locally.
    pub input_style: Option<InputStyle>,
    /// Override navigation shell presentation locally.
    pub nav_style: Option<NavStyle>,
    /// Override structural container border paradigm locally.
    pub border_style: Option<BorderStyle>,
    /// Override card drop-shadow elevation locally.
    pub card_shadow: Option<ShadowElevation>,
    /// Override floating overlay shadow elevation locally.
    pub overlay_shadow: Option<ShadowElevation>,
    /// Override serif page/section headings locally.
    pub use_serif_headings: Option<bool>,
    /// Override monospace UI typography locally.
    pub use_mono_ui: Option<bool>,
    /// Override appearance mode polarity locally (`Light`, `Dark`, or `Oled`).
    pub mode_override: Option<ThemeMode>,
    /// Override the full semantic color role & data/named palette locally.
    pub colors: Option<ColorRoles>,
}

impl NorelScope {
    impl_scope_ops!(
        surface_policy,
        surface_level,
        density,
        radius_override,
        show_border,
        accent_override,
        ripple_enabled,
        elastic_switch_thumb,
        card_style,
        switch_style,
        interaction_signature,
        button_style,
        input_style,
        nav_style,
        border_style,
        card_shadow,
        overlay_shadow,
        use_serif_headings,
        use_mono_ui,
        mode_override,
        colors,
    );

    /// Captures all 18 semantic & palette axes of `preset` into a composable subtree scope.
    ///
    /// Deliberately leaves `radius_override`, `surface_level`, and `accent_override` as `None`
    /// so nested cards, buttons, inputs, and switches retain their own natural geometry and rungs.
    #[must_use]
    pub const fn from_preset(preset: &DesignPreset) -> Self {
        let (s, f) = (&preset.style, &preset.feedback);
        Self {
            surface_policy: Some(s.surface_policy),
            surface_level: None,
            density: Some(s.density),
            radius_override: None,
            show_border: Some(s.show_card_border),
            accent_override: None,
            ripple_enabled: Some(f.ripple_enabled),
            elastic_switch_thumb: Some(f.elastic_switch_thumb),
            card_style: Some(s.card_style),
            switch_style: Some(s.switch_style),
            interaction_signature: Some(f.signature),
            button_style: Some(s.button_style),
            input_style: Some(s.input_style),
            nav_style: Some(preset.interaction.nav_style),
            border_style: Some(s.border_style),
            card_shadow: Some(s.card_shadow),
            overlay_shadow: Some(s.overlay_shadow),
            use_serif_headings: Some(s.use_serif_headings),
            use_mono_ui: Some(s.use_mono_ui),
            mode_override: Some(s.mode),
            colors: Some(s.colors),
        }
    }

    /// Projects this scope onto `base`, returning a locally effective [`DesignPreset`] copy.
    ///
    /// When `mode_override` or `colors` diverges from `base`, `backdrop_alpha` is forced to
    /// [`BackdropSurfaceAlpha::OPAQUE`] and `specular_rim_alpha` is re-synced so cross-mode
    /// nested panels (e.g. Dark Tactile inside Light Paper) remain crisp and legible.
    #[must_use]
    pub fn apply_to_preset(&self, base: &DesignPreset) -> DesignPreset {
        let mut out = base.clone();
        if self.is_empty() {
            return out;
        }
        let mode_diverges = self.mode_override.is_some_and(|m| m != base.style.mode);
        let colors_diverge = self.colors.is_some_and(|c| c != base.style.colors);

        if let Some(mode) = self.mode_override {
            out.style.mode = mode;
            out.config.mode = mode;
            if self.colors.is_none() && mode_diverges {
                out.style.colors = DesignPreset::resolve(out.config.clone(), base.capabilities)
                    .style
                    .colors;
            }
        }
        if let Some(density) = self.density {
            out.style.density = density;
            out.config.density = Some(density);
        }
        if let Some(card) = self.card_style {
            out.style.card_style = card;
            if self.border_style.is_none() {
                out.style.border_style = BorderStyle::for_card_style(card);
            }
            if self.show_border.is_none() {
                out.style.show_card_border = !matches!(card, CardStyle::BorderlessTonal);
            }
        }
        set_if! {
            self.colors => out.style.colors;
            self.surface_policy => out.style.surface_policy;
            self.button_style => out.style.button_style;
            self.input_style => out.style.input_style;
            self.switch_style => out.style.switch_style;
            self.nav_style => out.interaction.nav_style;
            self.border_style => out.style.border_style;
            self.card_shadow => out.style.card_shadow;
            self.overlay_shadow => out.style.overlay_shadow;
            self.use_serif_headings => out.style.use_serif_headings;
            self.use_mono_ui => out.style.use_mono_ui;
            self.show_border => out.style.show_card_border;
        }
        if let Some(sig) = self.interaction_signature {
            out.feedback.signature = sig;
            if self.ripple_enabled.is_none() {
                out.feedback.ripple_enabled = matches!(sig, InteractionSignature::ElasticRipple);
            }
            out.feedback.spotlight_alpha = if matches!(sig, InteractionSignature::SpecularSpotlight)
            {
                if out.style.mode.is_dark() { 0.18 } else { 0.24 }
            } else {
                0.0
            };
        }
        set_if! {
            self.ripple_enabled => out.feedback.ripple_enabled;
            self.elastic_switch_thumb => out.feedback.elastic_switch_thumb;
        }
        if mode_diverges || colors_diverge {
            out.style.resolved_backdrop = BackdropCapability::Opaque;
            out.style.backdrop_alpha = BackdropSurfaceAlpha::OPAQUE;
        }
        if mode_diverges || colors_diverge || self.card_style.is_some() {
            let (rim_color, rim_alpha) = specular_rim_for_card_style(
                out.style.card_style,
                out.style.mode,
                out.style.resolved_backdrop.is_translucent(),
            );
            out.style.specular_rim_color = rim_color;
            out.style.specular_rim_alpha = rim_alpha;
        }
        out
    }

    scope_setters! {
        /// Overrides the surface separation policy.
        with_surface_policy => surface_policy: SurfacePolicy;
        /// Overrides the surface elevation level.
        with_surface_level => surface_level: SurfaceLevel;
        /// Overrides local density.
        with_density => density: Density;
        /// Overrides corner radius in logical pixels.
        with_radius => radius_override: f32;
        /// Explicitly enables or suppresses structural borders.
        with_border => show_border: bool;
        /// Overrides the accent color locally.
        with_accent => accent_override: RgbaColor;
        /// Locally enables or disables click-origin ink ripple feedback.
        with_ripple => ripple_enabled: bool;
        /// Locally enables or disables M3 elastic switch thumb morphing.
        with_elastic_switch => elastic_switch_thumb: bool;
        /// Overrides the card container paradigm locally.
        with_card_style => card_style: CardStyle;
        /// Overrides the toggle switch style locally.
        with_switch_style => switch_style: SwitchStyle;
        /// Overrides the primary interaction feedback signature locally.
        with_interaction_signature => interaction_signature: InteractionSignature;
        /// Overrides the button geometry/surface paradigm locally.
        with_button_style => button_style: ButtonStyle;
        /// Overrides the single-line input frame paradigm locally.
        with_input_style => input_style: InputStyle;
        /// Overrides the navigation presentation locally.
        with_nav_style => nav_style: NavStyle;
        /// Overrides the structural container border paradigm locally.
        with_border_style => border_style: BorderStyle;
        /// Overrides card drop-shadow elevation locally.
        with_card_shadow => card_shadow: ShadowElevation;
        /// Overrides floating overlay shadow elevation locally.
        with_overlay_shadow => overlay_shadow: ShadowElevation;
        /// Overrides serif headings locally.
        with_serif_headings => use_serif_headings: bool;
        /// Overrides monospace UI typography locally.
        with_mono_ui => use_mono_ui: bool;
        /// Overrides appearance mode polarity locally.
        with_mode => mode_override: ThemeMode;
        /// Overrides the full semantic color role & data/named palette locally.
        with_colors => colors: ColorRoles;
    }
}
