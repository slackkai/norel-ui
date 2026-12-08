#![forbid(unsafe_code)]

use norel_ui::gpui_kit::component::{IconName, h_flex, v_flex};
use norel_ui::gpui_kit::{
    App, Context, Div, FocusHandle, Focusable, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Window, div, px,
};
use norel_ui::norel_design::keymap::{CommandDescriptor, CommandId, CommandRegistry};
use norel_ui::norel_design::preset::{DesignConfig, DesignPreset, PresetId};
use norel_ui::norel_design::spec::{SurfaceLevel, ThemeMode};
use norel_ui::upstream::ScrollableElement as _;
use norel_ui::{
    CyclePreset, CycleThemeMode, NorelApp, NorelBadge, NorelButton, NorelCommandPalette,
    NorelSegmentItem, NorelSegmentedControl, NorelSurface, NorelSwitch, NorelTabItem, NorelTabs,
    NorelTitlebar, OpenCommandPalette, active_design_preset, active_heading_font,
    active_surface_bg, apply_design_preset, detect_runtime_capabilities, rgba_to_hsla,
};

struct HelloNorelView {
    focus_handle: FocusHandle,
    active_tab: SharedString,
    dark_mode: bool,
    status: SharedString,
}

impl HelloNorelView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);
        Self {
            focus_handle,
            active_tab: "overview".into(),
            dark_mode: active_design_preset(cx).style.mode.is_dark(),
            status: "Press Ctrl/Cmd+K for Command Palette or switch languages below.".into(),
        }
    }

    fn apply_preset(&mut self, id: PresetId, window: &mut Window, cx: &mut Context<Self>) {
        let mode = if self.dark_mode {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        let mut cfg = DesignConfig::for_preset(id);
        cfg.mode = mode;
        let preset = DesignPreset::resolve(cfg, detect_runtime_capabilities(cx));
        apply_design_preset(preset, Some(window), cx);
        self.status = format!("Active preset: {} ({})", id.label(), mode.label()).into();
        cx.notify();
    }

    fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut reg = CommandRegistry::with_standard_commands();
        for id in PresetId::ALL {
            let cid = format!("preset.{}", id.label().to_ascii_lowercase());
            reg.register(CommandDescriptor::new(cid, id.label(), "Design Language"));
        }
        let weak = cx.entity().downgrade();
        NorelCommandPalette::open(
            reg,
            "Type a preset or command...",
            move |cmd: &CommandId, w, cx| {
                let key = cmd.as_str().to_owned();
                let _ = weak.update(cx, |v, cx| v.handle_command(&key, w, cx));
            },
            window,
            cx,
        );
    }

    fn handle_command(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let matched = PresetId::ALL
            .into_iter()
            .find(|p| key == format!("preset.{}", p.label().to_ascii_lowercase()));
        if let Some(pid) = matched {
            self.apply_preset(pid, window, cx);
        } else if key == "norel.cycle_theme" {
            self.dark_mode = !self.dark_mode;
            self.apply_preset(active_design_preset(cx).id, window, cx);
        } else {
            self.status = format!("Command: {key}").into();
            cx.notify();
        }
    }

    fn render_controls(&self, preset: &DesignPreset, cx: &mut Context<Self>) -> Div {
        let segs = PresetId::ALL
            .into_iter()
            .map(|p| NorelSegmentItem::new(p.label(), p.label()))
            .collect();
        let tabs = vec![
            NorelTabItem::new("overview", "Overview").icon(IconName::LayoutDashboard),
            NorelTabItem::new("tokens", "Tokens").badge("6x3"),
            NorelTabItem::new("keys", "Shortcuts"),
        ];
        let (ws, wt, wd, wp) = (
            cx.entity().downgrade(),
            cx.entity().downgrade(),
            cx.entity().downgrade(),
            cx.entity().downgrade(),
        );
        let switcher = NorelSegmentedControl::new("hello-presets", segs, preset.id.label())
            .small()
            .on_change(move |val, w, cx| {
                if let Some(p) = PresetId::ALL
                    .into_iter()
                    .find(|p| p.label() == val.as_ref())
                {
                    let _ = ws.update(cx, |v, cx| v.apply_preset(p, w, cx));
                }
            });
        let tab_bar = NorelTabs::new("hello-tabs", tabs, self.active_tab.clone()).on_select(
            move |id, _, cx| {
                let next = id.clone();
                let _ = wt.update(cx, |v, cx| {
                    v.active_tab = next;
                    cx.notify();
                });
            },
        );
        let dark_sw = NorelSwitch::new("hello-dark")
            .checked(self.dark_mode)
            .label("Dark Mode")
            .on_change(move |next, _, w, cx| {
                let _ = wd.update(cx, |v, cx| {
                    v.dark_mode = next;
                    v.apply_preset(active_design_preset(cx).id, w, cx);
                });
            });
        let pal_btn = NorelButton::new("hello-pal")
            .label("Command Palette (Ctrl/Cmd+K)")
            .icon(IconName::Search)
            .primary()
            .on_click(move |_, w, cx| {
                let _ = wp.update(cx, |v, cx| v.open_palette(w, cx));
            });
        let row = h_flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.0))
            .child(dark_sw)
            .child(pal_btn);
        v_flex()
            .gap(px(12.0))
            .child(switcher)
            .child(tab_bar)
            .child(row)
    }

    fn render_card(&self, cx: &mut Context<Self>) -> NorelSurface {
        let preset = active_design_preset(cx);
        let (c, ty) = (&preset.style.colors, &preset.style.typography);
        let (fg, muted) = (rgba_to_hsla(c.on_surface), rgba_to_hsla(c.on_surface_muted));
        let copy = match self.active_tab.as_ref() {
            "tokens" => "Surfaces, radii, borders, shadows, and springs resolve from DesignPreset.",
            "keys" => "NorelApp binds Ctrl/Cmd+K (Palette), Ctrl/Cmd+Shift+P, and Theme Mode.",
            _ => preset.id.description(),
        };
        let title = div()
            .font_family(active_heading_font(cx))
            .text_size(px(ty.heading_px))
            .font_weight(FontWeight::BOLD)
            .text_color(fg)
            .child(format!("{} Language", preset.display_name()));
        let hdr = h_flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(title)
            .child(NorelBadge::new(preset.style.mode.label()).primary());
        let body = div()
            .text_size(px(ty.body_px))
            .text_color(muted)
            .child(copy);
        let note = div()
            .text_size(px(ty.caption_px))
            .text_color(muted)
            .child(self.status.clone());
        let card = NorelSurface::new(SurfaceLevel::Default)
            .card()
            .flex()
            .flex_col();
        card.gap(px(14.0))
            .p(px(20.0))
            .child(hdr)
            .child(self.render_controls(&preset, cx))
            .child(body)
            .child(note)
    }
}

impl Focusable for HelloNorelView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for HelloNorelView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bg = rgba_to_hsla(active_surface_bg(SurfaceLevel::Canvas, cx));
        let fg = rgba_to_hsla(active_design_preset(cx).style.colors.on_surface);
        let root = v_flex()
            .id("hello-root")
            .key_context("HelloNorel")
            .track_focus(&self.focus_handle);
        let body = div()
            .id("hello-scroll")
            .flex_1()
            .min_h(px(0.0))
            .overflow_y_scrollbar();
        root.size_full()
            .bg(bg)
            .text_color(fg)
            .on_action(cx.listener(|v, _: &OpenCommandPalette, w, cx| v.open_palette(w, cx)))
            .on_action(cx.listener(|v, _: &CyclePreset, w, cx| {
                v.apply_preset(active_design_preset(cx).id.cycle(), w, cx);
            }))
            .on_action(cx.listener(|v, _: &CycleThemeMode, w, cx| {
                v.dark_mode = !v.dark_mode;
                v.apply_preset(active_design_preset(cx).id, w, cx);
            }))
            .child(NorelTitlebar::new("Hello Norel").subtitle("Zero-Boilerplate 6-Language Demo"))
            .child(body.p(px(20.0)).child(self.render_card(cx)))
    }
}

fn main() {
    NorelApp::new("Hello Norel").run(HelloNorelView::new);
}
