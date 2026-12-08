//! Responsive titlebar chrome helpers for [`super::StudioShell`] with 6-language preset
//! switcher morphing, `NorelButton` controls, and `720x520` zero-clipping guarantees.

use gpui_kit::component::{IconName, h_flex};
use gpui_kit::{
    Context, Div, FontWeight, InteractiveElement as _, MouseButton, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use norel_design::{DesignPreset, KeyChord, PresetId, ShadowElevation, ShellLayoutKind, ThemeMode};
use norel_ui::{
    NorelButton, NorelKbd, NorelStableSlot, NorelTitlebar, active_backdrop_status,
    norel_serif_font, shadow_box_shadows,
};

use super::StudioShell;
use super::chrome_switcher::{
    SwitcherChrome, render_switcher_tab, style_compact_cycle_btn, switcher_outer_bar,
};
use crate::theme_ext::{resolve_specular_rim, specular_rim_overlay};

const FULL_PRESET_BAR_MIN_WIDTH_PX: f32 = 1040.0;
const PALETTE_KBD_MIN_WIDTH_PX: f32 = 820.0;
const INSPECTOR_LABEL_MIN_WIDTH_PX: f32 = 780.0;

impl StudioShell {
    pub(super) fn render_titlebar(
        &self,
        preset: &DesignPreset,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> NorelTitlebar {
        let viewport_w = f32::from(window.viewport_size().width);
        let wide_bar = viewport_w >= FULL_PRESET_BAR_MIN_WIDTH_PX;
        let supports_collapse = preset.interaction.nav_style.supports_collapse();
        let nav_collapsed = self.effective_nav_collapsed(preset, window);

        let center = if wide_bar {
            self.render_preset_switcher(preset, cx)
        } else {
            self.render_compact_preset_cycle(preset, cx)
        };

        let mut titlebar = NorelTitlebar::new("Norel Studio")
            .center(center)
            .trailing(self.render_titlebar_trailing(viewport_w, cx));

        if supports_collapse {
            titlebar = titlebar.leading(
                NorelButton::new("titlebar-nav-toggle")
                    .ghost()
                    .xsmall()
                    .icon(if nav_collapsed {
                        IconName::PanelLeftOpen
                    } else {
                        IconName::PanelLeftClose
                    })
                    .on_click(cx.listener(move |this, _, _window, cx| {
                        this.nav_collapsed_override = Some(!nav_collapsed);
                        cx.notify();
                    })),
            );
        }

        titlebar
    }

    fn render_preset_switcher(&self, preset: &DesignPreset, cx: &mut Context<Self>) -> Div {
        let style = &preset.style;
        let translucent = active_backdrop_status(cx).0.is_translucent();
        let layout = style.shell_layout;
        let chrome = SwitcherChrome {
            layout,
            translucent,
            rim: resolve_specular_rim(style),
            shadows: shadow_box_shadows(ShadowElevation::Subtle, style.mode.is_dark()),
            serif: (layout == ShellLayoutKind::EditorialCanvas).then(|| norel_serif_font(cx)),
        };

        let mut bar = switcher_outer_bar(preset, &chrome)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

        for (ix, id) in PresetId::ALL.into_iter().enumerate() {
            let selected = self.inspector.config.preset == id;
            let tab = render_switcher_tab(ix, id, selected, preset, &chrome).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.set_preset(id, window, cx);
                },
            ));
            bar = bar.child(tab);
        }

        if layout == ShellLayoutKind::FloatingIsland {
            bar = bar.child(specular_rim_overlay(9.0, chrome.rim));
        }
        bar
    }

    fn render_compact_preset_cycle(&self, preset: &DesignPreset, cx: &mut Context<Self>) -> Div {
        let style = &preset.style;
        let active_preset = self.inspector.config.preset;
        let translucent = active_backdrop_status(cx).0.is_translucent();
        let all_labels = PresetId::ALL.map(PresetId::label);

        let mut label_el = div()
            .font_weight(FontWeight::SEMIBOLD)
            .whitespace_nowrap()
            .child(active_preset.label());
        if style.shell_layout == ShellLayoutKind::EditorialCanvas {
            label_el = label_el.font_family(norel_serif_font(cx));
        }

        let slot = NorelStableSlot::new(label_el, all_labels)
            .center()
            .font_weight(FontWeight::SEMIBOLD);

        let btn = div()
            .id("titlebar-preset-cycle")
            .h(px(23.0))
            .px(px(10.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_size(px(11.5))
            .on_click(cx.listener(|this, _, window, cx| {
                this.cycle_preset(window, cx);
            }));

        let styled = style_compact_cycle_btn(btn, slot, preset, translucent);
        h_flex()
            .items_center()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(styled)
    }

    fn render_titlebar_trailing(&self, viewport_w: f32, cx: &mut Context<Self>) -> Div {
        let active_mode = self.inspector.config.mode;
        let inspector_open = self.inspector.open;
        let show_palette_kbd = viewport_w >= PALETTE_KBD_MIN_WIDTH_PX;
        let show_inspector_label = viewport_w >= INSPECTOR_LABEL_MIN_WIDTH_PX;
        let mode_icon = match active_mode {
            ThemeMode::Light => IconName::Sun,
            ThemeMode::Dark | ThemeMode::Oled => IconName::Moon,
        };

        let mut palette_btn = NorelButton::new("titlebar-command-palette")
            .ghost()
            .xsmall()
            .icon(IconName::Search)
            .on_click(cx.listener(|this, _, window, cx| {
                this.open_command_palette(window, cx);
            }));
        if show_palette_kbd {
            palette_btn = palette_btn.child(NorelKbd::chord(KeyChord::primary('k')).compact(true));
        }

        let mut inspector_btn = NorelButton::new("titlebar-inspector-toggle")
            .ghost()
            .xsmall()
            .icon(if inspector_open {
                IconName::PanelRightClose
            } else {
                IconName::PanelRightOpen
            })
            .on_click(cx.listener(|this, _, _window, cx| {
                this.toggle_inspector(cx);
            }));
        if show_inspector_label {
            inspector_btn = inspector_btn.label("Inspector");
        }

        h_flex()
            .gap(px(4.0))
            .items_center()
            .child(palette_btn)
            .child(
                NorelButton::new("titlebar-mode-cycle")
                    .ghost()
                    .xsmall()
                    .icon(mode_icon)
                    .stable_label(
                        active_mode.label(),
                        [
                            ThemeMode::Light.label(),
                            ThemeMode::Dark.label(),
                            ThemeMode::Oled.label(),
                        ],
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.cycle_theme_mode(window, cx);
                    })),
            )
            .child(inspector_btn)
    }
}
