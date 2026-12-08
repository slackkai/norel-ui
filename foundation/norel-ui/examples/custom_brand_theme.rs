#![forbid(unsafe_code)]

use norel_ui::gpui_kit::component::{IconName, h_flex, v_flex};
use norel_ui::gpui_kit::{
    Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    SharedString, Styled as _, Window, div, px,
};
use norel_ui::norel_design::preset::{ContrastReport, DesignPreset};
use norel_ui::norel_design::spec::{ButtonStyle, CardStyle, SurfaceLevel, ThemeMode};
use norel_ui::upstream::ScrollableElement as _;
use norel_ui::{
    NorelApp, NorelBadge, NorelBadgeVariant, NorelButton, NorelScopeBox, NorelSurface, NorelSwitch,
    NorelTitlebar, active_design_preset, active_heading_font, active_surface_bg,
    apply_design_preset, rgba_to_hsla, scoped_heading_font,
};

const STUDIO_AMBER_HEX: &str = "#C67A1E";

fn build_studio_amber_preset(mode: ThemeMode) -> DesignPreset {
    let base = DesignPreset::custom("Studio Amber")
        .mode(mode)
        .card_style(CardStyle::BeveledChassis)
        .button_style(ButtonStyle::HardOffsetBlock)
        .typography_serif(true);
    let seeded = match base.try_custom_seed_hex(STUDIO_AMBER_HEX) {
        Ok(ok) => ok,
        Err(_) => DesignPreset::custom("Studio Amber")
            .mode(mode)
            .custom_seed_hex(STUDIO_AMBER_HEX)
            .card_style(CardStyle::BeveledChassis)
            .button_style(ButtonStyle::HardOffsetBlock)
            .typography_serif(true),
    };
    seeded.build()
}

struct ScopePaneSpec {
    id: &'static str,
    title: &'static str,
    tag: &'static str,
    copy: &'static str,
    switch_label: &'static str,
    button_label: &'static str,
    state_badge: &'static str,
    checked: bool,
    is_tactile: bool,
}

struct CustomBrandView {
    host_mode: ThemeMode,
    tactile_armed: bool,
    paper_footnotes: bool,
    status: SharedString,
}

impl CustomBrandView {
    fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            host_mode: active_design_preset(cx).style.mode,
            tactile_armed: true,
            paper_footnotes: true,
            status: "Host runs Studio Amber; split below nests Dark Tactile & Light Paper.".into(),
        }
    }

    fn toggle_host_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.host_mode = if self.host_mode.is_dark() {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
        apply_design_preset(build_studio_amber_preset(self.host_mode), Some(window), cx);
        self.status = format!("Rebuilt Studio Amber ({}).", self.host_mode.label()).into();
        cx.notify();
    }

    fn render_brand_card(
        &self,
        preset: &DesignPreset,
        report: &ContrastReport,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (c, ty) = (&preset.style.colors, &preset.style.typography);
        let (fg, muted) = (rgba_to_hsla(c.on_surface), rgba_to_hsla(c.on_surface_muted));
        let variant = if report.is_all_pass() {
            NorelBadgeVariant::Success
        } else {
            NorelBadgeVariant::Warning
        };
        let (wm, wa) = (cx.entity().downgrade(), cx.entity().downgrade());
        let title = div()
            .font_family(active_heading_font(cx))
            .text_size(px(ty.heading_px))
            .font_weight(FontWeight::BOLD)
            .text_color(fg)
            .child(format!("{} · Custom Brand Style", preset.display_name()));
        let badges = h_flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(NorelBadge::new(format!("Seed {STUDIO_AMBER_HEX}")).primary())
            .child(
                NorelBadge::new(report.summary_badge())
                    .variant(variant)
                    .dot(true),
            );
        let next_lbl = if self.host_mode.is_dark() {
            "Switch Host to Light"
        } else {
            "Switch Host to Dark"
        };
        let mode_btn = NorelButton::new("brand-mode")
            .label(next_lbl)
            .primary()
            .on_click(move |_, w, cx| {
                let _ = wm.update(cx, |v, cx| v.toggle_host_mode(w, cx));
            });
        let audit_btn = NorelButton::new("brand-audit")
            .label("Re-Audit Contrast")
            .outline()
            .on_click(move |_, _, cx| {
                let badge = active_design_preset(cx).validate_contrast().summary_badge();
                let _ = wa.update(cx, |v, cx| {
                    v.status = format!("ContrastReport: {badge}").into();
                    cx.notify();
                });
            });
        let top = h_flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.0));
        let bar = h_flex().flex_wrap().items_center().gap(px(8.0));
        let note = div()
            .text_size(px(ty.caption_px))
            .text_color(muted)
            .child(self.status.clone());
        let card = NorelSurface::new(SurfaceLevel::Default)
            .card()
            .flex()
            .flex_col();
        card.gap(px(12.0))
            .p(px(18.0))
            .child(top.child(title).child(badges))
            .child(div().text_size(px(ty.body_px)).text_color(muted).child(
                "BeveledChassis cards + HardOffsetBlock buttons + serif headings + live WCAG audit.",
            ))
            .child(bar.child(mode_btn).child(audit_btn).child(note))
    }

    fn render_scope_pane(
        &self,
        pane: &DesignPreset,
        spec: ScopePaneSpec,
        cx: &mut Context<Self>,
    ) -> NorelScopeBox {
        let (c, ty) = (&pane.style.colors, &pane.style.typography);
        let (fg, muted) = (rgba_to_hsla(c.on_surface), rgba_to_hsla(c.on_surface_muted));
        let font = scoped_heading_font(pane, cx);
        let title_px = if spec.is_tactile {
            ty.subheading_px
        } else {
            ty.heading_px
        };
        let body_px = ty.body_px;
        let (ws, wb) = (cx.entity().downgrade(), cx.entity().downgrade());
        NorelScopeBox::from_preset(pane)
            .flex_1()
            .min_w(px(300.0))
            .p(px(16.0))
            .child_with_scope(move |sc| {
                let heading = div()
                    .font_family(font)
                    .text_size(px(title_px))
                    .font_weight(FontWeight::BOLD)
                    .text_color(fg)
                    .child(spec.title);
                let tag = NorelBadge::new(spec.tag)
                    .primary()
                    .dot(spec.is_tactile)
                    .scope(sc);
                let sw = NorelSwitch::new((spec.id, 1usize))
                    .checked(spec.checked)
                    .label(spec.switch_label)
                    .scope(sc)
                    .on_change(move |next, _, _, cx| {
                        let _ = ws.update(cx, |v, cx| {
                            if spec.is_tactile {
                                v.tactile_armed = next;
                            } else {
                                v.paper_footnotes = next;
                            }
                            v.status = format!("{} -> {next}", spec.switch_label).into();
                            cx.notify();
                        });
                    });
                let mut btn = NorelButton::new((spec.id, 2usize))
                    .label(spec.button_label)
                    .primary()
                    .scope(sc)
                    .on_click(move |_, _, cx| {
                        let _ = wb.update(cx, |v, cx| {
                            v.status =
                                format!("Clicked '{}' in nested scope.", spec.button_label).into();
                            cx.notify();
                        });
                    });
                if spec.is_tactile {
                    btn = btn.icon(IconName::Settings);
                }
                let state = NorelBadge::new(spec.state_badge).outline().scope(sc);
                let hdr = h_flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0));
                let actions = h_flex().flex_wrap().items_center().gap(px(8.0));
                v_flex()
                    .gap(px(12.0))
                    .child(hdr.child(heading).child(tag))
                    .child(
                        div()
                            .text_size(px(body_px))
                            .text_color(muted)
                            .child(spec.copy),
                    )
                    .child(sw)
                    .child(actions.child(btn).child(state))
            })
    }
}

impl Render for CustomBrandView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = active_design_preset(cx);
        let report = preset.validate_contrast();
        let bg = rgba_to_hsla(active_surface_bg(SurfaceLevel::Canvas, cx));
        let fg = rgba_to_hsla(preset.style.colors.on_surface);
        let tactile = DesignPreset::tactile(ThemeMode::Dark);
        let paper = DesignPreset::paper(ThemeMode::Light);
        let left = self.render_scope_pane(
            &tactile,
            ScopePaneSpec {
                id: "pane-tactile",
                title: "Tactile Dark · Hardware Panel",
                tag: "Nested Dark Scope",
                copy: "Anodized chassis, LED rocker switch, and raised keycap stay Dark.",
                switch_label: "Phantom +48V",
                button_label: "Trigger Detent",
                state_badge: if self.tactile_armed { "ARMED" } else { "IDLE" },
                checked: self.tactile_armed,
                is_tactile: true,
            },
            cx,
        );
        let right = self.render_scope_pane(
            &paper,
            ScopePaneSpec {
                id: "pane-paper",
                title: "Paper Light · Editorial Folio",
                tag: "Nested Light Scope",
                copy: "Warm paper ink, serif display heading, and InkStamp button stay Light.",
                switch_label: "Marginalia Rules",
                button_label: "Stamp Proof",
                state_badge: if self.paper_footnotes {
                    "SERIF ON"
                } else {
                    "CLEAN"
                },
                checked: self.paper_footnotes,
                is_tactile: false,
            },
            cx,
        );
        let split = h_flex()
            .flex_wrap()
            .items_stretch()
            .w_full()
            .gap(px(16.0))
            .child(left)
            .child(right);
        let content = v_flex()
            .w_full()
            .gap(px(16.0))
            .child(self.render_brand_card(&preset, &report, cx))
            .child(split);
        let body = div()
            .id("brand-scroll")
            .flex_1()
            .min_h(px(0.0))
            .overflow_y_scrollbar();
        v_flex()
            .id("brand-root")
            .size_full()
            .bg(bg)
            .text_color(fg)
            .child(
                NorelTitlebar::new(preset.display_name().to_owned())
                    .subtitle("Custom Theme + Nested NorelScopeBox"),
            )
            .child(body.p(px(18.0)).child(content))
    }
}

fn main() {
    let preset = build_studio_amber_preset(ThemeMode::Light);
    NorelApp::new("Studio Amber")
        .custom_preset(preset)
        .run(CustomBrandView::new);
}
