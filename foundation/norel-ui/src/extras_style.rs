//! Pure eight-language token resolution for [`crate::extras`] (`NorelAccordion`,
//! `NorelPagination`, `NorelRating`) plus the shared concentric card inset reused by
//! [`crate::datetime_style`] (zero `PresetId`, zero `paint_path`).

use gpui_kit::{FontWeight, Hsla, SharedString};
use norel_design::pal::BackdropCapability;
use norel_design::spec::{
    BorderStyle, CardStyle, FeedbackSpec, NorelScope, StyleSpec, SurfaceLevel,
};

use crate::surface_style::{
    BorderKind, SurfaceRequest, SurfaceVisual, resolve_card_style, resolve_surface_visual,
};
use crate::theme_bridge::{color_with_alpha, rgba_to_hsla};

/// One-line `#[must_use]` builder setters: `name(arg: Ty) => field = value;`.
macro_rules! builder_setters {
    ($($(#[$m:meta])* $f:ident($a:ident: $t:ty) => $field:ident = $val:expr;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(mut self, $a: $t) -> Self { self.$field = $val; self })*
    };
}
pub(crate) use builder_setters;

/// `impl Styled` forwarding to a `style: StyleRefinement` field.
macro_rules! impl_styled {
    ($($ty:ty),*) => {$(
        impl gpui_kit::Styled for $ty {
            fn style(&mut self) -> &mut gpui_kit::StyleRefinement {
                &mut self.style
            }
        }
    )*};
}
pub(crate) use impl_styled;

/// Inset that keeps a square, clipped body fully inside a rounded card of radius `radius_px`
/// (private copy of the frozen shared formula: `0.3 >= 1 - 1/sqrt(2) ~= 0.293`).
fn concentric_inset_px(radius_px: f32, border_px: f32) -> f32 {
    (radius_px * 0.3).ceil() + border_px
}

/// Structural border thickness of a resolved card (`TopBottomOnly` counts as `1px`).
const fn border_px(kind: BorderKind) -> f32 {
    match kind {
        BorderKind::None => 0.0,
        BorderKind::Full1 | BorderKind::TopBottomOnly => 1.0,
        BorderKind::Full2 => 2.0,
    }
}

/// Concentric structural inset of a resolved card surface.
pub(crate) fn card_inset_px(surface: &SurfaceVisual) -> f32 {
    concentric_inset_px(surface.radius.max(0.0), border_px(surface.border_kind))
}

/// Resolves the shared `NorelSurface` card pipeline (`SurfaceLevel::Default`, `is_card`).
pub(crate) fn card_surface_visual(
    style: &StyleSpec,
    feedback: &FeedbackSpec,
    scope: NorelScope,
    backdrop: BackdropCapability,
) -> SurfaceVisual {
    resolve_surface_visual(
        style,
        feedback,
        SurfaceRequest {
            level: SurfaceLevel::Default,
            is_card: true,
            card_style_override: None,
            specular_rim_override: None,
            scope,
            backdrop,
        },
    )
}

/// Resolved eight-language chrome for [`crate::extras::NorelAccordion`].
pub(crate) struct AccordionVisual {
    pub surface: SurfaceVisual,
    pub inset_px: f32,
    pub inner_radius_px: f32,
    /// `(width_px, color)`: `2px outline` on `BoldInk`, `1px outline_variant@0.5` on
    /// `BorderlessTonal` cards, `1px outline_variant` otherwise.
    pub divider: (f32, Hsla),
    pub item_hover_bg: Hsla,
    pub title_mono: bool,
}

/// Resolves the accordion card, concentric inset, divider rule and trigger hover tint.
pub(crate) fn resolve_accordion_visual(
    style: &StyleSpec,
    feedback: &FeedbackSpec,
    scope: NorelScope,
    backdrop: BackdropCapability,
) -> AccordionVisual {
    let surface = card_surface_visual(style, feedback, scope, backdrop);
    let inset_px = card_inset_px(&surface);
    let card_style = resolve_card_style(None, &scope, style);
    let effective_bs = scope.border_style.unwrap_or(style.border_style);
    let divider = if effective_bs == BorderStyle::BoldInk || card_style == CardStyle::HardOffsetCard
    {
        (2.0, rgba_to_hsla(style.colors.outline))
    } else if card_style == CardStyle::BorderlessTonal {
        (1.0, color_with_alpha(style.colors.outline_variant, 0.5))
    } else {
        (1.0, rgba_to_hsla(style.colors.outline_variant))
    };
    AccordionVisual {
        inner_radius_px: (surface.radius - inset_px).max(0.0),
        item_hover_bg: rgba_to_hsla(surface.hover_bg),
        surface,
        inset_px,
        divider,
        title_mono: style.use_mono_ui,
    }
}

/// Field caption typography shared with `NorelField`: `caption_px.max(12)`, `on_surface`,
/// `SEMIBOLD` on hard-offset / beveled cards and `MEDIUM` elsewhere, so rating / color labels
/// line up with date and time field labels in every language.
pub(crate) fn field_label_typography(style: &StyleSpec, scope: &NorelScope) -> (f32, FontWeight) {
    let weight = match resolve_card_style(None, scope, style) {
        CardStyle::HardOffsetCard | CardStyle::BeveledChassis => FontWeight::SEMIBOLD,
        _ => FontWeight::MEDIUM,
    };
    (style.typography.caption_px.max(12.0), weight)
}

/// Active star colour: `primary` on mono-UI or `BoldInk` languages, named `yellow` otherwise.
pub(crate) fn rating_color(style: &StyleSpec) -> Hsla {
    if style.use_mono_ui || style.border_style == BorderStyle::BoldInk {
        rgba_to_hsla(style.colors.primary)
    } else {
        rgba_to_hsla(style.colors.named.yellow)
    }
}

/// Page cell label: zero-padded to `total`'s digit count in mono mode (`"03"` of 12).
pub(crate) fn page_label(page: usize, total: usize, mono: bool) -> SharedString {
    if mono {
        let width = total.max(page).to_string().len();
        format!("{page:0width$}").into()
    } else {
        page.to_string().into()
    }
}

/// Maps a rating key press to a new value (`None` = not handled).
///
/// `left`/`down` -> `v - 1`, `right`/`up` -> `v + 1`, `home` -> `0`, `end` -> `max`,
/// digits `0..=max` -> that value; any modifier disables the mapping.
pub(crate) fn rating_key_target(
    key: &str,
    modified: bool,
    value: usize,
    max: usize,
) -> Option<usize> {
    if modified {
        return None;
    }
    let value = value.min(max);
    match key {
        "left" | "down" => Some(value.saturating_sub(1)),
        "right" | "up" => Some(value.saturating_add(1).min(max)),
        "home" => Some(0),
        "end" => Some(max),
        _ => key
            .parse::<usize>()
            .ok()
            .filter(|d| key.len() == 1 && *d <= max),
    }
}

#[cfg(test)]
mod tests {
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignConfig, DesignPreset, PresetId, SeedColor};
    use norel_design::spec::ThemeMode;

    use super::*;

    fn preset(pid: PresetId) -> DesignPreset {
        let caps = PlatformCapabilities::windows_runtime(26_100, false, true);
        let mut cfg = DesignConfig::for_preset(pid);
        cfg.mode = ThemeMode::Dark;
        if pid == PresetId::Tonal {
            cfg.seed = SeedColor::Indigo;
        }
        DesignPreset::resolve(cfg, caps)
    }

    fn accordion(pid: PresetId) -> AccordionVisual {
        let p = preset(pid);
        resolve_accordion_visual(
            &p.style,
            &p.feedback,
            NorelScope::new(),
            BackdropCapability::Opaque,
        )
    }

    #[test]
    fn concentric_inset_private_copy_matches_frozen_table() {
        let eq = |a: f32, b: f32| (a - b).abs() < 1e-6;
        assert!(eq(concentric_inset_px(0.0, 2.0), 2.0));
        assert!(eq(concentric_inset_px(6.0, 1.0), 3.0));
        assert!(eq(concentric_inset_px(20.0, 0.0), 6.0));
        assert!(eq(concentric_inset_px(14.0, 1.0), 6.0));
        assert!(eq(concentric_inset_px(8.0, 1.0), 4.0));
        assert!(eq(concentric_inset_px(16.0, 1.0), 6.0));
        assert!(eq(concentric_inset_px(2.0, 1.0), 2.0));
        assert_eq!(PresetId::ALL.len(), 8);
        for (pid, want) in [
            (PresetId::Swiss, 2.0),
            (PresetId::Precision, 3.0),
            (PresetId::Tonal, 6.0),
            (PresetId::Atmosphere, 6.0),
            (PresetId::Tactile, 4.0),
            (PresetId::Ceramic, 6.0),
            (PresetId::Terminal, 2.0),
            (PresetId::Paper, 2.0),
        ] {
            let v = accordion(pid);
            assert!(eq(v.inset_px, want), "{pid:?}: {} != {want}", v.inset_px);
            assert!(v.inner_radius_px >= 0.0 && v.inner_radius_px <= v.surface.radius);
        }
    }

    #[test]
    fn accordion_visual_dividers_follow_border_and_card_tokens() {
        let swiss = accordion(PresetId::Swiss);
        let swiss_style = preset(PresetId::Swiss).style;
        assert!((swiss.divider.0 - 2.0).abs() < 1e-6);
        assert_eq!(swiss.divider.1, rgba_to_hsla(swiss_style.colors.outline));
        assert!(swiss.inner_radius_px.abs() < 1e-6);
        assert_eq!(swiss.surface.border_kind, BorderKind::Full2);

        for pid in [PresetId::Tonal, PresetId::Ceramic] {
            let v = accordion(pid);
            assert!((v.divider.0 - 1.0).abs() < 1e-6);
            assert!(v.divider.1.a < 0.75, "{pid:?} divider must be soft");
        }
        let tonal = accordion(PresetId::Tonal);
        assert_eq!(tonal.surface.border_kind, BorderKind::None);
        assert!((tonal.inner_radius_px - 14.0).abs() < 1e-6);

        for pid in [PresetId::Precision, PresetId::Paper, PresetId::Terminal] {
            let v = accordion(pid);
            let st = preset(pid).style;
            assert_eq!(v.divider, (1.0, rgba_to_hsla(st.colors.outline_variant)));
            assert_eq!(v.title_mono, pid == PresetId::Terminal);
        }
    }

    #[test]
    fn rating_color_and_page_label_follow_tokens() {
        for pid in PresetId::ALL {
            let st = preset(pid).style;
            let want = if matches!(pid, PresetId::Swiss | PresetId::Terminal) {
                rgba_to_hsla(st.colors.primary)
            } else {
                rgba_to_hsla(st.colors.named.yellow)
            };
            assert_eq!(rating_color(&st), want, "{pid:?}");
            let (label_px, weight) = field_label_typography(&st, &NorelScope::new());
            assert!(label_px >= 12.0 && label_px >= st.typography.caption_px);
            let heavy = matches!(pid, PresetId::Swiss | PresetId::Tactile);
            assert_eq!(
                weight == FontWeight::SEMIBOLD,
                heavy,
                "{pid:?} label weight"
            );
        }
        assert_eq!(page_label(3, 12, true).as_ref(), "03");
        assert_eq!(page_label(3, 12, false).as_ref(), "3");
        assert_eq!(page_label(7, 100, true).as_ref(), "007");
        assert_eq!(page_label(12, 12, true).as_ref(), "12");
        assert_eq!(page_label(4, 9, true).as_ref(), "4");
    }

    #[test]
    fn rating_keyboard_mapping_covers_arrows_home_end_digits_and_modifiers() {
        assert_eq!(rating_key_target("left", false, 3, 5), Some(2));
        assert_eq!(rating_key_target("down", false, 0, 5), Some(0));
        assert_eq!(rating_key_target("right", false, 3, 5), Some(4));
        assert_eq!(rating_key_target("up", false, 5, 5), Some(5));
        assert_eq!(rating_key_target("home", false, 3, 5), Some(0));
        assert_eq!(rating_key_target("end", false, 1, 5), Some(5));
        assert_eq!(rating_key_target("4", false, 1, 5), Some(4));
        assert_eq!(rating_key_target("0", false, 3, 5), Some(0));
        assert_eq!(rating_key_target("7", false, 1, 5), None);
        assert_eq!(rating_key_target("right", true, 3, 5), None);
        assert_eq!(rating_key_target("tab", false, 3, 5), None);
    }
}
