//! Setting row and control renderers for [`super::SettingsPattern`].

use gpui_kit::component::button::Button;
use gpui_kit::component::input::Input;
use gpui_kit::component::slider::Slider;
use gpui_kit::component::{Icon, IconName, Sizable as _};
use gpui_kit::{
    AnyElement, Context, Div, FontWeight, Hsla, IntoElement, ParentElement as _, SharedString,
    Styled as _, div, prelude::FluentBuilder as _, px,
};
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfaceLevel;

use super::settings::SettingsPattern;
use super::settings_data::{SettingDescriptor, SettingId, SettingKind};
use crate::segmented::{NorelSegmentItem, NorelSegmentedControl};
use crate::stable_slot::NorelStableSlot;
use crate::surface::NorelSurface;
use crate::switch::NorelSwitch;
use crate::theme_bridge::{color_with_alpha, density_control_size, norel_mono_font, rgba_to_hsla};

/// Renders the Structural Inset Framed card holding all matching setting rows.
pub(super) fn render_settings_card(
    pattern: &SettingsPattern,
    items: &[&'static SettingDescriptor],
    show_category_badges: bool,
    preset: &DesignPreset,
    cx: &mut Context<SettingsPattern>,
) -> impl IntoElement + use<> {
    if items.is_empty() {
        return render_empty_state(preset, cx).into_any_element();
    }

    let mono = norel_mono_font(cx);
    let divider = color_with_alpha(preset.style.colors.outline_variant, 0.55);
    let mut rows: Vec<AnyElement> = Vec::with_capacity(items.len() * 2);

    for (ix, &desc) in items.iter().enumerate() {
        if ix > 0 {
            rows.push(div().mx(px(14.0)).h(px(1.0)).bg(divider).into_any_element());
        }
        rows.push(
            render_setting_row(pattern, desc, show_category_badges, preset, &mono, cx)
                .into_any_element(),
        );
    }

    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .w_full()
        .min_w(px(0.0))
        .py(px(6.0))
        .flex()
        .flex_col()
        .children(rows)
        .into_any_element()
}

fn render_empty_state(
    preset: &DesignPreset,
    cx: &mut Context<SettingsPattern>,
) -> impl IntoElement + use<> {
    let c = &preset.style.colors;
    NorelSurface::new(SurfaceLevel::Default)
        .card()
        .w_full()
        .p(px(24.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .child(
            Icon::new(IconName::Search)
                .size(px(20.0))
                .text_color(rgba_to_hsla(c.on_surface_muted)),
        )
        .child(
            div()
                .text_size(px(preset.style.typography.body_px))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_to_hsla(c.on_surface))
                .child("No matching settings found"),
        )
        .child(
            div()
                .text_size(px(preset.style.typography.caption_px))
                .text_color(rgba_to_hsla(c.on_surface_muted))
                .child("Try English or 中文 terms: proxy, 代理, zoom, 自动保存, 快捷键."),
        )
        .child(
            Button::new("settings-empty-clear")
                .with_size(density_control_size(preset.style.density))
                .outline()
                .icon(IconName::Close)
                .label("Clear Search")
                .on_click(cx.listener(|this, _, window, cx| this.clear_search(window, cx))),
        )
}

fn render_setting_row(
    pattern: &SettingsPattern,
    desc: &'static SettingDescriptor,
    show_cat_badge: bool,
    preset: &DesignPreset,
    mono: &SharedString,
    cx: &mut Context<SettingsPattern>,
) -> impl IntoElement + use<> {
    let c = &preset.style.colors;
    let is_dirty = pattern.is_setting_dirty(desc.id);
    let r_sm = preset.style.radius.sm;

    let label_col = div()
        .flex_1()
        .min_w(px(180.0))
        .flex()
        .flex_col()
        .gap(px(3.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(preset.style.typography.body_px))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgba_to_hsla(c.on_surface))
                        .child(desc.title),
                )
                .when(show_cat_badge, |this| {
                    this.child(render_tag(
                        desc.category.label(),
                        rgba_to_hsla(c.secondary_container),
                        rgba_to_hsla(c.on_secondary_container),
                        r_sm,
                    ))
                })
                .child(
                    render_tag(
                        "Modified",
                        rgba_to_hsla(c.primary_container),
                        rgba_to_hsla(c.on_primary_container),
                        r_sm,
                    )
                    .opacity(if is_dirty { 1.0 } else { 0.0 }),
                ),
        )
        .child(
            div()
                .text_size(px(preset.style.typography.caption_px))
                .text_color(rgba_to_hsla(c.on_surface_muted))
                .child(desc.description),
        );

    div()
        .w_full()
        .min_w(px(0.0))
        .px(px(14.0))
        .py(px(12.0))
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(label_col)
        .child(render_setting_control(pattern, desc, preset, mono, cx))
}

fn render_tag(text: &'static str, bg: Hsla, fg: Hsla, radius: f32) -> Div {
    div()
        .px(px(6.0))
        .py(px(1.0))
        .rounded(px(radius))
        .bg(bg)
        .text_size(px(10.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .whitespace_nowrap()
        .child(text)
}

fn render_setting_control(
    pattern: &SettingsPattern,
    desc: &'static SettingDescriptor,
    preset: &DesignPreset,
    mono: &SharedString,
    cx: &mut Context<SettingsPattern>,
) -> AnyElement {
    let id = desc.id;
    match desc.kind {
        SettingKind::Toggle => {
            let entity = cx.entity();
            NorelSwitch::new(("settings-switch", id.index()))
                .checked(pattern.bool_value(id))
                .on_change(move |next, _, window, cx| {
                    entity.update(cx, |this, cx| this.on_toggle(id, next, window, cx))
                })
                .into_any_element()
        }
        SettingKind::Choice { options } => {
            render_choice_group(id, options, pattern.choice_value(id), cx).into_any_element()
        }
        SettingKind::Slider {
            unit, max_sample, ..
        } => render_slider_control(pattern, id, unit, max_sample, preset, mono).into_any_element(),
        SettingKind::Text { .. } => {
            let ctrl_size = density_control_size(preset.style.density);
            pattern.text_input_entity(id).map_or_else(
                || div().into_any_element(),
                |input| {
                    div()
                        .flex_1()
                        .min_w(px(180.0))
                        .max_w(px(280.0))
                        .child(Input::new(input).with_size(ctrl_size).cleanable(true))
                        .into_any_element()
                },
            )
        }
    }
}

fn render_choice_group(
    id: SettingId,
    options: &'static [&'static str],
    active_ix: usize,
    cx: &mut Context<SettingsPattern>,
) -> impl IntoElement + use<> {
    let items: Vec<NorelSegmentItem> = options
        .iter()
        .enumerate()
        .map(|(ix, &label)| NorelSegmentItem::new(ix.to_string(), label))
        .collect();
    let selected = active_ix.min(options.len().saturating_sub(1)).to_string();

    NorelSegmentedControl::new(("settings-choice-seg", id.index()), items, selected)
        .full_width(false)
        .on_change(cx.listener(move |this, value: &SharedString, window, cx| {
            if let Ok(opt_ix) = value.as_ref().parse::<usize>() {
                this.on_choice(id, opt_ix, window, cx);
            }
        }))
}

fn render_slider_control(
    pattern: &SettingsPattern,
    id: SettingId,
    unit: &'static str,
    max_sample: &'static str,
    preset: &DesignPreset,
    mono: &SharedString,
) -> impl IntoElement + use<> {
    let val = pattern.number_value(id);
    div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .flex_1()
        .min_w(px(180.0))
        .max_w(px(280.0))
        .when_some(pattern.slider_entity(id), |this, slider| {
            this.child(
                div()
                    .flex_1()
                    .min_w(px(100.0))
                    .py(px(4.0))
                    .child(Slider::new(slider)),
            )
        })
        .child(
            NorelStableSlot::label(format!("{val:.0}{unit}"), [max_sample])
                .end()
                .font_family(mono.clone())
                .text_size(px(preset.style.typography.mono_px))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_to_hsla(preset.style.colors.primary)),
        )
}
