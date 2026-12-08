//! Unit tests for [`crate::button_style`] token, radius, and sizing resolution.

use norel_design::pal::PlatformCapabilities;
use norel_design::preset::SeedColor;
use norel_design::spec::{SurfaceLevel, ThemeMode};

use super::*;

#[test]
fn six_button_styles_map_to_distinct_radii_signatures_chrome_and_sizes() {
    use {
        ButtonStyle as Bs, InteractionSignature as Sig, NorelButtonSize as Sz,
        NorelButtonVariant as V,
    };

    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let atmo = DesignPreset::atmosphere(ThemeMode::Dark, win11);
    let gbg = atmo.style.surface_bg_for_backdrop(SurfaceLevel::High, true);
    let prec = DesignPreset::precision(ThemeMode::Dark);
    let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);
    let (paper, tac, swiss) = (
        DesignPreset::paper(ThemeMode::Light),
        DesignPreset::tactile(ThemeMode::Light),
        DesignPreset::swiss(ThemeMode::Light),
    );
    let term = DesignPreset::terminal(ThemeMode::Dark);
    let ceramic = DesignPreset::ceramic(ThemeMode::Light);

    for (pr, st, r, sig) in [
        (&prec, Bs::SharpOutlined, 4.0, Sig::MechanicalCrisp),
        (&tonal, Bs::TonalPill, 999.0, Sig::ElasticRipple),
        (&paper, Bs::InkStamp, 4.0, Sig::InkCrossFade),
        (&atmo, Bs::FrostedGlass, 10.0, Sig::SpecularSpotlight),
        (&tac, Bs::RaisedKeycap, 6.0, Sig::PhysicalDetent),
        (&swiss, Bs::HardOffsetBlock, 0.0, Sig::HardOffsetPress),
        (&term, Bs::SharpOutlined, 2.0, Sig::MechanicalCrisp),
        (&ceramic, Bs::RaisedKeycap, 12.0, Sig::PhysicalDetent),
    ] {
        assert_eq!(resolve_button_radius(st, &pr.style, None), r);
        assert_eq!(resolve_button_signature(st, None), sig);
    }
    // Cross-preset style override falls back to canonical radius; scope override wins.
    assert_eq!(
        resolve_button_radius(Bs::TonalPill, &ceramic.style, None),
        999.0
    );
    assert_eq!(
        resolve_button_radius(Bs::RaisedKeycap, &term.style, None),
        6.0
    );
    let r_scope = NorelScope::new().with_radius(14.0);
    assert_eq!(
        resolve_button_radius(Bs::RaisedKeycap, &ceramic.style, Some(&r_scope)),
        14.0
    );

    let sc = NorelScope::new().with_interaction_signature(Sig::ElasticRipple);
    assert_eq!(
        resolve_button_signature(Bs::SharpOutlined, Some(&sc)),
        Sig::ElasticRipple
    );
    let p = |st, v, sel, pr: &DesignPreset, tr| resolve_button_paint(st, v, sel, pr, None, gbg, tr);

    let gs = p(Bs::FrostedGlass, V::Secondary, false, &atmo, true);
    let gg = p(Bs::FrostedGlass, V::Ghost, false, &atmo, true);
    let ts = p(Bs::TonalPill, V::Secondary, false, &tonal, false);
    let pg = p(Bs::InkStamp, V::Ghost, true, &paper, false);
    assert!(gs.specular_rim.is_some() && !gs.shadows.is_empty() && gg.border.is_none());
    assert!(ts.border.is_none() && pg.bottom_rule.is_some());

    let kc = p(Bs::RaisedKeycap, V::Secondary, false, &tac, false);
    assert!(kc.specular_rim.is_some() && kc.active_press_offset == Some((0.0, 1.5)));
    let bk = p(Bs::HardOffsetBlock, V::Primary, false, &swiss, false);
    let s0 = bk.shadows.first().map(|s| s.offset);
    let a0 = bk
        .active_shadows
        .as_deref()
        .and_then(|v| v.first())
        .map(|s| s.offset);
    assert_eq!(bk.border_width_px, 2.0);
    assert_eq!(bk.active_press_offset, Some((2.0, 2.0)));
    assert_eq!(s0, Some(point(px(3.0), px(3.0))));
    assert_eq!(a0, Some(point(px(1.0), px(1.0))));

    let sz = resolve_button_size;
    let cmp = NorelScope::new().with_density(Density::Compact);
    assert_eq!(sz(Sz::Auto, Bs::SharpOutlined, &prec, None).height, 28.0);
    assert_eq!(sz(Sz::Auto, Bs::InkStamp, &paper, None).height, 36.0);
    assert_eq!(sz(Sz::Auto, Bs::InkStamp, &paper, Some(&cmp)).height, 28.0);
    let pill_pad = sz(Sz::Medium, Bs::TonalPill, &prec, None).pad_x;
    assert!(pill_pad > sz(Sz::Medium, Bs::SharpOutlined, &prec, None).pad_x);

    for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
        let sw = DesignPreset::swiss(mode);
        for v in [V::Primary, V::Secondary, V::Outline, V::Danger] {
            let tok = p(Bs::HardOffsetBlock, v, false, &sw, false);
            assert!(!tok.shadows.is_empty() && (tok.bg.a - 1.0).abs() < 1e-4);
        }
        assert!((p(Bs::HardOffsetBlock, V::Outline, true, &sw, false).bg.a - 1.0).abs() < 1e-4);
    }
    let out = p(Bs::HardOffsetBlock, V::Outline, false, &atmo, true);
    assert_eq!(out.bg, rgba_to_hsla(atmo.style.colors.surfaces.surface));
    assert!(!out.shadows.is_empty() && (out.bg.a - 1.0).abs() < 1e-4);
}
