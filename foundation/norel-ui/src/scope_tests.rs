//! Unit tests for [`crate::scope`] local scope resolution and [`NorelScopeBox`].

use gpui_kit::{div, point, px};
use norel_design::{pal::PlatformCapabilities, preset::SeedColor, spec::ThemeMode as M};

use super::*;
use crate::surface_style::BorderKind;
use crate::theme_fonts::select_ui_font;

fn nested_vis(p: &DesignPreset, host: &DesignPreset, framed: bool) -> SurfaceVisual {
    let (c, op) = (SurfaceLevel::Canvas, BackdropCapability::Opaque);
    let s = NorelScope::from_preset(p);
    let e = s.apply_to_preset(host);
    let bg = resolve_scoped_bg((&e, host), Some(&s), c, op);
    scope_box_visual(&e, bg, s, c, framed, op)
}

#[test]
fn scope_box_honors_border_styles_and_cross_mode_opacity() {
    let w = PlatformCapabilities::windows_runtime(26_100, false, true);
    let (c, mica) = (SurfaceLevel::Canvas, BackdropCapability::Mica);
    let atmo = DesignPreset::atmosphere(M::Dark, w);
    let paper = DesignPreset::paper(M::Light);
    let tac = DesignPreset::tactile(M::Dark);
    let swiss = DesignPreset::swiss(M::Light);
    let tonal = DesignPreset::tonal(M::Dark, SeedColor::Indigo);
    let prec = DesignPreset::precision(M::Dark);
    let tsc = NorelScope::from_preset(&tac);
    let tbg = resolve_scoped_bg((&tsc.apply_to_preset(&atmo), &atmo), Some(&tsc), c, mica);
    assert!(tbg.a == 255 && tbg == tac.style.colors.surfaces.surface);
    assert!(resolve_scoped_bg((&atmo, &atmo), None, c, mica).a < 255);
    let vis = |p, f| nested_vis(p, &paper, f);
    let (vs, vt, vp) = (vis(&swiss, true), vis(&tac, true), vis(&paper, true));
    let (vpr, vto, vu) = (vis(&prec, true), vis(&tonal, true), vis(&swiss, false));
    assert!(vs.border_kind == BorderKind::Full2 && vs.bg.a == 255 && vs.radius == 0.0);
    assert_eq!(vs.shadows[0].offset, point(px(3.0), px(3.0)));
    assert!(vt.border_kind == BorderKind::Full1 && vt.specular_rim_color.is_some());
    assert!(vt.bottom_bevel_color.is_some() && vp.border_kind == BorderKind::TopBottomOnly);
    assert!(vpr.border_kind == BorderKind::Full1 && vto.border_kind == BorderKind::None);
    assert!(vu.border_kind == BorderKind::None && vu.shadows.is_empty());
    let host = NorelScopeBox::from_preset(&tac)
        .level(SurfaceLevel::Default)
        .framed(false)
        .child_with_scope(|s| {
            assert_eq!(s.border_style, Some(BorderStyle::BeveledChassis));
            div()
        });
    assert!(host.level == SurfaceLevel::Default && !host.framed && host.children.len() == 1);
}

#[test]
fn nested_terminal_and_ceramic_scopes_switch_mono_font_and_shadows() {
    let sans = SharedString::from(".SystemUIFont");
    let mono = SharedString::from("Consolas");
    let font_of = |p: &DesignPreset, s: &NorelScope| {
        scope_box_font_override(p, s, |r| select_ui_font(r.style.use_mono_ui, &sans, &mono))
    };
    let term = DesignPreset::terminal(M::Dark);
    let cer = DesignPreset::ceramic(M::Light);
    let tsc = NorelScope::from_preset(&term);
    let csc = NorelScope::from_preset(&cer);
    let (t_in_c, c_in_t) = (tsc.apply_to_preset(&cer), csc.apply_to_preset(&term));
    assert!(tsc.use_mono_ui == Some(true) && t_in_c.style.use_mono_ui);
    assert!(csc.use_mono_ui == Some(false) && !c_in_t.style.use_mono_ui);
    assert_eq!(font_of(&t_in_c, &tsc), Some(mono.clone()));
    assert_eq!(font_of(&c_in_t, &csc), Some(sans.clone()));
    let (tv, cv) = (nested_vis(&term, &cer, true), nested_vis(&cer, &term, true));
    assert!(tv.border_kind == BorderKind::Full1 && tv.shadows.is_empty());
    assert!(cv.border_kind == BorderKind::Full1 && cv.shadows.len() == 3 && cv.shadows[2].inset);
    let partial = NorelScope::new().with_border(true);
    let unmono = NorelScope::new().with_mono_ui(false);
    assert!(font_of(&partial.apply_to_preset(&term), &partial).is_none());
    assert_eq!(font_of(&unmono.apply_to_preset(&term), &unmono), Some(sans));
}

#[test]
fn resolve_scoped_design_borrows_without_clone_for_absent_or_non_mutating_scopes() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let atmo = DesignPreset::atmosphere(M::Dark, win11);
    let empty = NorelScope::new();
    let non_mutating = NorelScope::new()
        .with_radius(10.0)
        .with_accent(RgbaColor::from_hex(0x38_BD_F8))
        .with_surface_level(SurfaceLevel::High);

    for scope in [None, Some(&empty), Some(&non_mutating)] {
        let resolved = resolve_scoped_design(&atmo, BackdropCapability::Mica, scope);
        assert!(resolved.is_borrowed());
        assert_eq!(resolved.preset(), &atmo);
        assert_eq!(resolved.backdrop(), BackdropCapability::Mica);
        let canvas_bg = resolved.surface_bg(SurfaceLevel::Canvas);
        assert!(canvas_bg.a < 255);
        assert_eq!(
            canvas_bg,
            resolve_scoped_bg(
                (&atmo, &atmo),
                scope,
                SurfaceLevel::Canvas,
                BackdropCapability::Mica,
            )
        );
    }
}

#[test]
fn color_override_forces_opaque_fallback_only_on_divergence() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let atmo = DesignPreset::atmosphere(M::Dark, win11);
    let paper = DesignPreset::paper(M::Light);

    let diverging = NorelScope::new().with_colors(paper.style.colors);
    for host_bd in [
        BackdropCapability::Mica,
        BackdropCapability::MicaAlt,
        BackdropCapability::Acrylic,
        BackdropCapability::Vibrancy,
    ] {
        let resolved = resolve_scoped_design(&atmo, host_bd, Some(&diverging));
        assert!(!resolved.is_borrowed());
        assert_eq!(resolved.preset().style.mode, M::Dark);
        assert_eq!(resolved.preset().style.colors, paper.style.colors);
        assert_eq!(resolved.backdrop(), BackdropCapability::Opaque);
        let bg = resolved.surface_bg(SurfaceLevel::Default);
        assert_eq!(
            bg,
            paper
                .style
                .colors
                .surfaces
                .at(SurfaceLevel::Default)
                .with_alpha(255)
        );
        assert_eq!(
            bg,
            resolve_scoped_bg(
                (resolved.preset(), &atmo),
                Some(&diverging),
                SurfaceLevel::Default,
                host_bd,
            )
        );
        assert_eq!(
            resolved.backdrop(),
            resolve_scoped_backdrop(resolved.preset(), &atmo, Some(&diverging), host_bd)
        );
    }

    let matching = NorelScope::new().with_colors(atmo.style.colors);
    let same = resolve_scoped_design(&atmo, BackdropCapability::Mica, Some(&matching));
    assert_eq!(same.backdrop(), BackdropCapability::Mica);
    assert!(same.surface_bg(SurfaceLevel::Canvas).a < 255);
}

#[test]
fn mode_override_re_resolves_palette_and_forces_opaque_fallback() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let atmo_dark = DesignPreset::atmosphere(M::Dark, win11);
    let tac_light = DesignPreset::tactile(M::Light);

    let flip_mode = NorelScope::new().with_mode(M::Light);
    let resolved = resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&flip_mode));
    assert!(!resolved.is_borrowed());
    assert_eq!(resolved.preset().style.mode, M::Light);
    assert_ne!(resolved.preset().style.colors, atmo_dark.style.colors);
    assert_eq!(resolved.backdrop(), BackdropCapability::Opaque);
    let canvas_bg = resolved.surface_bg(SurfaceLevel::Canvas);
    assert_eq!(canvas_bg.a, 255);
    assert_eq!(
        canvas_bg,
        resolve_scoped_bg(
            (resolved.preset(), &atmo_dark),
            Some(&flip_mode),
            SurfaceLevel::Canvas,
            BackdropCapability::Mica,
        )
    );

    let same_mode = NorelScope::new().with_mode(M::Dark);
    let same = resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&same_mode));
    assert_eq!(same.backdrop(), BackdropCapability::Mica);
    assert!(same.surface_bg(SurfaceLevel::Canvas).a < 255);

    let mode_and_colors = NorelScope::new()
        .with_mode(M::Light)
        .with_colors(tac_light.style.colors);
    let both = resolve_scoped_design(
        &atmo_dark,
        BackdropCapability::Acrylic,
        Some(&mode_and_colors),
    );
    assert_eq!(both.preset().style.mode, M::Light);
    assert_eq!(both.preset().style.colors, tac_light.style.colors);
    assert_eq!(both.backdrop(), BackdropCapability::Opaque);
    assert_eq!(
        both.surface_bg(SurfaceLevel::High),
        tac_light
            .style
            .colors
            .surfaces
            .at(SurfaceLevel::High)
            .with_alpha(255)
    );
}

#[test]
fn nested_scopes_preserve_override_precedence_and_backdrop_fallback() {
    use norel_design::spec::Density;

    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let atmo_dark = DesignPreset::atmosphere(M::Dark, win11);
    let paper_light = DesignPreset::paper(M::Light);

    let parent = NorelScope::from_preset(&paper_light);
    let child = NorelScope::new()
        .with_density(Density::Compact)
        .with_border(false);
    let merged = child.merge(&parent);

    let resolved = resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&merged));
    assert_eq!(resolved.preset().style.mode, M::Light);
    assert_eq!(resolved.preset().style.colors, paper_light.style.colors);
    assert_eq!(resolved.preset().style.density, Density::Compact);
    assert!(!resolved.preset().style.show_card_border);
    assert_eq!(resolved.backdrop(), BackdropCapability::Opaque);
    assert_eq!(
        resolved.surface_bg(SurfaceLevel::Canvas),
        paper_light
            .style
            .colors
            .surfaces
            .at(SurfaceLevel::Canvas)
            .with_alpha(255)
    );

    let reverted = NorelScope::from_preset(&atmo_dark).merge(&parent);
    let back = resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&reverted));
    assert_eq!(back.preset().style.mode, M::Dark);
    assert_eq!(back.preset().style.colors, atmo_dark.style.colors);
    assert_eq!(back.backdrop(), BackdropCapability::Mica);
    assert!(back.surface_bg(SurfaceLevel::Canvas).a < 255);

    let outer = resolve_scoped_design(&atmo_dark, BackdropCapability::Mica, Some(&parent));
    let radius_only = NorelScope::new().with_radius(6.0);
    let inner = resolve_scoped_design(outer.preset(), outer.backdrop(), Some(&radius_only));
    assert!(inner.is_borrowed());
    assert_eq!(inner.backdrop(), BackdropCapability::Opaque);
    assert_eq!(inner.preset().style.colors, paper_light.style.colors);

    assert_eq!(
        resolve_scoped_backdrop(outer.preset(), &atmo_dark, None, BackdropCapability::Mica),
        BackdropCapability::Opaque
    );
    assert_eq!(
        resolve_scoped_bg(
            (outer.preset(), &atmo_dark),
            None,
            SurfaceLevel::Canvas,
            BackdropCapability::Mica,
        )
        .a,
        255
    );
}

#[test]
fn backdrop_behavior_and_control_scope_invariants_hold() {
    use norel_design::spec::Density;

    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let atmo = DesignPreset::atmosphere(M::Dark, win11);
    let prec = DesignPreset::precision(M::Dark);
    let non_diverging = NorelScope::new()
        .with_density(Density::Compact)
        .with_border(true);

    let mica_non_div = resolve_scoped_design(&atmo, BackdropCapability::Mica, Some(&non_diverging));
    assert_eq!(mica_non_div.backdrop(), BackdropCapability::Mica);
    assert!(mica_non_div.surface_bg(SurfaceLevel::Canvas).a < 255);

    let opaque_host =
        resolve_scoped_design(&atmo, BackdropCapability::Opaque, Some(&non_diverging));
    assert_eq!(opaque_host.backdrop(), BackdropCapability::Opaque);
    assert_eq!(opaque_host.surface_bg(SurfaceLevel::Canvas).a, 255);

    let prec_under_mica = resolve_scoped_design(&prec, BackdropCapability::Mica, None);
    assert!(prec_under_mica.is_borrowed());
    assert_eq!(prec_under_mica.backdrop(), BackdropCapability::Mica);
    assert_eq!(prec_under_mica.surface_bg(SurfaceLevel::Canvas).a, 255);

    let full = NorelScope::from_preset(&prec);
    assert_eq!(control_scope(Some(full)).and_then(|s| s.show_border), None);
    assert_eq!(
        control_scope(Some(non_diverging)).and_then(|s| s.show_border),
        Some(true)
    );
    assert_eq!(control_scope(None), None);
}
