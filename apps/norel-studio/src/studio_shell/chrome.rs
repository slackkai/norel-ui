//! Responsive titlebar chrome helpers for [`super::StudioShell`] with 8-language preset
//! switcher morphing, compact dropdown picker, Code & Contract trigger, and `720x520` zero clipping.

use gpui_kit::component::{IconName, h_flex};
use gpui_kit::{
    Context, Div, InteractiveElement as _, MouseButton, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, px,
};
use norel_design::{DesignPreset, KeyChord, PresetId, ShadowElevation, ShellLayoutKind, ThemeMode};
use norel_ui::{
    NorelButton, NorelKbd, NorelTitlebar, active_backdrop_status, norel_serif_font,
    shadow_box_shadows,
};

use super::StudioShell;
use super::chrome_switcher::{
    SwitcherChrome, render_compact_preset_picker, render_switcher_tab, switcher_outer_bar,
};
use crate::inspector::RightDrawerTab;
use crate::theme_ext::{resolve_specular_rim, specular_rim_overlay};

const FULL_PRESET_BAR_MIN_WIDTH_PX: f32 = 1180.0;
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
                    .aria_label("Toggle navigation sidebar")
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
        let active_preset = self.inspector.config.preset;
        let weak = cx.weak_entity();
        render_compact_preset_picker(preset, active_preset, move |id, window, cx| {
            let _ = weak.update(cx, |this, cx| {
                this.set_preset(id, window, cx);
            });
        })
    }

    fn render_titlebar_trailing(&self, viewport_w: f32, cx: &mut Context<Self>) -> Div {
        let active_mode = self.inspector.config.mode;
        let inspector_open = self.inspector.open;
        let code_active =
            inspector_open && self.inspector.right_tab == RightDrawerTab::CodeAndContract;
        let show_palette_kbd = viewport_w >= PALETTE_KBD_MIN_WIDTH_PX;
        let show_inspector_label = viewport_w >= INSPECTOR_LABEL_MIN_WIDTH_PX;
        let mode_icon = match active_mode {
            ThemeMode::Light => IconName::Sun,
            ThemeMode::Dark | ThemeMode::Oled => IconName::Moon,
        };

        let mut palette_btn = NorelButton::new("titlebar-command-palette")
            .ghost()
            .xsmall()
            .aria_label("Open command palette")
            .icon(IconName::Search)
            .on_click(cx.listener(|this, _, window, cx| {
                this.open_command_palette(window, cx);
            }));
        if show_palette_kbd {
            palette_btn = palette_btn.child(NorelKbd::chord(KeyChord::primary('k')).compact(true));
        }

        let code_btn = NorelButton::new("titlebar-code-contract-toggle")
            .ghost()
            .xsmall()
            .icon(IconName::SquareTerminal)
            .selected(code_active)
            .aria_label("Code & Contract")
            .on_click(cx.listener(|this, _, _window, cx| {
                this.toggle_code_contract(cx);
            }));

        let mut inspector_btn = NorelButton::new("titlebar-inspector-toggle")
            .ghost()
            .xsmall()
            .aria_label("Toggle Inspector")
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
            .child(code_btn)
            .child(inspector_btn)
    }
}
