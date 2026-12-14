//! Shell-layout titlebar chrome tokens shared by [`super::titlebar`].

use gpui_kit::FontWeight;
use norel_design::spec::{ShellLayoutKind, SurfaceLevel};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TitlebarChromeSpec {
    pub(crate) surface_level: SurfaceLevel,
    pub(crate) bottom_border_px: f32,
    pub(crate) use_strong_outline: bool,
    pub(crate) title_px: f32,
    pub(crate) subtitle_px: f32,
    pub(crate) title_weight: FontWeight,
    pub(crate) use_serif_title: bool,
    pub(crate) window_btn_w: f32,
    pub(crate) window_icon_px: f32,
    pub(crate) left_pad: f32,
}

pub(crate) const fn titlebar_chrome_spec(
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
