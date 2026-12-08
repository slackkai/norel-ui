//! Six-language HCT data-visualization showcase (`AreaChart`, `BarChart`, `CandlestickChart`)
//! framed inside [`NorelChartCard`] with `.appear(false)` for guaranteed 0.00% idle CPU.

use gpui_kit::component::v_flex;
use gpui_kit::{
    App, Corners, Div, IntoElement, ParentElement as _, Pixels, RenderOnce, Styled as _,
    ViewElement, Window, div, px,
};
use norel_design::DesignPreset;
use norel_ui::upstream::{AreaChart, BarChart, CandlestickChart};
use norel_ui::{
    NorelBadgeVariant, NorelChartCard, NorelChartLegendItem, NorelDataPalette,
    active_chart_palette, active_design_preset,
};

use crate::theme_ext::render_section_label;

#[derive(Clone, Copy)]
struct CadencePoint {
    month: &'static str,
    render_ms: f32,
    layout_ms: f32,
}

#[derive(Clone, Copy)]
struct PresetContrastBar {
    preset: &'static str,
    ratio: f32,
    series_ix: usize,
}

#[derive(Clone, Copy)]
struct SessionCandle {
    session: &'static str,
    open: f32,
    high: f32,
    low: f32,
    close: f32,
}

const fn pt(month: &'static str, render_ms: f32, layout_ms: f32) -> CadencePoint {
    CadencePoint {
        month,
        render_ms,
        layout_ms,
    }
}

const fn bar(preset: &'static str, ratio: f32, series_ix: usize) -> PresetContrastBar {
    PresetContrastBar {
        preset,
        ratio,
        series_ix,
    }
}

const fn candle(
    session: &'static str,
    open: f32,
    high: f32,
    low: f32,
    close: f32,
) -> SessionCandle {
    SessionCandle {
        session,
        open,
        high,
        low,
        close,
    }
}

const CADENCE_DATA: [CadencePoint; 8] = [
    pt("Jan", 5.8, 2.6),
    pt("Feb", 5.4, 2.4),
    pt("Mar", 5.1, 2.2),
    pt("Apr", 4.8, 2.1),
    pt("May", 4.6, 2.0),
    pt("Jun", 4.4, 1.9),
    pt("Jul", 4.3, 1.8),
    pt("Aug", 4.2, 1.8),
];

const CONTRAST_BARS: [PresetContrastBar; 6] = [
    bar("Precision", 11.8, 0),
    bar("Tonal", 10.4, 1),
    bar("Paper", 13.2, 2),
    bar("Atmos", 11.1, 3),
    bar("Tactile", 12.6, 4),
    bar("Swiss", 16.4, 5),
];

const SESSION_CANDLES: [SessionCandle; 8] = [
    candle("S1", 82.0, 88.5, 79.0, 86.2),
    candle("S2", 86.2, 91.0, 84.0, 89.4),
    candle("S3", 89.4, 90.8, 83.2, 85.1),
    candle("S4", 85.1, 92.4, 84.5, 91.0),
    candle("S5", 91.0, 94.2, 87.8, 88.6),
    candle("S6", 88.6, 95.8, 88.0, 94.5),
    candle("S7", 94.5, 96.2, 90.4, 92.1),
    candle("S8", 92.1, 98.4, 91.5, 97.2),
];

struct StudioChartsGrid;

impl IntoElement for StudioChartsGrid {
    type Element = ViewElement<Self>;

    fn into_element(self) -> Self::Element {
        ViewElement::new(self)
    }
}

impl RenderOnce for StudioChartsGrid {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = active_chart_palette(cx);
        let preset = active_design_preset(cx);
        let bar_radius = px(preset.style.radius.sm.min(6.0));

        v_flex()
            .w_full()
            .min_w(px(0.0))
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .w_full()
                    .min_w(px(0.0))
                    .gap(px(12.0))
                    .child(render_area_card(palette))
                    .child(render_bar_card(palette, bar_radius)),
            )
            .child(render_candlestick_card(palette))
    }
}

fn render_area_card(palette: NorelDataPalette) -> NorelChartCard {
    let chart = AreaChart::new(CADENCE_DATA)
        .id("studio-frame-cadence-area")
        .accessibility_label("Monthly p95 render and layout latency")
        .x(|d| d.month)
        .y(|d| d.render_ms)
        .stroke(palette.series(0))
        .fill(palette.series_alpha(0, 0.22))
        .natural()
        .name("Render p95")
        .y(|d| d.layout_ms)
        .stroke(palette.series(2))
        .fill(palette.series_alpha(2, 0.16))
        .natural()
        .name("Layout p95")
        .y_axis(true)
        .y_tick_count(4)
        .y_tick_format(|v| format!("{v:.0}ms"))
        .appear(false);

    NorelChartCard::new("Render Frame Cadence", chart)
        .subtitle("Monthly p95 frame render and layout duration")
        .metric("4.2 ms")
        .delta("-18% YoY", NorelBadgeVariant::Success)
        .legend([
            NorelChartLegendItem::series(0, "Render p95").value("4.2 ms"),
            NorelChartLegendItem::series(2, "Layout p95").value("1.8 ms"),
        ])
        .caption("HCT categorical series synchronized with the active theme palette.")
        .chart_height(px(188.0))
        .flex_1()
        .min_w(px(280.0))
}

fn render_bar_card(palette: NorelDataPalette, bar_radius: Pixels) -> NorelChartCard {
    let chart = BarChart::new(CONTRAST_BARS)
        .id("studio-contrast-headroom-bar")
        .accessibility_label("Primary contrast headroom by design preset")
        .band(|d| d.preset)
        .value(|d| d.ratio)
        .fill(move |d, _, _, _| palette.series(d.series_ix))
        .corner_radii(Corners {
            top_left: bar_radius,
            top_right: bar_radius,
            bottom_left: px(0.0),
            bottom_right: px(0.0),
        })
        .value_axis(true)
        .value_tick_count(4)
        .value_tick_format(|v| format!("{v:.0}:1"))
        .label(|d| format!("{:.1}", d.ratio))
        .appear(false);

    NorelChartCard::new("Contrast Headroom by Preset", chart)
        .subtitle("Primary foreground legibility across six built-in presets")
        .metric("12.4 : 1")
        .delta("WCAG AAA", NorelBadgeVariant::Primary)
        .legend([
            NorelChartLegendItem::series(0, "Precision"),
            NorelChartLegendItem::series(1, "Tonal"),
            NorelChartLegendItem::series(2, "Paper"),
            NorelChartLegendItem::series(3, "Atmos"),
            NorelChartLegendItem::series(4, "Tactile"),
            NorelChartLegendItem::series(5, "Swiss"),
        ])
        .caption("Per-bar HCT hues preserve graphical contrast across light, dark, and OLED modes.")
        .chart_height(px(188.0))
        .flex_1()
        .min_w(px(280.0))
}

fn render_candlestick_card(palette: NorelDataPalette) -> NorelChartCard {
    let chart = CandlestickChart::new(SESSION_CANDLES)
        .id("studio-session-range-candle")
        .accessibility_label("Session range bullish and bearish preview")
        .x(|d| d.session)
        .open(|d| d.open)
        .high(|d| d.high)
        .low(|d| d.low)
        .close(|d| d.close)
        .bullish(palette.bullish)
        .bearish(palette.bearish)
        .appear(false);

    NorelChartCard::new("Session Range Overview", chart)
        .subtitle("Open, high, low, and close variance using bullish and bearish HCT tokens")
        .metric("+6.4%")
        .delta("5 / 8 Up", NorelBadgeVariant::Success)
        .legend([
            NorelChartLegendItem::custom(palette.bullish, "Bullish").value("5 sessions"),
            NorelChartLegendItem::custom(palette.bearish, "Bearish").value("3 sessions"),
        ])
        .caption("Directional HCT tokens update automatically when switching theme mode or seed.")
        .chart_height(px(172.0))
        .w_full()
        .min_w(px(0.0))
}

/// Renders the six-language data-visualization charts section on `Lists & Data Views`.
pub(super) fn render_charts_section(preset: &DesignPreset) -> Div {
    v_flex()
        .w_full()
        .min_w(px(0.0))
        .gap(px(10.0))
        .child(render_section_label(
            "HCT Data Visualization Charts",
            preset,
        ))
        .child(StudioChartsGrid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chart_datasets_satisfy_domain_invariants() {
        assert_eq!(
            (
                CADENCE_DATA.len(),
                CONTRAST_BARS.len(),
                SESSION_CANDLES.len()
            ),
            (8, 6, 8)
        );
        assert!(
            CADENCE_DATA
                .iter()
                .all(|p| p.render_ms > p.layout_ms && p.layout_ms > 0.0)
        );
        assert!(CONTRAST_BARS.iter().all(|b| b.ratio >= 7.0));
        assert!(
            SESSION_CANDLES
                .iter()
                .all(|c| { c.low <= c.open.min(c.close) && c.high >= c.open.max(c.close) })
        );
    }
}
