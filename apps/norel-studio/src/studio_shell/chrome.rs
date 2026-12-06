//! Titlebar chrome rendering helpers for [`super::StudioShell`].

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{IconName, Sizable as _, h_flex};
use gpui_kit::{
    Context, Div, FontWeight, InteractiveElement as _, MouseButton, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use norel_design::{DesignPreset, NavStyle, PresetId, ThemeMode};
use norel_ui::{NorelStableSlot, NorelTitlebar, active_backend_badge};

use super::StudioShell;
use crate::theme_ext::{button_radius, color_with_alpha, rgba_hsla};

impl StudioShell {
    pub(super) fn render_titlebar(
        &self,
        preset: &DesignPreset,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> NorelTitlebar {
        let is_expanded_sidebar = matches!(preset.interaction.nav_style, NavStyle::ExpandedSidebar);
        let nav_collapsed = self.effective_nav_collapsed(preset, window);

        let mut titlebar = NorelTitlebar::new("Norel Studio")
            .subtitle(active_backend_badge())
            .center(self.render_preset_pill(preset, cx))
            .trailing(self.render_titlebar_trailing(preset, cx));

        if is_expanded_sidebar {
            titlebar = titlebar.leading(
                Button::new("titlebar-nav-toggle")
                    .ghost()
                    .xsmall()
                    .rounded(button_radius(preset))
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

    fn render_preset_pill(&self, preset: &DesignPreset, cx: &mut Context<Self>) -> Div {
        let colors = &preset.style.colors;
        let active_preset = self.inspector.config.preset;
        let pill_radius = px(preset.style.radius.pill);

        h_flex()
            .p(px(2.0))
            .gap(px(2.0))
            .rounded(pill_radius)
            .bg(rgba_hsla(colors.surfaces.surface_container_high))
            .border_1()
            .border_color(color_with_alpha(colors.outline_variant, 0.5))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(
                PresetId::ALL
                    .into_iter()
                    .enumerate()
                    .map(|(preset_ix, id)| {
                        let selected = active_preset == id;
                        let (bg, fg) = if selected {
                            (rgba_hsla(colors.primary), rgba_hsla(colors.on_primary))
                        } else {
                            (
                                color_with_alpha(colors.surfaces.surface_container_high, 0.0),
                                rgba_hsla(colors.on_surface_muted),
                            )
                        };
                        let label_el = div()
                            .font_weight(if selected {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .whitespace_nowrap()
                            .child(id.label());
                        div()
                            .id(("titlebar-preset", preset_ix))
                            .h(px(22.0))
                            .px(px(12.0))
                            .rounded(pill_radius)
                            .bg(bg)
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .text_size(px(11.5))
                            .text_color(fg)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.set_preset(id, window, cx);
                            }))
                            .child(
                                NorelStableSlot::new(
                                    label_el,
                                    [PresetId::Precision.label(), PresetId::Tonal.label()],
                                )
                                .center()
                                .font_weight(FontWeight::SEMIBOLD),
                            )
                    }),
            )
    }

    fn render_titlebar_trailing(&self, preset: &DesignPreset, cx: &mut Context<Self>) -> Div {
        let active_mode = self.inspector.config.mode;
        let inspector_open = self.inspector.open;
        let mode_icon = match active_mode {
            ThemeMode::Light => IconName::Sun,
            ThemeMode::Dark | ThemeMode::Oled => IconName::Moon,
        };

        h_flex()
            .gap(px(6.0))
            .items_center()
            .child(
                Button::new("titlebar-mode-cycle")
                    .ghost()
                    .xsmall()
                    .rounded(button_radius(preset))
                    .icon(mode_icon)
                    .child(
                        NorelStableSlot::label(
                            active_mode.label(),
                            [
                                ThemeMode::Light.label(),
                                ThemeMode::Dark.label(),
                                ThemeMode::Oled.label(),
                            ],
                        )
                        .start(),
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        let next = this.inspector.config.mode.cycle();
                        this.inspector.config.mode = next;
                        this.apply_config(window, cx);
                    })),
            )
            .child(
                Button::new("titlebar-inspector-toggle")
                    .ghost()
                    .xsmall()
                    .rounded(button_radius(preset))
                    .icon(if inspector_open {
                        IconName::PanelRightClose
                    } else {
                        IconName::PanelRightOpen
                    })
                    .label("Inspector")
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.inspector.open = !this.inspector.open;
                        cx.notify();
                    })),
            )
    }
}
