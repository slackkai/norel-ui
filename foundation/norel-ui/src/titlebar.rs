//! Frameless client-decorated window titlebar synchronized with `norel-design`
//! `PlatformKind::window_controls_side()`, `SpacingTokens::titlebar_height`,
//! `ShellLayoutKind`, and editorial serif typography.

use std::rc::Rc;

use gpui_kit::component::{Icon, IconName};
use gpui_kit::{
    AnyElement, App, Bounds, Hsla, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, Size,
    StatefulInteractiveElement as _, Styled as _, TitlebarOptions, Window, WindowBounds,
    WindowControlArea, WindowDecorations, WindowOptions, div, point, prelude::FluentBuilder as _,
    px, size,
};
use norel_design::pal::WindowControlsSide;
use norel_design::preset::DesignPreset;

use crate::a11y_focus::A11yProps;
use crate::backdrop::map_window_background;
use crate::desktop::window_close::request_window_close;
use crate::theme_bridge::{
    active_surface_bg, color_with_alpha, norel_serif_font, rgba_to_hsla, with_active_design_state,
};
use crate::titlebar_style::{TitlebarChromeSpec, titlebar_chrome_spec};

type CloseRequestHandler = Rc<dyn Fn(&mut Window, &mut App)>;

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
    on_close_request: Option<CloseRequestHandler>,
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
            on_close_request: None,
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

    /// Optional custom handler invoked when the close caption button is clicked (otherwise
    /// delegates to [`request_window_close`], honoring any installed window close guard).
    #[must_use]
    pub fn on_close_request(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close_request = Some(Rc::new(handler));
        self
    }
}

#[derive(Clone, Copy)]
struct CaptionPalette {
    rest: Hsla,
    hfg: Hsla,
    hbg: Hsla,
    cbg: Hsla,
    cfg: Hsla,
}

impl RenderOnce for NorelTitlebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (controls_side, chrome, titlebar_h, fg, muted, border, cap_pal) =
            with_active_design_state(cx, |p, effective_backdrop| {
                let st = &p.style;
                let c = &st.colors;
                let chrome = titlebar_chrome_spec(st.shell_layout, st.use_serif_headings);
                let b_alpha = if effective_backdrop.is_translucent() {
                    st.backdrop_alpha.border_alpha
                } else {
                    1.0
                };
                let b_rgb = if chrome.use_strong_outline {
                    c.outline
                } else {
                    c.outline_variant
                };
                let pal = CaptionPalette {
                    rest: rgba_to_hsla(c.on_surface_muted),
                    hfg: rgba_to_hsla(c.on_surface),
                    hbg: color_with_alpha(c.on_surface, p.feedback.hover_opacity + 0.04),
                    cbg: rgba_to_hsla(c.danger),
                    cfg: rgba_to_hsla(c.on_danger),
                };
                (
                    p.interaction.window_controls_side,
                    chrome,
                    st.spacing.titlebar_height,
                    rgba_to_hsla(c.on_surface),
                    rgba_to_hsla(c.on_surface_muted),
                    color_with_alpha(b_rgb, b_alpha),
                    pal,
                )
            });

        let bg = rgba_to_hsla(active_surface_bg(chrome.surface_level, cx));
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
            cap_pal,
            self.on_close_request,
        );

        div()
            .id("norel-titlebar")
            .flex()
            .items_center()
            .w_full()
            .h(px(titlebar_h))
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
    pal: CaptionPalette,
    on_close: Option<CloseRequestHandler>,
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
            this.child(render_right_window_controls(
                is_maximized,
                chrome,
                pal,
                on_close,
            ))
        })
}

fn caption_button(
    id: &'static str,
    label: &'static str,
    area: WindowControlArea,
    icon: IconName,
    chrome: TitlebarChromeSpec,
    colors: (Hsla, Hsla, Hsla),
    action: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let (resting_fg, hover_bg, hover_fg) = colors;
    let btn = div()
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
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            action(window, cx);
        })
        .child(Icon::new(icon).size(px(chrome.window_icon_px)));
    A11yProps {
        role: Some(Role::Button),
        label: Some(SharedString::from(label)),
        ..Default::default()
    }
    .apply(btn)
}

fn render_right_window_controls(
    is_maximized: bool,
    chrome: TitlebarChromeSpec,
    pal: CaptionPalette,
    on_close: Option<CloseRequestHandler>,
) -> impl IntoElement {
    use IconName as Ic;
    use WindowControlArea as Wca;

    let (max_ic, max_lbl) = if is_maximized {
        (Ic::WindowRestore, "Restore window")
    } else {
        (Ic::WindowMaximize, "Maximize window")
    };
    let (std_c, close_c) = ((pal.rest, pal.hbg, pal.hfg), (pal.rest, pal.cbg, pal.cfg));
    div()
        .flex()
        .items_center()
        .h_full()
        .child(caption_button(
            "norel-win-min",
            "Minimize window",
            Wca::Min,
            Ic::WindowMinimize,
            chrome,
            std_c,
            |w, _| w.minimize_window(),
        ))
        .child(caption_button(
            "norel-win-max",
            max_lbl,
            Wca::Max,
            max_ic,
            chrome,
            std_c,
            |w, _| w.zoom_window(),
        ))
        .child(caption_button(
            "norel-win-close",
            "Close window",
            Wca::Close,
            Ic::WindowClose,
            chrome,
            close_c,
            move |w, cx| {
                if let Some(ref custom) = on_close {
                    custom(w, cx);
                } else {
                    let _ = request_window_close(w, cx);
                }
            },
        ))
}

#[cfg(test)]
#[path = "titlebar_tests.rs"]
mod tests;
