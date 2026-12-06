//! Frameless client-decorated window titlebar synchronized with `norel-design`
//! `PlatformKind::window_controls_side()` and `SpacingTokens::titlebar_height`.

use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    AnyElement, App, Bounds, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _,
    Pixels, RenderOnce, SharedString, Size, Styled as _, TitlebarOptions, Window,
    WindowBackgroundAppearance, WindowBounds, WindowControlArea, WindowDecorations, WindowOptions,
    div, point, prelude::FluentBuilder as _, px, size,
};
use norel_design::pal::WindowControlsSide;
use norel_design::preset::DesignPreset;
use norel_design::spec::SurfacePolicy;

use crate::theme_bridge::{active_design_preset, color_with_alpha, rgba_to_hsla};

/// Builds frameless client-decorated [`WindowOptions`] sized to `window_size` and aligned
/// with `preset.style.spacing.titlebar_height`.
#[must_use]
pub fn frameless_window_options(
    title: impl Into<SharedString>,
    preset: &DesignPreset,
    window_size: Size<Pixels>,
    cx: &App,
) -> WindowOptions {
    let traffic_y = ((preset.style.spacing.titlebar_height - 12.0) * 0.5).max(8.0);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            window_size,
            cx,
        ))),
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(12.0), px(traffic_y))),
        }),
        window_decorations: Some(WindowDecorations::Client),
        window_min_size: Some(size(px(720.0), px(520.0))),
        window_background: WindowBackgroundAppearance::Opaque,
        ..Default::default()
    }
}

/// Cross-platform client-decorated titlebar honoring `WindowControlsSide` (`Left`, `Right`, `Hidden`)
/// and adapting height/borders between `Precision` (`36px`, hairline) and `Tonal` (`42px`, borderless).
#[derive(IntoElement)]
pub struct NorelTitlebar {
    title: SharedString,
    subtitle: Option<SharedString>,
    leading: Option<AnyElement>,
    center: Option<AnyElement>,
    trailing: Option<AnyElement>,
}

impl NorelTitlebar {
    /// Creates a new titlebar displaying `title`.
    #[must_use]
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            leading: None,
            center: None,
            trailing: None,
        }
    }

    /// Optional muted subtitle rendered beside the title.
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Optional custom element placed at the left edge (after macOS traffic lights when present).
    #[must_use]
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// Optional custom element centered in the titlebar.
    #[must_use]
    pub fn center(mut self, element: impl IntoElement) -> Self {
        self.center = Some(element.into_any_element());
        self
    }

    /// Optional custom element placed immediately before the right-hand caption buttons.
    #[must_use]
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }
}

impl RenderOnce for NorelTitlebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let style = &preset.style;
        let colors = &style.colors;
        let controls_side = preset.interaction.window_controls_side;

        let height = px(style.spacing.titlebar_height);
        let bg = rgba_to_hsla(colors.surfaces.surface_container_low);
        let fg = rgba_to_hsla(colors.on_surface);
        let muted = rgba_to_hsla(colors.on_surface_muted);
        let border = rgba_to_hsla(colors.outline_variant);
        let show_border = matches!(style.surface_policy, SurfacePolicy::Hairline);
        let is_maximized = window.is_maximized();

        let left_cluster = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .min_w(px(0.0))
            .pl(if controls_side == WindowControlsSide::Left {
                px(76.0)
            } else {
                px(12.0)
            })
            .when_some(self.leading, |this, el| this.child(el))
            .child(
                div()
                    .text_size(px(12.5))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .whitespace_nowrap()
                    .child(self.title),
            )
            .when_some(self.subtitle, |this, sub| {
                this.child(
                    div()
                        .text_size(px(11.5))
                        .text_color(muted)
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(sub),
                )
            });

        let drag_spacer = div()
            .id("norel-titlebar-drag")
            .flex_1()
            .min_w(px(16.0))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .window_control_area(WindowControlArea::Drag)
            .on_mouse_down(MouseButton::Left, |event, window, _| {
                if event.click_count >= 2 {
                    window.zoom_window();
                }
            })
            .when_some(self.center, |this, el| this.child(el));

        let right_cluster = div()
            .flex()
            .items_center()
            .h_full()
            .flex_shrink_0()
            .when_some(self.trailing, |this, el| {
                this.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .pr(px(8.0))
                        .child(el),
                )
            })
            .when(controls_side == WindowControlsSide::Right, |this| {
                this.child(render_right_window_controls(is_maximized, &preset))
            });

        div()
            .id("norel-titlebar")
            .flex()
            .items_center()
            .w_full()
            .h(height)
            .flex_shrink_0()
            .bg(bg)
            .when(show_border, |this| this.border_b_1().border_color(border))
            .child(left_cluster)
            .child(drag_spacer)
            .child(right_cluster)
    }
}

fn render_right_window_controls(is_maximized: bool, preset: &DesignPreset) -> impl IntoElement {
    let colors = &preset.style.colors;
    let resting_fg = rgba_to_hsla(colors.on_surface_muted);
    let hover_fg = rgba_to_hsla(colors.on_surface);
    let hover_bg = color_with_alpha(colors.on_surface, preset.feedback.hover_opacity + 0.04);
    let danger_bg = rgba_to_hsla(colors.danger);
    let danger_fg = rgba_to_hsla(colors.on_danger);
    let btn_w = px(44.0);

    let min_btn = div()
        .id("norel-win-min")
        .flex()
        .items_center()
        .justify_center()
        .w(btn_w)
        .h_full()
        .cursor_pointer()
        .window_control_area(WindowControlArea::Min)
        .text_color(resting_fg)
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            cx.stop_propagation();
            window.minimize_window();
        })
        .child(Icon::new(IconName::WindowMinimize).size(px(13.0)));

    let max_icon = if is_maximized {
        IconName::WindowRestore
    } else {
        IconName::WindowMaximize
    };
    let max_btn = div()
        .id("norel-win-max")
        .flex()
        .items_center()
        .justify_center()
        .w(btn_w)
        .h_full()
        .cursor_pointer()
        .window_control_area(WindowControlArea::Max)
        .text_color(resting_fg)
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            cx.stop_propagation();
            window.zoom_window();
        })
        .child(Icon::new(max_icon).size(px(13.0)));

    let close_btn = div()
        .id("norel-win-close")
        .flex()
        .items_center()
        .justify_center()
        .w(btn_w)
        .h_full()
        .cursor_pointer()
        .window_control_area(WindowControlArea::Close)
        .text_color(resting_fg)
        .hover(move |s| s.bg(danger_bg).text_color(danger_fg))
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            cx.stop_propagation();
            window.remove_window();
        })
        .child(Icon::new(IconName::WindowClose).size(px(13.0)));

    div()
        .flex()
        .items_center()
        .h_full()
        .child(min_btn)
        .child(max_btn)
        .child(close_btn)
}
