//! Slice 3 showcase sections for `Foundations / Styles & Materials`:
//! 1. Live Custom Theme Mixer (`DesignPresetBuilder` + `ContrastReport` + `NorelScopeBox`),
//! 2. Nested `NorelScope` Split Demo (Dark Tactile beside Light Paper in one window),
//! 3. HCT 8-Series `DataPalette` & 6-Hue `NamedPalette` Swatch Strip.

use gpui_kit::component::{IconName, h_flex, v_flex};
use gpui_kit::{
    App, Div, FontWeight, Hsla, IntoElement, ParentElement as _, SharedString, Styled as _, div,
    prelude::FluentBuilder as _, px, relative,
};
use norel_design::{
    ButtonStyle as BS, CardStyle as CS, ContrastReport, DesignPreset, InteractionSignature as IS,
    NorelScope, PlatformCapabilities, PresetId as PI, RgbaColor, SurfaceLevel, ThemeMode,
};
use norel_ui::{
    NorelBadge, NorelBadgeVariant as BV, NorelButton, NorelButtonVariant as BtnV, NorelScopeBox,
    NorelSegmentItem, NorelSegmentedControl, NorelSurface, NorelSwitch, scoped_heading_font,
};

use crate::pages::{
    CustomMixerState, DemoAction as DA, DemoActionHandler as OnDemo, StudioDemoState,
};
use crate::theme_ext::{color_with_alpha, render_section_label, rgba_hsla};

fn wrap(g: f32) -> Div {
    div().flex().flex_wrap().w_full().min_w(px(0.0)).gap(px(g))
}
fn hwrap(g: f32) -> Div {
    h_flex().flex_wrap().items_center().gap(px(g))
}
fn between(g: f32) -> Div {
    wrap(g).items_center().justify_between()
}
fn col(g: f32) -> Div {
    v_flex().w_full().min_w(px(0.0)).gap(px(g))
}
fn txt(sz: f32, c: Hsla, s: impl Into<SharedString>) -> Div {
    div().text_size(px(sz)).text_color(c).child(s.into())
}
fn section(title: &'static str, p: &DesignPreset, body: impl IntoElement) -> Div {
    col(10.0).child(render_section_label(title, p)).child(body)
}
fn card(body: impl IntoElement) -> NorelSurface {
    let s = NorelSurface::new(SurfaceLevel::Default).card();
    s.w_full().p(px(14.0)).child(body)
}
fn sbadge(lbl: impl Into<SharedString>, v: BV, dot: bool, sc: NorelScope) -> NorelBadge {
    NorelBadge::new(lbl).variant(v).dot(dot).small().scope(sc)
}
fn sbtn(id: &'static str, lbl: &'static str, v: BtnV, sc: NorelScope) -> NorelButton {
    NorelButton::new(id).label(lbl).variant(v).small().scope(sc)
}

/// Renders Section 1: Live Custom Theme Mixer (`DesignPresetBuilder` + `ContrastReport` + `NorelScopeBox`).
pub(super) fn render_custom_theme_mixer(
    preset: &DesignPreset,
    demo: &StudioDemoState,
    caps: PlatformCapabilities,
    mono: &SharedString,
    cx: &App,
    on: OnDemo,
) -> Div {
    let m = &demo.mixer;
    let mixed = m.build_preset(caps);
    let rpt = mixed.validate_contrast();
    let muted = rgba_hsla(preset.style.colors.on_surface_muted);
    let ratios = format!(
        "AAA {:.1}:1 · AA {:.1}:1 · Data {:.1}:1",
        rpt.min_aaa_text_ratio, rpt.min_aa_text_ratio, rpt.min_data_graphical_ratio
    );
    let ok = rpt.is_all_pass();
    let pv = if ok { BV::Success } else { BV::Warning };
    let b0 = NorelBadge::new(rpt.summary_badge()).variant(pv).dot(true);
    let b1 = NorelBadge::new(ratios).outline().small();
    let badges = hwrap(6.0).child(b0).child(b1);
    let badges = badges.when(m.active_custom_applied, |el| {
        el.child(NorelBadge::new("Custom Active").primary().dot(true))
    });
    let intro = txt(
        preset.style.typography.caption_px,
        muted,
        "Mix preset, card, button, signature, mode, and typography with live WCAG 2.1 contrast auditing.",
    );
    let hdr = between(8.0).children([intro, badges]);
    let left = render_mixer_controls(muted, m, on.clone());
    let right = render_mixer_preview((preset, &mixed, &rpt), m, mono, cx, on);
    let body = col(12.0).children([hdr, wrap(14.0).children([left, right])]);
    section("Live Custom Theme Mixer", preset, card(body))
}

fn render_mixer_controls(muted: Hsla, m: &CustomMixerState, on: OnDemo) -> Div {
    let items = ["Dark", "Light", "OLED"]
        .map(|l| NorelSegmentItem::new(l.to_ascii_lowercase(), l))
        .to_vec();
    let sel = m.mode.label().to_ascii_lowercase();
    let (on_m, on_s) = (on.clone(), on.clone());
    let mode = NorelSegmentedControl::new("mixer-mode-seg", items, sel)
        .small()
        .full_width(false)
        .on_change(move |v, w, cx| {
            if let Some(md) = ThemeMode::parse_str(v.as_ref()) {
                on_m(DA::SetMixerMode(md), w, cx);
            }
        });
    let serif = NorelSwitch::new("mixer-serif-switch").checked(m.serif_headings);
    let serif = serif
        .label("Serif Headings")
        .on_change(move |v, _, w, cx| on_s(DA::ToggleMixerSerif(v), w, cx));
    macro_rules! ax {
        ($t:expr, $ty:ty, $cur:expr, $act:ident) => {
            chips(($t, muted), &<$ty>::ALL, $cur, <$ty>::label, DA::$act, &on)
        };
    }
    let top = between(10.0).child(mode).child(serif);
    let c0 = ax!("Base Preset", PI, m.base_preset, SetMixerBasePreset);
    let c1 = ax!("Card Style", CS, m.card_style, SetMixerCardStyle);
    let c2 = ax!("Button Style", BS, m.button_style, SetMixerButtonStyle);
    let c3 = ax!("Signature", IS, m.interaction_signature, SetMixerSignature);
    let list = v_flex().flex_1().min_w(px(230.0)).gap(px(8.0));
    list.children([top, c0, c1, c2, c3])
}

fn chips<T: Copy + PartialEq + 'static>(
    (title, muted): (&'static str, Hsla),
    opts: &[T],
    active: T,
    lbl: fn(T) -> &'static str,
    act: fn(T) -> DA,
    on: &OnDemo,
) -> Div {
    let row = wrap(5.0).children(opts.iter().enumerate().map(|(i, &opt)| {
        let h = on.clone();
        let v = if opt == active {
            BtnV::Primary
        } else {
            BtnV::Outline
        };
        let b = NorelButton::new((title, i)).xsmall().variant(v);
        b.label(lbl(opt))
            .on_click(move |_, w, cx| h(act(opt), w, cx))
    }));
    col(4.0).children([txt(11.0, muted, title).font_weight(FontWeight::MEDIUM), row])
}

fn render_mixer_preview(
    (host, mixed, rpt): (&DesignPreset, &DesignPreset, &ContrastReport),
    mixer: &CustomMixerState,
    mono: &SharedString,
    cx: &App,
    on: OnDemo,
) -> Div {
    let (mc, mty) = (&mixed.style.colors, &mixed.style.typography);
    let (fg, muted) = (rgba_hsla(mc.on_surface), rgba_hsla(mc.on_surface_muted));
    let font = scoped_heading_font(mixed, cx);
    let title = mixed.display_name().to_owned();
    let (mode_lbl, pass) = (mixed.style.mode.label(), rpt.is_all_pass());
    let recipe = format!(
        "{} · {} · {}",
        mixed.style.card_style.label(),
        mixed.style.button_style.label(),
        mixed.feedback.signature.label()
    );
    let (sub, bpx, cpx, mf) = (
        mty.subheading_px + 1.0,
        mty.body_px,
        mty.caption_px.min(11.0),
        mono.clone(),
    );
    let host_box = NorelScopeBox::from_preset(mixed).level(SurfaceLevel::Default);
    let preview = host_box.w_full().p(px(14.0)).child_with_scope(move |sc| {
        let h = txt(sub, fg, title)
            .font_family(font)
            .font_weight(FontWeight::BOLD);
        let head = between(6.0)
            .child(h)
            .child(sbadge(mode_lbl, BV::Primary, false, sc));
        let (sl, sv) = if pass {
            ("All Pass", BV::Success)
        } else {
            ("Check", BV::Warning)
        };
        let ctrls = hwrap(8.0)
            .child(sbtn("mix-prev-pri", "Primary Action", BtnV::Primary, sc))
            .child(sbtn("mix-prev-out", "Outline", BtnV::Outline, sc))
            .child(sbadge(sl, sv, true, sc));
        let copy = txt(
            bpx,
            muted,
            "Live scoped preview of custom card, button, border, signature, and heading tokens.",
        );
        let rec = txt(cpx, muted, recipe).font_family(mf);
        col(9.0).children([head, copy.line_height(relative(1.4)), rec, ctrls])
    });

    let on_a = on.clone();
    let apply = NorelButton::new("mixer-apply-btn").primary().small();
    let apply = apply.icon(IconName::Check).label("Apply Custom Theme");
    let apply = apply.on_click(move |_, w, cx| on_a(DA::ApplyCustomMixerTheme, w, cx));
    let reset = NorelButton::new("mixer-reset-btn").outline().small();
    let reset = reset
        .label("Reset")
        .on_click(move |_, w, cx| on(DA::ResetCustomMixerTheme, w, cx));
    let note = if mixer.active_custom_applied {
        "Active on Studio"
    } else {
        "Preview only"
    };
    let hm = rgba_hsla(host.style.colors.on_surface_muted);
    let bar = wrap(8.0).items_center().child(apply).child(reset);
    let bar = bar.child(txt(host.style.typography.caption_px, hm, note));
    let out = v_flex().flex_1().min_w(px(230.0)).gap(px(10.0));
    out.child(preview).child(bar)
}

/// Renders Section 2: Nested `NorelScope` Split Demo (Dark Tactile beside Light Paper).
pub(super) fn render_nested_scope_split(
    preset: &DesignPreset,
    demo: &StudioDemoState,
    cx: &App,
    on: OnDemo,
) -> Div {
    let tac = DesignPreset::tactile(ThemeMode::Dark);
    let pap = DesignPreset::paper(ThemeMode::Light);
    let l = render_split_pane(&tac, true, demo.mixer.nested_tactile_switch, cx, on.clone());
    let r = render_split_pane(&pap, false, demo.mixer.nested_paper_switch, cx, on);
    let row = wrap(12.0).items_stretch().child(l).child(r);
    section(
        "Nested Scope Split (Mixed Modes in One Window)",
        preset,
        row,
    )
}

fn render_split_pane(
    pane: &DesignPreset,
    tac: bool,
    checked: bool,
    cx: &App,
    on: OnDemo,
) -> NorelScopeBox {
    let (id, title, tag, copy, sw_l, btn_l, st_l) = if tac {
        (
            "nested-tac",
            "Tactile Dark Console",
            "Dark Scope",
            "Anodized chassis, LED rocker switch, and raised keycap isolated in dark mode.",
            "Signal Bus +48V",
            "Toggle Detent",
            if checked { "ARMED" } else { "STANDBY" },
        )
    } else {
        (
            "nested-pap",
            "Paper Light Editorial",
            "Light Scope",
            "Warm paper ink, serif heading, ink-rule switch, and ink stamp isolated in light mode.",
            "Margin Rules",
            "Toggle Proof",
            if checked { "PROOF ON" } else { "DRAFT" },
        )
    };
    let (pc, pty) = (&pane.style.colors, &pane.style.typography);
    let (fg, muted) = (rgba_hsla(pc.on_surface), rgba_hsla(pc.on_surface_muted));
    let (font, body_px, on_b) = (scoped_heading_font(pane, cx), pty.body_px, on.clone());
    let title_px = pty.subheading_px + if tac { 0.0 } else { 2.0 };
    let mk: fn(bool) -> DA = if tac {
        DA::ToggleNestedTactileSwitch
    } else {
        DA::ToggleNestedPaperSwitch
    };
    let host = NorelScopeBox::from_preset(pane).level(SurfaceLevel::Canvas);
    host.flex_1()
        .min_w(px(230.0))
        .p(px(14.0))
        .child_with_scope(move |sc| {
            let sw = NorelSwitch::new((id, 1usize)).checked(checked).label(sw_l);
            let sw = sw.scope(sc).on_change(move |v, _, w, cx| on(mk(v), w, cx));
            let btn = sbtn(id, btn_l, BtnV::Primary, sc)
                .when(tac, |b| b.icon(IconName::Settings))
                .on_click(move |_, w, cx| on_b(mk(!checked), w, cx));
            let h = txt(title_px, fg, title).font_family(font);
            let head = between(6.0)
                .child(h.font_weight(FontWeight::BOLD))
                .child(sbadge(tag, BV::Primary, tac, sc));
            let bv = if checked { BV::Success } else { BV::Outline };
            let acts = hwrap(8.0).child(btn).child(sbadge(st_l, bv, tac, sc));
            let body = txt(body_px, muted, copy).line_height(relative(1.4));
            col(10.0).children([head, body]).child(sw).child(acts)
        })
}

struct Sw<'a> {
    fg: Hsla,
    muted: Hsla,
    bdr: Hsla,
    surf: RgbaColor,
    r: f32,
    mono: &'a SharedString,
}

impl Sw<'_> {
    fn cr(&self, x: RgbaColor) -> String {
        format!("{:.1}:1", x.contrast_ratio(self.surf))
    }
    fn tile(&self, l: &str, c: RgbaColor, p: Option<RgbaColor>, m: String, w: f32) -> Div {
        let ir = (self.r - 1.0).max(0.0);
        let bar = match p {
            Some(li) => {
                let a = div().flex_1().h_full().rounded_l(px(ir)).bg(rgba_hsla(c));
                let b = div().flex_1().h_full().rounded_r(px(ir)).bg(rgba_hsla(li));
                let row = h_flex().w_full().h(px(22.0)).rounded(px(self.r));
                row.border_1().border_color(self.bdr).children([a, b])
            }
            None => {
                let inn = div().size_full().rounded(px(ir)).bg(rgba_hsla(c));
                let bx = div().w_full().h(px(22.0)).rounded(px(self.r));
                bx.bg(rgba_hsla(self.surf))
                    .border_1()
                    .border_color(self.bdr)
                    .child(inn)
            }
        };
        let l_el = txt(11.0, self.fg, l.to_owned()).font_weight(FontWeight::SEMIBOLD);
        let m_el = txt(10.5, self.muted, m).font_family(self.mono.clone());
        let top = h_flex().w_full().justify_between().gap(px(4.0));
        let hex = txt(10.0, self.muted, c.to_hex_rgb()).font_family(self.mono.clone());
        let tile = v_flex().flex_1().min_w(px(w)).gap(px(3.0));
        tile.children([bar, top.children([l_el, m_el]), hex])
    }
}

/// Renders Section 3: HCT 8-series `DataPalette`, financial/grid accents, and 6-hue `NamedPalette`.
pub(super) fn render_data_and_named_palettes(preset: &DesignPreset, mono: &SharedString) -> Div {
    let c = &preset.style.colors;
    let (data, n) = (&c.data, &c.named);
    let sw = Sw {
        fg: rgba_hsla(c.on_surface),
        muted: rgba_hsla(c.on_surface_muted),
        bdr: color_with_alpha(c.outline_variant, 0.55),
        surf: c.surfaces.surface,
        r: preset.style.radius.sm.min(6.0),
        mono,
    };
    let cat = |i, x| sw.tile(&format!("C{i}"), x, None, sw.cr(x), 110.0);
    let pair = |i, a, b| {
        let r = h_flex().flex_1().min_w(px(228.0)).gap(px(8.0));
        r.children([cat(i, a), cat(i + 1, b)])
    };
    let [s1, s2, s3, s4, s5, s6, s7, s8] = data.series;
    let series = col(8.0).children([
        wrap(8.0).children([pair(1, s1, s2), pair(3, s3, s4)]),
        wrap(8.0).children([pair(5, s5, s6), pair(7, s7, s8)]),
    ]);
    let ga = format!("a={:.0}%", f32::from(data.grid.a) / 255.0 * 100.0);
    let fin = wrap(8.0).children([
        sw.tile("Bullish", data.bullish, None, sw.cr(data.bullish), 130.0),
        sw.tile("Bearish", data.bearish, None, sw.cr(data.bearish), 130.0),
        sw.tile("Grid", data.grid, None, ga, 130.0),
    ]);
    let pairs = [
        ("Red", n.red, n.red_light),
        ("Green", n.green, n.green_light),
        ("Blue", n.blue, n.blue_light),
        ("Yellow", n.yellow, n.yellow_light),
        ("Magenta", n.magenta, n.magenta_light),
        ("Cyan", n.cyan, n.cyan_light),
    ];
    let named = wrap(8.0).children(pairs.map(|(l, b, li)| sw.tile(l, b, Some(li), sw.cr(b), 92.0)));
    let sub = |s: &'static str| txt(11.0, sw.muted, s).font_weight(FontWeight::MEDIUM);
    let body = col(10.0).children([
        sub("8-Series HCT Categorical (vs Surface)"),
        series,
        sub("Financial & Grid Accents"),
        fin,
        sub("6-Hue Named Palette (Base / Light)"),
        named,
    ]);
    section("HCT Data Palette & Named Semantics", preset, card(body))
}
