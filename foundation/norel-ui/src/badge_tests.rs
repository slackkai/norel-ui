//! Behavioral unit tests for [`crate::badge`] layout, truncation, focus, a11y, and scoping.

use gpui_kit::{
    Keystroke, Length, Modifiers, Overflow, TextOverflow, Toggled, WhiteSpace, px, relative,
};
use norel_design::color::RgbaColor;
use norel_design::pal::PlatformCapabilities;
use norel_design::preset::DesignPreset;
use norel_design::spec::{NorelScope, ThemeMode};

use super::*;
use crate::scope::{control_scope, resolve_scoped_design};

fn key(name: &str, modifiers: Modifiers) -> Keystroke {
    Keystroke {
        modifiers,
        key: name.to_string(),
        key_char: None,
    }
}

#[test]
fn badge_variants_and_builders_preserve_contract() {
    assert_eq!(NorelBadgeVariant::ALL.len(), 6);
    for v in NorelBadgeVariant::ALL {
        assert!(!v.label().is_empty());
    }
    let b = NorelBadge::new("Healthy")
        .success()
        .small()
        .dot(true)
        .icon(IconName::CircleCheck);
    assert_eq!(b.variant, NorelBadgeVariant::Success);
    assert_eq!(b.size, NorelBadgeSize::Small);
    assert!(b.dot && b.icon.is_some());

    let chip = NorelChip::new("chip-rust", "Rust")
        .icon(IconName::Check)
        .selected(true)
        .variant(NorelBadgeVariant::Primary)
        .disabled(false);
    assert!(chip.selected && !chip.disabled && chip.icon.is_some());
    assert_eq!(chip.variant, NorelBadgeVariant::Primary);
}

#[test]
fn truncating_label_and_outer_shells_allow_constrained_shrinking_without_forcing_expansion() {
    let mut label = render_truncating_label(SharedString::from("超长中文标签用于验证受限宽度截断"));
    let ls = label.style();
    assert_eq!(ls.min_size.width, Some(Length::Definite(px(0.0).into())));
    assert_eq!(ls.max_size.width, Some(Length::Definite(relative(1.0))));
    assert_eq!(ls.overflow.x, Some(Overflow::Hidden));
    assert_eq!(ls.overflow.y, Some(Overflow::Hidden));
    assert_eq!(ls.text.white_space, Some(WhiteSpace::Nowrap));
    assert!(matches!(
        ls.text.text_overflow,
        Some(TextOverflow::Truncate(_))
    ));
    // Natural size for short labels: neither forced to grow nor locked against shrinking.
    assert_eq!(ls.flex_grow, None);
    assert_eq!(ls.flex_shrink, None);
    assert_eq!(ls.size.width, None);

    let preset = DesignPreset::precision(ThemeMode::Dark);
    let paint = resolve_badge_paint(
        NorelBadgeVariant::Success,
        false,
        false,
        &preset.style,
        None,
    );
    let mut badge_el = NorelBadge::new("超长中文状态标签")
        .success()
        .dot(true)
        .icon(IconName::CircleCheck)
        .build_element(paint.clone());
    let bs = badge_el.style();
    assert_eq!(bs.min_size.width, Some(Length::Definite(px(0.0).into())));
    assert_eq!(bs.max_size.width, Some(Length::Definite(relative(1.0))));
    assert_eq!(bs.flex_shrink, None);
    assert_eq!(bs.flex_grow, None);
    assert_eq!(bs.size.width, None);
    assert_eq!(bs.overflow.x, None);

    let mut chip_layer = NorelFeedbackLayer::new("chip-shell");
    let host_empty = StyleRefinement::default();
    NorelChip::apply_chip_shell_style(&mut chip_layer, &paint, true, false, &host_empty);
    let cs = chip_layer.style();
    assert_eq!(cs.min_size.width, Some(Length::Definite(px(0.0).into())));
    assert_eq!(cs.max_size.width, Some(Length::Definite(relative(1.0))));
    assert_eq!(cs.flex_shrink, None);
    assert_eq!(cs.flex_grow, None);
    assert_eq!(cs.size.width, None);
    assert_eq!(cs.padding.left, Some(px(10.0).into()));
    assert_eq!(cs.padding.right, Some(px(5.0).into()));
    assert_eq!(cs.overflow.x, None);
}

#[test]
fn host_explicit_styled_overrides_are_preserved_on_badge_and_chip() {
    let preset = DesignPreset::tonal(ThemeMode::Light, norel_design::preset::SeedColor::Indigo);
    let paint = resolve_badge_paint(
        NorelBadgeVariant::Primary,
        false,
        false,
        &preset.style,
        None,
    );
    let custom_bg = crate::theme_bridge::rgba_to_hsla(RgbaColor::from_hex(0x11_22_33));
    let custom_fg = crate::theme_bridge::rgba_to_hsla(RgbaColor::from_hex(0xEE_FF_FF));

    let mut badge = NorelBadge::new("Tag")
        .primary()
        .w(px(140.0))
        .max_w(px(120.0))
        .flex_shrink_0()
        .bg(custom_bg)
        .text_color(custom_fg)
        .rounded(px(4.0))
        .build_element(paint.clone());
    let bs = badge.style();
    assert_eq!(bs.size.width, Some(Length::Definite(px(140.0).into())));
    assert_eq!(bs.max_size.width, Some(Length::Definite(px(120.0).into())));
    assert_eq!(bs.flex_shrink, Some(0.0));
    assert_eq!(bs.text.color, Some(custom_fg));
    assert_eq!(bs.corner_radii.top_left, Some(px(4.0).into()));

    let chip = NorelChip::new("chip-host", "标签")
        .w(px(160.0))
        .max_w(px(130.0))
        .flex_shrink_0()
        .rounded(px(3.0))
        .text_color(custom_fg)
        .pr(px(14.0));
    assert!(has_explicit_corner_radii(&chip.style));

    let mut chip_layer = NorelFeedbackLayer::new("chip-host");
    NorelChip::apply_chip_shell_style(&mut chip_layer, &paint, true, false, &chip.style);
    let cs = chip_layer.style();
    assert_eq!(cs.size.width, Some(Length::Definite(px(160.0).into())));
    assert_eq!(cs.max_size.width, Some(Length::Definite(px(130.0).into())));
    assert_eq!(cs.flex_shrink, Some(0.0));
    assert_eq!(cs.corner_radii.top_left, Some(px(3.0).into()));
    assert_eq!(cs.text.color, Some(custom_fg));
    assert_eq!(cs.padding.right, Some(px(14.0).into()));
}

#[test]
fn chip_interaction_plan_guards_disabled_and_separates_click_remove_and_focus() {
    // Selectable + removable enabled chip.
    let both = resolve_chip_interaction(false, true, true, true);
    assert!(both.clickable && both.removable && both.focusable && both.press_feedback);
    assert_eq!(both.toggled, Some(Toggled::True));

    // Remove-only enabled chip: focusable for Backspace/Delete, no body click press feedback.
    let remove_only = resolve_chip_interaction(false, false, false, true);
    assert!(!remove_only.clickable && remove_only.removable);
    assert!(remove_only.focusable && !remove_only.press_feedback);
    assert_eq!(remove_only.toggled, None);

    // Click-only unselected chip.
    let click_only = resolve_chip_interaction(false, false, true, false);
    assert!(click_only.clickable && !click_only.removable);
    assert!(click_only.focusable && click_only.press_feedback);
    assert_eq!(click_only.toggled, Some(Toggled::False));

    // Static display chip.
    let inert = resolve_chip_interaction(false, false, false, false);
    assert!(!inert.clickable && !inert.removable && !inert.focusable && !inert.press_feedback);
    assert_eq!(inert.toggled, None);

    // Disabled chip never allows click, remove, focus, or press feedback even with both handlers.
    let disabled = resolve_chip_interaction(true, true, true, true);
    assert!(!disabled.clickable && !disabled.removable);
    assert!(!disabled.focusable && !disabled.press_feedback);
    assert_eq!(disabled.toggled, Some(Toggled::True));
}

#[test]
fn chip_a11y_names_preserve_full_untruncated_text_and_key_remove_filters_modifiers() {
    let long_cjk = SharedString::from("超长中文筛选条件：生产环境高优先级告警");
    assert_eq!(chip_a11y_label(&long_cjk, None), long_cjk);
    assert_eq!(
        chip_remove_a11y_label(&long_cjk, None).as_ref(),
        "Remove 超长中文筛选条件：生产环境高优先级告警"
    );

    let explicit = SharedString::from("Filter by production alerts");
    assert_eq!(chip_a11y_label(&long_cjk, Some(&explicit)), explicit);
    assert_eq!(
        chip_remove_a11y_label(&SharedString::from("   "), Some(&explicit)).as_ref(),
        "Remove Filter by production alerts"
    );
    assert_eq!(
        chip_remove_a11y_label(&SharedString::from(""), None).as_ref(),
        "Remove chip"
    );

    let none = Modifiers::none();
    let ctrl = Modifiers {
        control: true,
        ..Modifiers::none()
    };
    let shift = Modifiers {
        shift: true,
        ..Modifiers::none()
    };
    assert!(is_chip_remove_key(&key("backspace", none), false));
    assert!(is_chip_remove_key(&key("delete", none), false));
    assert!(!is_chip_remove_key(&key("backspace", none), true));
    assert!(!is_chip_remove_key(&key("backspace", ctrl), false));
    assert!(!is_chip_remove_key(&key("delete", shift), false));
    assert!(!is_chip_remove_key(&key("enter", none), false));
    assert!(!is_chip_remove_key(&key("space", none), false));
}

#[test]
fn scoped_resolution_borrows_without_clone_and_preserves_control_scope_semantics() {
    let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
    let global = DesignPreset::atmosphere(ThemeMode::Dark, win11);
    let tonal_light =
        DesignPreset::tonal(ThemeMode::Light, norel_design::preset::SeedColor::Indigo);
    let bd = global.style.resolved_backdrop;

    // Absent or non-mutating scope borrows the global preset without cloning.
    let accent_only = NorelScope::new()
        .with_accent(RgbaColor::from_hex(0x0E_A5_E9))
        .with_radius(6.0);
    assert!(resolve_scoped_design(&global, bd, None).is_borrowed());
    assert!(resolve_scoped_design(&global, bd, Some(&accent_only)).is_borrowed());

    // Full-preset scope strips inherited card `show_border` via `control_scope`, keeping tonal
    // neutral badges borderless, while explicit partial `with_border(true)` still forces a border.
    let full_tonal = NorelScope::from_preset(&tonal_light);
    assert_eq!(full_tonal.show_border, Some(false));
    let resolved_full = resolve_scoped_design(&global, bd, Some(&full_tonal));
    let tonal_neutral = resolve_badge_paint(
        NorelBadgeVariant::Neutral,
        false,
        false,
        &resolved_full.preset().style,
        control_scope(Some(full_tonal)).as_ref(),
    );
    assert!(tonal_neutral.border.is_none());

    let explicit_border = NorelScope::new().with_border(true);
    let tonal_explicit = resolve_badge_paint(
        NorelBadgeVariant::Neutral,
        false,
        false,
        &tonal_light.style,
        control_scope(Some(explicit_border)).as_ref(),
    );
    assert!(tonal_explicit.border.is_some());
}
