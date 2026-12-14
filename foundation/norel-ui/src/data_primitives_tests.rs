use gpui_kit::{FontWeight, SharedUri, px};
use norel_design::color::RgbaColor;
use norel_design::pal::BackdropCapability;
use norel_design::preset::DesignPreset;
use norel_design::spec::ThemeMode;

use super::*;
use crate::scope::resolve_scoped_design;

#[test]
fn avatar_initials_handles_latin_unicode_cjk_and_empty_inputs() {
    assert_eq!(avatar_initials("Ada Lovelace"), "AL");
    assert_eq!(avatar_initials("  dieter   rams  "), "DR");
    assert_eq!(avatar_initials("John von Neumann"), "JN");
    assert_eq!(avatar_initials("norel"), "NO");
    assert_eq!(avatar_initials("élan"), "ÉL");
    assert_eq!(avatar_initials("X"), "X");
    assert_eq!(avatar_initials("林清玄"), "林");
    assert_eq!(avatar_initials("张 三"), "张三");
    assert_eq!(avatar_initials(""), "?");
    assert_eq!(avatar_initials("   \t\n  "), "?");

    let av = NorelAvatar::new("Ada Lovelace")
        .size(AvatarSize::Large)
        .status(AvatarStatus::Online);
    assert_eq!(av.size, AvatarSize::Large);
    assert_eq!(av.status, Some(AvatarStatus::Online));
    assert!((AvatarSize::XSmall.pixels() - 22.0).abs() < 1e-5);
    assert!((AvatarSize::Large.pixels() - 48.0).abs() < 1e-5);
}

#[test]
fn image_avatar_never_requests_or_applies_font_while_initials_respect_styled_overrides() {
    let empty = StyleRefinement::default();
    assert!(!avatar_needs_heading_font(true, &empty));
    assert!(avatar_needs_heading_font(false, &empty));

    let mut custom_font_style = StyleRefinement::default();
    custom_font_style.text.font_family = Some(SharedString::from("CustomSans"));
    assert!(!avatar_needs_heading_font(false, &custom_font_style));

    let dark = DesignPreset::precision(ThemeMode::Dark);
    let visual = resolve_avatar_visual(&dark.style, NorelScope::new(), BackdropCapability::Opaque);

    let mut img_avatar = NorelAvatar::new("Ada Lovelace")
        .image(SharedUri::from("https://example.com/a.png"))
        .build_element(visual.clone(), None, Some(SharedString::from("Georgia")));
    let img_style = img_avatar.style();
    assert_eq!(img_style.text.font_family, None);
    assert_eq!(img_style.text.font_size, None);
    assert_eq!(img_style.text.font_weight, None);

    let custom_bg = rgba_to_hsla(RgbaColor::from_hex(0x10_20_30));
    let custom_fg = rgba_to_hsla(RgbaColor::from_hex(0xFA_FB_FC));
    let mut initials_avatar = NorelAvatar::new("Ada Lovelace")
        .bg(custom_bg)
        .text_color(custom_fg)
        .font_family("CustomSans")
        .font_weight(FontWeight::BOLD)
        .build_element(visual, None, Some(SharedString::from("Georgia")));
    let st = initials_avatar.style();
    assert_eq!(st.background, Some(custom_bg.into()));
    assert_eq!(st.text.color, Some(custom_fg));
    assert_eq!(st.text.font_family.as_deref(), Some("CustomSans"));
    assert_eq!(st.text.font_weight, Some(FontWeight::BOLD));
}

#[test]
fn avatar_status_dot_and_visual_follow_scoped_dark_and_oled_mode_on_light_host() {
    let light_host = DesignPreset::precision(ThemeMode::Light);
    for target_mode in [ThemeMode::Dark, ThemeMode::Oled] {
        let expected = DesignPreset::precision(target_mode);
        let scope = NorelScope::new().with_mode(target_mode);
        let resolved = resolve_scoped_design(&light_host, BackdropCapability::Opaque, Some(&scope));
        assert!(!resolved.is_borrowed());
        let style = &resolved.preset().style;
        let visual = resolve_avatar_visual(style, scope, resolved.backdrop());
        assert_eq!(visual.fg, rgba_to_hsla(expected.style.colors.on_surface));
        assert_ne!(visual.fg, rgba_to_hsla(light_host.style.colors.on_surface));
        assert_eq!(
            visual.bg,
            rgba_to_hsla(expected.style.colors.surfaces.surface_container_high)
        );
        assert_ne!(
            visual.bg,
            rgba_to_hsla(light_host.style.colors.surfaces.surface_container_high)
        );

        let mut dot = render_avatar_status_dot(
            AvatarStatus::Online,
            AvatarSize::Medium,
            visual.status_radius_px,
            &style.colors,
        );
        let dot_style = dot.style();
        assert_eq!(
            dot_style.background,
            Some(rgba_to_hsla(expected.style.colors.success).into())
        );
        assert_eq!(
            dot_style.border_color,
            Some(rgba_to_hsla(expected.style.colors.surfaces.surface))
        );
        assert_eq!(dot_style.size.width, Some(px(10.0).into()));
    }
}
