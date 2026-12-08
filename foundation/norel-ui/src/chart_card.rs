//! Six-language data-visualization card ([`NorelChartCard`]) and HCT series legend
//! ([`NorelChartLegendItem`]) wired to [`active_data_palette_for_scope`].

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{
    AnyElement, App, Div, FontWeight as Fw, Hsla, IntoElement, ParentElement as _, Pixels,
    Refineable as _, RenderOnce, SharedString, StyleRefinement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::spec::{BorderStyle, NorelScope, StyleSpec};

use crate::badge::{NorelBadge, NorelBadgeVariant};
use crate::scope::{resolve_scoped_preset, scoped_backdrop, scoped_heading_font};
use crate::surface::NorelSurface;
use crate::theme_bridge::{
    NorelDataPalette, active_data_palette_for_scope, color_with_alpha, norel_mono_font,
    rgba_to_hsla,
};

/// Default chart body height in logical pixels (matching upstream `PlotElement` `Size::full()`).
pub const DEFAULT_CHART_HEIGHT_PX: f32 = 200.0;

#[derive(Debug, Clone, Copy, PartialEq)]
enum LegendColorSource {
    Series(usize),
    Custom(Hsla),
}

/// Legend entry rendered beneath a [`NorelChartCard`], pulling its swatch from either the active
/// scoped [`NorelDataPalette`] series index or an explicit custom [`Hsla`] color.
#[derive(Debug, Clone, PartialEq)]
pub struct NorelChartLegendItem {
    color: LegendColorSource,
    label: SharedString,
    value: Option<SharedString>,
}

impl NorelChartLegendItem {
    fn from_source(color: LegendColorSource, label: impl Into<SharedString>) -> Self {
        Self {
            color,
            label: label.into(),
            value: None,
        }
    }

    /// Creates a legend item bound to categorical HCT series `index` (wraps modulo `8`).
    #[must_use]
    pub fn series(index: usize, label: impl Into<SharedString>) -> Self {
        Self::from_source(LegendColorSource::Series(index), label)
    }

    /// Creates a legend item using an explicit custom [`Hsla`] swatch color.
    #[must_use]
    pub fn custom(color: Hsla, label: impl Into<SharedString>) -> Self {
        Self::from_source(LegendColorSource::Custom(color), label)
    }

    /// Attaches an optional formatted metric value rendered beside the legend label.
    #[must_use]
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Resolves this legend item's swatch color against `palette`.
    #[must_use]
    pub const fn resolve_color(&self, palette: &NorelDataPalette) -> Hsla {
        match self.color {
            LegendColorSource::Series(idx) => palette.series(idx),
            LegendColorSource::Custom(color) => color,
        }
    }
}

#[derive(Default)]
struct ChartMeta {
    subtitle: Option<SharedString>,
    metric: Option<SharedString>,
    delta: Option<(SharedString, NorelBadgeVariant)>,
    legend: Vec<NorelChartLegendItem>,
    caption: Option<SharedString>,
    header_action: Option<AnyElement>,
    scope: Option<NorelScope>,
    style: StyleRefinement,
}

/// Six-language card framing an upstream chart (`AreaChart`, `BarChart`, `LineChart`,
/// `CandlestickChart`, etc.) with headline metric, delta badge, HCT legend, and caption.
#[derive(IntoElement)]
pub struct NorelChartCard {
    title: SharedString,
    chart: AnyElement,
    chart_height: Pixels,
    meta: ChartMeta,
}

macro_rules! chart_ops {
    ($($(#[$m:meta])* $f:ident($($a:ident: $t:ty),*) => $body:expr;)*) => {
        $($(#[$m])* #[must_use] pub fn $f(mut self, $($a: $t),*) -> Self { $body(&mut self, $($a),*); self })*
    };
}

impl NorelChartCard {
    /// Creates a chart card titled `title` hosting `chart` at the default `200px` height.
    #[must_use]
    pub fn new(title: impl Into<SharedString>, chart: impl IntoElement) -> Self {
        Self {
            title: title.into(),
            chart: chart.into_any_element(),
            chart_height: px(DEFAULT_CHART_HEIGHT_PX),
            meta: ChartMeta::default(),
        }
    }

    chart_ops! {
        /// Sets an optional muted subtitle beneath the card title.
        subtitle(v: impl Into<SharedString>) => |s: &mut Self, v| s.meta.subtitle = Some(Into::into(v));
        /// Displays a prominent summary metric value above the chart.
        metric(v: impl Into<SharedString>) => |s: &mut Self, v| s.meta.metric = Some(Into::into(v));
        /// Displays a semantic delta [`NorelBadge`] beside the summary metric.
        delta(text: impl Into<SharedString>, variant: NorelBadgeVariant) => |s: &mut Self, t, v| s.meta.delta = Some((Into::into(t), v));
        /// Sets an optional explanatory footer caption beneath the chart and legend.
        caption(v: impl Into<SharedString>) => |s: &mut Self, v| s.meta.caption = Some(Into::into(v));
        /// Places a trailing action element on the right side of the header row.
        header_action(action: impl IntoElement) => |s: &mut Self, a| s.meta.header_action = Some(IntoElement::into_any_element(a));
        /// Sets the explicit chart viewport height (default `200px`).
        chart_height(height: Pixels) => |s: &mut Self, h: Pixels| s.chart_height = h.max(px(0.0));
        /// Applies a local [`NorelScope`] override to the card, badge, heading, and data palette.
        scope(scope: NorelScope) => |s: &mut Self, sc| s.meta.scope = Some(sc);
    }

    /// Sets the legend items rendered beneath the chart body.
    #[must_use]
    pub fn legend(mut self, items: impl IntoIterator<Item = NorelChartLegendItem>) -> Self {
        self.meta.legend = items.into_iter().collect();
        self
    }
}

impl Styled for NorelChartCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.meta.style
    }
}

const fn legend_swatch_radius(style: &StyleSpec) -> f32 {
    match style.border_style {
        BorderStyle::BoldInk => 0.0,
        _ if style.radius.sm <= 4.0 => 2.0,
        _ => 4.0,
    }
}

fn full_row() -> Div {
    h_flex().w_full().min_w(px(0.0))
}
fn text_div(sz: f32, color: Hsla) -> Div {
    div().text_size(px(sz)).text_color(color)
}

fn render_legend_row(
    items: Vec<NorelChartLegendItem>,
    pal: &NorelDataPalette,
    st: &StyleSpec,
    mono: SharedString,
) -> Div {
    let fg = rgba_to_hsla(st.colors.on_surface);
    let muted = rgba_to_hsla(st.colors.on_surface_muted);
    let (sz, r) = (st.typography.caption_px, px(legend_swatch_radius(st)));
    let row = full_row().flex_wrap().items_center();
    row.gap_x(px(14.0))
        .gap_y(px(6.0))
        .children(items.into_iter().map(|it| {
            let dot = div()
                .flex_shrink_0()
                .size(px(8.0))
                .rounded(r)
                .bg(it.resolve_color(pal));
            let val = it.value.map(|v| {
                text_div(sz, fg)
                    .font_family(mono.clone())
                    .font_weight(Fw::MEDIUM)
                    .child(v)
            });
            h_flex()
                .items_center()
                .gap(px(6.0))
                .child(dot)
                .child(text_div(sz, muted).child(it.label))
                .when_some(val, |r, el| r.child(el))
        }))
}

fn render_header(
    (title, sub, act): (SharedString, Option<SharedString>, Option<AnyElement>),
    (font, st, bold): (SharedString, &StyleSpec, bool),
) -> Div {
    let (fg, muted) = (
        rgba_to_hsla(st.colors.on_surface),
        rgba_to_hsla(st.colors.on_surface_muted),
    );
    let wt = if bold { Fw::EXTRA_BOLD } else { Fw::SEMIBOLD };
    let t = text_div(st.typography.subheading_px, fg)
        .font_family(font)
        .font_weight(wt)
        .child(title);
    let mut left = v_flex().flex_1().min_w(px(0.0));
    left = left.gap(px(2.0)).child(t);
    if let Some(s) = sub {
        left = left.child(text_div(st.typography.caption_px, muted).child(s));
    }
    let mut row = full_row().items_start().justify_between();
    row = row.gap(px(10.0)).child(left);
    row.when_some(act, |r, el| r.child(div().flex_shrink_0().child(el)))
}

impl RenderOnce for NorelChartCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let sc = self.meta.scope;
        let preset = resolve_scoped_preset(sc.as_ref(), cx);
        let pal = active_data_palette_for_scope(sc.as_ref(), cx);
        let bd = scoped_backdrop(&preset, sc.as_ref(), cx);
        let font = scoped_heading_font(&preset, cx);
        let st = &preset.style;
        let bold = st.border_style == BorderStyle::BoldInk;
        let fg = rgba_to_hsla(st.colors.on_surface);
        let muted = rgba_to_hsla(st.colors.on_surface_muted);
        let a = if bd.is_translucent() && !bold {
            st.backdrop_alpha.border_alpha
        } else {
            1.0
        };
        let rule = match bold {
            true => rgba_to_hsla(st.colors.outline),
            false => color_with_alpha(st.colors.outline_variant, a),
        };
        let delta = self.meta.delta.map(|(t, v)| {
            NorelBadge::new(t)
                .variant(v)
                .small()
                .when_some(sc, NorelBadge::scope)
        });
        let metric_row = (self.meta.metric.is_some() || delta.is_some()).then(|| {
            let m = self.meta.metric.map(|v| {
                let sz = st.typography.heading_px.max(20.0);
                text_div(sz, fg)
                    .font_family(font.clone())
                    .font_weight(Fw::BOLD)
                    .child(v)
            });
            let r = full_row().flex_wrap().items_center();
            r.gap(px(8.0))
                .when_some(m, |r, el| r.child(el))
                .when_some(delta, |r, b| r.child(b))
        });
        let hdr = render_header(
            (self.title, self.meta.subtitle, self.meta.header_action),
            (font, st, bold),
        );
        let legend = (!self.meta.legend.is_empty())
            .then(|| render_legend_row(self.meta.legend, &pal, st, norel_mono_font(cx)));
        let cap = self.meta.caption.map(|txt| {
            let d = text_div(st.typography.caption_px, muted)
                .w_full()
                .pt(px(8.0));
            (if bold { d.border_t_2() } else { d.border_t_1() })
                .border_color(rule)
                .child(txt)
        });
        let mut s = NorelSurface::panel().flex().flex_col();
        s = s.w_full().min_w(px(0.0)).p(px(14.0)).gap(px(10.0));
        if let Some(local) = sc {
            s = s.scope(local);
        }
        s.style().refine(&self.meta.style);
        let body = div()
            .w_full()
            .min_w(px(0.0))
            .h(self.chart_height)
            .child(self.chart);
        s.child(hdr)
            .when_some(metric_row, |c, r| c.child(r))
            .child(body)
            .when_some(legend, |c, el| c.child(el))
            .when_some(cap, |c, el| c.child(el))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::hsla;
    use norel_design::{
        preset::{DesignPreset, SeedColor},
        spec::ThemeMode as M,
    };

    #[test]
    fn legend_resolution_and_chart_card_builders_match_contract() {
        let tonal = DesignPreset::tonal(M::Dark, SeedColor::Indigo);
        let pal = NorelDataPalette::from_data_palette(&tonal.style.colors.data);
        let s0 = NorelChartLegendItem::series(0, "Frame").value("4.2 ms");
        let s8 = NorelChartLegendItem::series(8, "W");
        let cc = hsla(0.42, 0.7, 0.5, 1.0);
        let cust = NorelChartLegendItem::custom(cc, "Target").value("16.6 ms");
        assert!(s0.resolve_color(&pal) == pal.series(0) && s8.resolve_color(&pal) == pal.series(0));
        assert!(cust.resolve_color(&pal) == cc && s0.value.as_deref() == Some("4.2 ms"));

        let sc = NorelScope::new().with_border_style(BorderStyle::BoldInk);
        let def = NorelChartCard::new("Telemetry", div());
        assert!(def.chart_height == px(DEFAULT_CHART_HEIGHT_PX) && def.meta.legend.is_empty());

        let c = NorelChartCard::new("Contrast", div())
            .subtitle("WCAG")
            .metric("7.8 : 1");
        let c = c.delta("+0.6 AAA", NorelBadgeVariant::Success);
        let c = c.legend([s0, NorelChartLegendItem::series(1, "Sec").value("5.1")]);
        let c = c
            .caption("6 presets")
            .header_action(div())
            .chart_height(px(240.0))
            .scope(sc);
        assert!(
            c.meta.subtitle.as_deref() == Some("WCAG")
                && c.meta.metric.as_deref() == Some("7.8 : 1")
        );
        assert!(c.meta.delta.as_ref().map(|d| d.1) == Some(NorelBadgeVariant::Success));
        assert!(c.meta.legend.len() == 2 && c.meta.caption.as_deref() == Some("6 presets"));
        assert!(
            c.meta.header_action.is_some()
                && c.chart_height == px(240.0)
                && c.meta.scope == Some(sc)
        );
        let sw = DesignPreset::swiss(M::Light);
        assert!(legend_swatch_radius(&sw.style) == 0.0 && legend_swatch_radius(&tonal.style) > 0.0);
    }
}
