//! Pure spring physics, 6-style switch geometry, velocity-coupled thumb clamping,
//! and preset/scope precedence helpers for [`crate::switch::NorelSwitch`].

use gpui_kit::{SpringConfig, SpringState};
use norel_design::preset::DesignPreset;
use norel_design::spec::{FeedbackSpec, NorelScope, SpringSpec, SwitchStyle};

const TONAL_INNER_PAD: f32 = 1.5;
const TONAL_THUMB_MIN: f32 = 16.0;
const TONAL_THUMB_MAX: f32 = 23.0;
const TONAL_MAX_STRETCH: f32 = 6.0;

const MECHANICAL_INNER_PAD: f32 = 2.0;
const MECHANICAL_THUMB: f32 = 12.0;

const EDITORIAL_INNER_PAD: f32 = 2.5;
const EDITORIAL_THUMB_MIN: f32 = 12.0;
const EDITORIAL_THUMB_MAX: f32 = 14.0;

const GLASS_INNER_PAD: f32 = 3.0;
const GLASS_THUMB: f32 = 16.0;

const ROCKER_INNER_PAD: f32 = 2.0;
const ROCKER_THUMB_W: f32 = 20.0;
const ROCKER_THUMB_H: f32 = 16.0;

const BRUTALIST_INNER_PAD: f32 = 2.0;
const BRUTALIST_THUMB: f32 = 14.0;

pub(crate) const SWITCH_POS_EPSILON: f32 = 0.002;
pub(crate) const SWITCH_VEL_EPSILON: f32 = 0.02;

/// Complete track and thumb geometric dimensions for a [`SwitchStyle`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitchGeometry {
    /// Outer track width in logical pixels.
    pub track_w: f32,
    /// Outer track height in logical pixels.
    pub track_h: f32,
    /// Track corner radius in logical pixels (`0.0` brutalist / `4.0` mechanical & rocker / `999.0` pill).
    pub track_radius: f32,
    /// Track border stroke width in logical pixels.
    pub border_w: f32,
    /// Thumb corner radius in logical pixels (`0.0` square / `2.5–3.0` beveled / `999.0` circular).
    pub thumb_radius: f32,
}

impl SwitchGeometry {
    const fn new(
        track_w: f32,
        track_h: f32,
        track_radius: f32,
        border_w: f32,
        thumb_radius: f32,
    ) -> Self {
        Self {
            track_w,
            track_h,
            track_radius,
            border_w,
            thumb_radius,
        }
    }
}

/// Returns the frozen track and thumb geometry for `style`.
#[must_use]
pub const fn switch_geometry(style: SwitchStyle) -> SwitchGeometry {
    match style {
        SwitchStyle::MechanicalCompact => SwitchGeometry::new(34.0, 18.0, 4.0, 1.0, 2.5),
        SwitchStyle::MaterialElastic => SwitchGeometry::new(52.0, 30.0, 999.0, 2.0, 999.0),
        SwitchStyle::EditorialInk => SwitchGeometry::new(40.0, 22.0, 999.0, 1.5, 999.0),
        SwitchStyle::FrostedGlass => SwitchGeometry::new(44.0, 24.0, 999.0, 1.0, 999.0),
        SwitchStyle::HardwareRocker => SwitchGeometry::new(44.0, 22.0, 4.0, 1.0, 3.0),
        SwitchStyle::BrutalistToggle => SwitchGeometry::new(42.0, 22.0, 0.0, 2.0, 0.0),
    }
}

/// Returns the canonical analytic spring specification for `style`.
#[must_use]
pub(crate) const fn switch_spring_spec(style: SwitchStyle) -> SpringSpec {
    match style {
        SwitchStyle::MechanicalCompact => SpringSpec::new(130, 1.0, SWITCH_POS_EPSILON),
        SwitchStyle::MaterialElastic => SpringSpec::new(280, 0.80, SWITCH_POS_EPSILON),
        SwitchStyle::EditorialInk => SpringSpec::new(210, 1.0, SWITCH_POS_EPSILON),
        SwitchStyle::FrostedGlass => SpringSpec::new(200, 0.90, SWITCH_POS_EPSILON),
        SwitchStyle::HardwareRocker => SpringSpec::new(110, 1.0, SWITCH_POS_EPSILON),
        SwitchStyle::BrutalistToggle => SpringSpec::new(90, 1.0, SWITCH_POS_EPSILON),
    }
}

/// Computed thumb geometry inside the track's inner content box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitchThumbMetrics {
    /// Horizontal offset from the leading edge of the track's inner content box.
    pub left_px: f32,
    /// Horizontal width of the thumb (includes velocity-coupled stretch in `MaterialElastic`).
    pub width_px: f32,
    /// Vertical diameter/height of the thumb.
    pub height_px: f32,
    /// Normalized checkmark opacity (`0.0..=1.0`; non-zero only for `MaterialElastic`).
    pub check_opacity: f32,
}

/// Converts a pure-Rust [`SpringSpec`] into GPUI's analytic [`SpringConfig`].
#[must_use]
pub fn spring_config_from_spec(spec: SpringSpec) -> SpringConfig {
    let response_s = (spec.response_ms.max(1) as f32) / 1000.0;
    let omega = std::f32::consts::TAU / response_s;
    let damping_ratio = spec.damping_ratio.max(0.05);
    SpringConfig::new(omega * omega, 2.0 * damping_ratio * omega, 1.0)
}

/// Resolves effective elastic thumb behavior (`instance -> NorelScope -> Preset.feedback`).
#[must_use]
pub const fn resolve_elastic_switch(
    instance_override: Option<bool>,
    scope: Option<&NorelScope>,
    feedback: &FeedbackSpec,
) -> bool {
    if let Some(elastic) = instance_override {
        return elastic;
    }
    if let Some(scope) = scope
        && let Some(elastic) = scope.elastic_switch_thumb
    {
        return elastic;
    }
    feedback.elastic_switch_thumb
}

const fn non_elastic_fallback(scope: Option<&NorelScope>, preset: &DesignPreset) -> SwitchStyle {
    if let Some(scope) = scope
        && let Some(style) = scope.switch_style
        && !matches!(style, SwitchStyle::MaterialElastic)
    {
        return style;
    }
    if !matches!(preset.style.switch_style, SwitchStyle::MaterialElastic) {
        return preset.style.switch_style;
    }
    SwitchStyle::MechanicalCompact
}

/// Resolves effective [`SwitchStyle`] following
/// `instance.switch_style -> instance.elastic -> NorelScope -> Preset.style.switch_style`.
#[must_use]
pub const fn resolve_switch_style(
    style_override: Option<SwitchStyle>,
    elastic_override: Option<bool>,
    scope: Option<&NorelScope>,
    preset: &DesignPreset,
) -> SwitchStyle {
    if let Some(style) = style_override {
        return style;
    }
    if let Some(elastic) = elastic_override {
        return if elastic {
            SwitchStyle::MaterialElastic
        } else {
            non_elastic_fallback(scope, preset)
        };
    }
    if let Some(scope) = scope {
        if let Some(style) = scope.switch_style {
            return style;
        }
        if let Some(elastic) = scope.elastic_switch_thumb {
            return if elastic {
                SwitchStyle::MaterialElastic
            } else {
                non_elastic_fallback(None, preset)
            };
        }
    }
    preset.style.switch_style
}

fn finite_or_zero(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}

fn fixed_thumb_metrics(
    inner_w: f32,
    pad: f32,
    thumb_w: f32,
    thumb_h: f32,
    pos: f32,
) -> SwitchThumbMetrics {
    let (min_x, max_x) = (pad, inner_w - pad);
    let left = (min_x + (max_x - min_x - thumb_w).max(0.0) * pos).clamp(min_x, max_x - thumb_w);
    SwitchThumbMetrics {
        left_px: left,
        width_px: thumb_w,
        height_px: thumb_h,
        check_opacity: 0.0,
    }
}

/// Computes strictly clamped thumb geometry for any of the six [`SwitchStyle`]s.
#[must_use]
pub fn compute_thumb_metrics_for_style(
    state: SpringState,
    style: SwitchStyle,
) -> SwitchThumbMetrics {
    let pos = finite_or_zero(state.position);
    let vel = finite_or_zero(state.velocity);
    let t = pos.clamp(0.0, 1.0);
    let geom = switch_geometry(style);
    let inner_w = geom.track_w - geom.border_w * 2.0;

    match style {
        SwitchStyle::MaterialElastic => {
            let (min_x, max_x) = (TONAL_INNER_PAD, inner_w - TONAL_INNER_PAD);
            let height = TONAL_THUMB_MIN + (TONAL_THUMB_MAX - TONAL_THUMB_MIN) * t;
            let stretch = (vel.abs() * 0.95).clamp(0.0, TONAL_MAX_STRETCH);
            let width =
                (height + stretch).clamp(TONAL_THUMB_MIN, (max_x - min_x).max(TONAL_THUMB_MIN));
            let c0 = 5.0 + TONAL_THUMB_MIN * 0.5;
            let c1 = max_x - TONAL_THUMB_MAX * 0.5;
            let left = (c0 + (c1 - c0) * pos - width * 0.5).clamp(min_x, max_x - width);
            SwitchThumbMetrics {
                left_px: left,
                width_px: width,
                height_px: height,
                check_opacity: ((t - 0.52) / 0.48).clamp(0.0, 1.0),
            }
        }
        SwitchStyle::MechanicalCompact => fixed_thumb_metrics(
            inner_w,
            MECHANICAL_INNER_PAD,
            MECHANICAL_THUMB,
            MECHANICAL_THUMB,
            t,
        ),
        SwitchStyle::FrostedGlass => {
            fixed_thumb_metrics(inner_w, GLASS_INNER_PAD, GLASS_THUMB, GLASS_THUMB, pos)
        }
        SwitchStyle::HardwareRocker => {
            fixed_thumb_metrics(inner_w, ROCKER_INNER_PAD, ROCKER_THUMB_W, ROCKER_THUMB_H, t)
        }
        SwitchStyle::BrutalistToggle => fixed_thumb_metrics(
            inner_w,
            BRUTALIST_INNER_PAD,
            BRUTALIST_THUMB,
            BRUTALIST_THUMB,
            t,
        ),
        SwitchStyle::EditorialInk => {
            let (min_x, max_x) = (EDITORIAL_INNER_PAD, inner_w - EDITORIAL_INNER_PAD);
            let d = EDITORIAL_THUMB_MIN + (EDITORIAL_THUMB_MAX - EDITORIAL_THUMB_MIN) * t;
            let c0 = 3.5 + EDITORIAL_THUMB_MIN * 0.5;
            let c1 = max_x - EDITORIAL_THUMB_MAX * 0.5;
            let left = (c0 + (c1 - c0) * t - d * 0.5).clamp(min_x, max_x - d);
            SwitchThumbMetrics {
                left_px: left,
                width_px: d,
                height_px: d,
                check_opacity: 0.0,
            }
        }
    }
}

/// Backward-compatible binary helper delegating to [`compute_thumb_metrics_for_style`].
#[must_use]
pub fn compute_thumb_metrics(state: SpringState, elastic: bool) -> SwitchThumbMetrics {
    compute_thumb_metrics_for_style(
        state,
        if elastic {
            SwitchStyle::MaterialElastic
        } else {
            SwitchStyle::MechanicalCompact
        },
    )
}

/// Advances a switch spring by `dt_secs`, settling cleanly to `(target, 0.0)` within epsilon.
#[must_use]
pub fn step_switch_spring(
    config: SpringConfig,
    state: SpringState,
    target: f32,
    dt_secs: f32,
) -> (SpringState, bool) {
    let rest = SpringState {
        position: target,
        velocity: 0.0,
    };
    let next = config.step(state, target, dt_secs.clamp(0.0, 0.05));
    if !next.position.is_finite() || !next.velocity.is_finite() {
        return (rest, true);
    }
    let settled = (next.position - target).abs() <= SWITCH_POS_EPSILON
        && next.velocity.abs() <= SWITCH_VEL_EPSILON;
    if settled { (rest, true) } else { (next, false) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::SeedColor;
    use norel_design::spec::ThemeMode;

    #[test]
    fn rapid_interruption_preserves_spring_velocity_continuity() {
        let cfg = spring_config_from_spec(switch_spring_spec(SwitchStyle::MaterialElastic));
        let mut state = SpringState {
            position: 0.0,
            velocity: 0.0,
        };
        for _ in 0..4 {
            let (next, settled) = step_switch_spring(cfg, state, 1.0, 0.015);
            assert!(!settled);
            state = next;
        }
        assert!(state.position > 0.1 && state.position < 0.95 && state.velocity > 0.5);

        let pos_before = state.position;
        let (mut cur, _) = step_switch_spring(cfg, state, 0.0, 0.004);
        assert!((cur.position - pos_before).abs() < 0.15 && cur.velocity.is_finite());

        let mut settled = false;
        for _ in 0..200 {
            let (next, done) = step_switch_spring(cfg, cur, 0.0, 0.016);
            cur = next;
            if done {
                settled = true;
                break;
            }
        }
        assert!(settled && cur.position == 0.0 && cur.velocity == 0.0);
    }

    #[test]
    fn all_six_switch_styles_clamp_strictly_inside_track_with_exact_geometry() {
        let mk = |position, velocity| SpringState { position, velocity };
        let extreme_states = [
            mk(-0.4, -50.0),
            mk(0.0, 0.0),
            mk(0.5, 14.0),
            mk(1.0, 0.0),
            mk(1.35, 60.0),
            mk(f32::NAN, f32::INFINITY),
        ];

        for style in SwitchStyle::ALL {
            let g = switch_geometry(style);
            let (inner_w, inner_h) = (g.track_w - g.border_w * 2.0, g.track_h - g.border_w * 2.0);
            for st in extreme_states {
                let m = compute_thumb_metrics_for_style(st, style);
                assert!(
                    [m.left_px, m.width_px, m.height_px, m.check_opacity]
                        .into_iter()
                        .all(f32::is_finite)
                );
                assert!(m.left_px >= 0.0 && m.left_px + m.width_px <= inner_w + 1e-4);
                assert!(m.height_px > 0.0 && m.height_px <= inner_h + 1e-4);
                if style != SwitchStyle::MaterialElastic {
                    assert_eq!(m.check_opacity, 0.0);
                }
                if style == SwitchStyle::HardwareRocker {
                    assert!((m.width_px - 20.0).abs() < 1e-4 && (m.height_px - 16.0).abs() < 1e-4);
                } else if style != SwitchStyle::MaterialElastic {
                    assert!((m.width_px - m.height_px).abs() < 1e-4);
                }
            }
        }

        assert_eq!(
            switch_geometry(SwitchStyle::MechanicalCompact),
            SwitchGeometry::new(34.0, 18.0, 4.0, 1.0, 2.5)
        );
        assert_eq!(
            switch_geometry(SwitchStyle::HardwareRocker),
            SwitchGeometry::new(44.0, 22.0, 4.0, 1.0, 3.0)
        );
        assert_eq!(
            switch_geometry(SwitchStyle::BrutalistToggle),
            SwitchGeometry::new(42.0, 22.0, 0.0, 2.0, 0.0)
        );
        assert!(compute_thumb_metrics(mk(0.5, 12.0), true).width_px > 19.0);
    }

    #[test]
    fn switch_style_and_elastic_precedence_match_contract() {
        use SwitchStyle as Sw;

        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        let prec = DesignPreset::precision(ThemeMode::Dark);
        let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);
        let paper = DesignPreset::paper(ThemeMode::Light);
        let atmo = DesignPreset::atmosphere(ThemeMode::Dark, win11);
        let tac = DesignPreset::tactile(ThemeMode::Light);
        let swiss = DesignPreset::swiss(ThemeMode::Light);

        for (p, want) in [
            (&prec, Sw::MechanicalCompact),
            (&tonal, Sw::MaterialElastic),
            (&paper, Sw::EditorialInk),
            (&atmo, Sw::FrostedGlass),
            (&tac, Sw::HardwareRocker),
            (&swiss, Sw::BrutalistToggle),
        ] {
            assert_eq!(resolve_switch_style(None, None, None, p), want);
        }

        let sg = NorelScope::new().with_switch_style(Sw::FrostedGlass);
        let on = NorelScope::new().with_elastic_switch(true);
        let off = NorelScope::new().with_elastic_switch(false);
        assert_eq!(
            resolve_switch_style(Some(Sw::HardwareRocker), Some(true), Some(&sg), &tonal),
            Sw::HardwareRocker
        );
        assert_eq!(
            resolve_switch_style(None, Some(true), Some(&sg), &prec),
            Sw::MaterialElastic
        );
        assert_eq!(
            resolve_switch_style(None, Some(false), None, &tonal),
            Sw::MechanicalCompact
        );
        assert_eq!(
            resolve_switch_style(None, Some(false), None, &paper),
            Sw::EditorialInk
        );
        assert_eq!(
            resolve_switch_style(None, None, Some(&sg), &prec),
            Sw::FrostedGlass
        );
        assert_eq!(
            resolve_switch_style(None, None, Some(&on), &prec),
            Sw::MaterialElastic
        );
        assert_eq!(
            resolve_switch_style(None, None, Some(&off), &tonal),
            Sw::MechanicalCompact
        );
        assert!(resolve_elastic_switch(None, Some(&on), &prec.feedback));
        assert!(!resolve_elastic_switch(
            Some(false),
            Some(&on),
            &tonal.feedback
        ));
    }
}
