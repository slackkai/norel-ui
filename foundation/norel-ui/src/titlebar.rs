//! Frameless client-decorated window titlebar synchronized with `norel-design`
//! `PlatformKind::window_controls_side()`, `SpacingTokens::titlebar_height`,
//! `ShellLayoutKind`, and editorial serif typography.

use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    AnyElement, App, Bounds, FontWeight, Hsla, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Pixels, RenderOnce, SharedString, Size, Styled as _, TitlebarOptions,
    Window, WindowBounds, WindowControlArea, WindowDecorations, WindowOptions, div, point,
    prelude::FluentBuilder as _, px, size,
};
use norel_design::pal::WindowControlsSide;
use norel_design::preset::DesignPreset;
use norel_design::spec::{ShellLayoutKind, SurfaceLevel};

use crate::backdrop::map_window_background;
use crate::theme_bridge::{
    active_backdrop_status, active_design_preset, active_surface_bg, color_with_alpha,
    norel_serif_font, rgba_to_hsla,
};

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
        window_background: map_window_background(
            preset.style.resolved_backdrop,
            preset.capabilities.platform,
        ),
        ..Default::default()
    }
}

/// Cross-platform client-decorated titlebar honoring `WindowControlsSide` (`Left`, `Right`, `Hidden`)
/// and adapting height, typography, borders, and translucent backdrop chrome across all 6
/// [`ShellLayoutKind`] worlds.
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

#[derive(Clone, Copy, Debug, PartialEq)]
struct TitlebarChromeSpec {
    surface_level: SurfaceLevel,
    bottom_border_px: f32,
    use_strong_outline: bool,
    title_px: f32,
    subtitle_px: f32,
    title_weight: FontWeight,
    use_serif_title: bool,
    window_btn_w: f32,
    window_icon_px: f32,
    left_pad: f32,
}

const fn titlebar_chrome_spec(
    layout: ShellLayoutKind,
    use_serif_headings: bool,
) -> TitlebarChromeSpec {
    let mut s = TitlebarChromeSpec {
        surface_level: SurfaceLevel::Low,
        bottom_border_px: 0.0,
        use_strong_outline: false,
        title_px: 13.5,
        subtitle_px: 11.5,
        title_weight: FontWeight::SEMIBOLD,
        use_serif_title: use_serif_headings,
        window_btn_w: 44.0,
        window_icon_px: 13.0,
        left_pad: 14.0,
    };
    match layout {
        ShellLayoutKind::DockedGrid => {
            s.bottom_border_px = 1.0;
            s.title_px = 12.0;
            s.subtitle_px = 11.0;
            s.title_weight = FontWeight::BOLD;
            s.window_btn_w = 40.0;
            s.window_icon_px = 12.0;
            s.left_pad = 10.0;
        }
        ShellLayoutKind::TonalBlocks => {}
        ShellLayoutKind::EditorialCanvas => {
            s.surface_level = SurfaceLevel::Canvas;
            s.bottom_border_px = 1.0;
            s.title_px = 15.0;
            s.subtitle_px = 12.0;
            s.use_serif_title = true;
            s.left_pad = 16.0;
        }
        ShellLayoutKind::FloatingIsland => s.title_weight = FontWeight::MEDIUM,
        ShellLayoutKind::HardwareChassis => {
            s.bottom_border_px = 1.0;
            s.use_strong_outline = true;
            s.title_px = 12.5;
            s.subtitle_px = 11.0;
            s.title_weight = FontWeight::BOLD;
            s.window_btn_w = 42.0;
            s.window_icon_px = 12.5;
            s.left_pad = 12.0;
        }
        ShellLayoutKind::SwissGrid => {
            s.surface_level = SurfaceLevel::Canvas;
            s.bottom_border_px = 2.0;
            s.use_strong_outline = true;
            s.title_px = 14.0;
            s.title_weight = FontWeight::EXTRA_BOLD;
        }
    }
    s
}

impl RenderOnce for NorelTitlebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let (effective_backdrop, _) = active_backdrop_status(cx);
        let style = &preset.style;
        let colors = &style.colors;
        let controls_side = preset.interaction.window_controls_side;
        let chrome = titlebar_chrome_spec(style.shell_layout, style.use_serif_headings);

        let bg = rgba_to_hsla(active_surface_bg(chrome.surface_level, cx));
        let fg = rgba_to_hsla(colors.on_surface);
        let muted = rgba_to_hsla(colors.on_surface_muted);
        let border_alpha = if effective_backdrop.is_translucent() {
            style.backdrop_alpha.border_alpha
        } else {
            1.0
        };
        let border_rgb = if chrome.use_strong_outline {
            colors.outline
        } else {
            colors.outline_variant
        };
        let border = color_with_alpha(border_rgb, border_alpha);
        let title_font = chrome.use_serif_title.then(|| norel_serif_font(cx));

        let left_cluster = render_left_cluster(
            self.leading,
            self.title,
            self.subtitle,
            controls_side,
            chrome,
            title_font,
            fg,
            muted,
        );
        let drag_spacer = render_drag_spacer(self.center);
        let right_cluster = render_right_cluster(
            self.trailing,
            controls_side,
            window.is_maximized(),
            chrome,
            &preset,
        );

        div()
            .id("norel-titlebar")
            .flex()
            .items_center()
            .w_full()
            .h(px(style.spacing.titlebar_height))
            .flex_shrink_0()
            .bg(bg)
            .when(chrome.bottom_border_px > 1.5, |this| {
                this.border_b_2().border_color(border)
            })
            .when(
                chrome.bottom_border_px > 0.0 && chrome.bottom_border_px <= 1.5,
                |this| this.border_b_1().border_color(border),
            )
            .child(left_cluster)
            .child(drag_spacer)
            .child(right_cluster)
    }
}

#[allow(clippy::too_many_arguments)]
fn render_left_cluster(
    leading: Option<AnyElement>,
    title: SharedString,
    subtitle: Option<SharedString>,
    controls_side: WindowControlsSide,
    chrome: TitlebarChromeSpec,
    title_font: Option<SharedString>,
    fg: Hsla,
    muted: Hsla,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .min_w(px(0.0))
        .pl(if controls_side == WindowControlsSide::Left {
            px(76.0)
        } else {
            px(chrome.left_pad)
        })
        .when_some(leading, |this, el| this.child(el))
        .child(
            div()
                .text_size(px(chrome.title_px))
                .font_weight(chrome.title_weight)
                .when_some(title_font, |this, family| this.font_family(family))
                .text_color(fg)
                .whitespace_nowrap()
                .child(title),
        )
        .when_some(subtitle, |this, sub| {
            this.child(
                div()
                    .text_size(px(chrome.subtitle_px))
                    .text_color(muted)
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .child(sub),
            )
        })
}

fn render_drag_spacer(center: Option<AnyElement>) -> impl IntoElement {
    div()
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
        .when_some(center, |this, el| this.child(el))
}

fn render_right_cluster(
    trailing: Option<AnyElement>,
    controls_side: WindowControlsSide,
    is_maximized: bool,
    chrome: TitlebarChromeSpec,
    preset: &DesignPreset,
) -> impl IntoElement + use<> {
    div()
        .flex()
        .items_center()
        .h_full()
        .flex_shrink_0()
        .when_some(trailing, |this, el| {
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
            this.child(render_right_window_controls(is_maximized, chrome, preset))
        })
}

#[allow(clippy::too_many_arguments)]
fn caption_button(
    id: &'static str,
    area: WindowControlArea,
    icon: IconName,
    chrome: TitlebarChromeSpec,
    resting_fg: Hsla,
    hover_bg: Hsla,
    hover_fg: Hsla,
    action: fn(&mut Window),
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(chrome.window_btn_w))
        .h_full()
        .cursor_pointer()
        .window_control_area(area)
        .text_color(resting_fg)
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            action(window);
        })
        .child(Icon::new(icon).size(px(chrome.window_icon_px)))
}

fn render_right_window_controls(
    is_maximized: bool,
    chrome: TitlebarChromeSpec,
    preset: &DesignPreset,
) -> impl IntoElement {
    use IconName as Ic;
    use WindowControlArea as Wca;

    let c = &preset.style.colors;
    let rest = rgba_to_hsla(c.on_surface_muted);
    let hfg = rgba_to_hsla(c.on_surface);
    let hbg = color_with_alpha(c.on_surface, preset.feedback.hover_opacity + 0.04);
    let max_ic = if is_maximized {
        Ic::WindowRestore
    } else {
        Ic::WindowMaximize
    };
    let btn = |id, area, ic, bg, fg, act| caption_button(id, area, ic, chrome, rest, bg, fg, act);
    let (cbg, cfg) = (rgba_to_hsla(c.danger), rgba_to_hsla(c.on_danger));
    div()
        .flex()
        .items_center()
        .h_full()
        .child(btn(
            "norel-win-min",
            Wca::Min,
            Ic::WindowMinimize,
            hbg,
            hfg,
            |w| w.minimize_window(),
        ))
        .child(btn("norel-win-max", Wca::Max, max_ic, hbg, hfg, |w| {
            w.zoom_window()
        }))
        .child(btn(
            "norel-win-close",
            Wca::Close,
            Ic::WindowClose,
            cbg,
            cfg,
            |w| w.remove_window(),
        ))
}

#[cfg(test)]
mod tests {
    use norel_design::pal::PlatformCapabilities;
    use norel_design::preset::{DesignPreset, SeedColor};
    use norel_design::spec::ThemeMode;

    use super::*;

    #[test]
    fn six_shell_layouts_produce_distinct_titlebar_chrome_specs() {
        use FontWeight as Fw;
        use SurfaceLevel as Sl;

        let win11 = PlatformCapabilities::windows_runtime(26_100, false, true);
        let atmo = DesignPreset::atmosphere(ThemeMode::Dark, win11);
        let (low, cnv) = (Sl::Low, Sl::Canvas);
        let chk = |p: &DesignPreset, b: f32, st: bool, sf: bool, lv: Sl, tx: f32, w: Fw, h: f32| {
            let c = titlebar_chrome_spec(p.style.shell_layout, p.style.use_serif_headings);
            let got = (
                c.use_strong_outline,
                c.use_serif_title,
                c.surface_level,
                c.title_weight,
            );
            assert_eq!(got, (st, sf, lv, w));
            assert!((c.bottom_border_px - b).abs() < 1e-4 && (c.title_px - tx).abs() < 1e-4);
            assert!((p.style.spacing.titlebar_height - h).abs() < 1e-4);
        };
        let prec = DesignPreset::precision(ThemeMode::Dark);
        let tonal = DesignPreset::tonal(ThemeMode::Dark, SeedColor::Indigo);
        let paper = DesignPreset::paper(ThemeMode::Light);
        let tac = DesignPreset::tactile(ThemeMode::Light);
        let swiss = DesignPreset::swiss(ThemeMode::Light);
        chk(&prec, 1.0, false, false, low, 12.0, Fw::BOLD, 32.0);
        chk(&tonal, 0.0, false, false, low, 13.5, Fw::SEMIBOLD, 42.0);
        chk(&paper, 1.0, false, true, cnv, 15.0, Fw::SEMIBOLD, 44.0);
        chk(&atmo, 0.0, false, false, low, 13.5, Fw::MEDIUM, 40.0);
        chk(&tac, 1.0, true, false, low, 12.5, Fw::BOLD, 38.0);
        chk(&swiss, 2.0, true, false, cnv, 14.0, Fw::EXTRA_BOLD, 40.0);
        assert_eq!(atmo.style.surface_bg_for_backdrop(low, false).a, 255);
        assert!(atmo.style.surface_bg_for_backdrop(low, true).a < 255);
    }
}
