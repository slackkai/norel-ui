use std::cell::Cell;
use std::rc::Rc;

use norel_ui::gpui_kit::component::{h_flex, v_flex};
use norel_ui::gpui_kit::{
    AppContext as _, Context, Entity, FontWeight, IntoElement, ParentElement as _, SharedString,
    Styled as _, Window, div, px,
};
use norel_ui::upstream::{AreaChart, ListState};
use norel_ui::{
    FilteredListDelegate, FilteredListModel, FormControl, FormSelectOption, FormState, NorelBadge,
    NorelBadgeSize, NorelBadgeVariant, NorelButton, NorelChartCard, NorelChartLegendItem,
    NorelListRow, NorelSmoothScroll, NorelSurface, NumberFieldOpts, ValidationMode,
    active_chart_palette, active_design_preset, norel_mono_font, rgba_to_hsla,
};

use super::DeviceMonitorApp;
use super::state::{DeviceRecord, DeviceStatus, PowerMode, StatusFilter, simulated_event_page};

pub(super) fn build_device_form(
    initial: DeviceRecord,
    w: &mut Window,
    cx: &mut Context<DeviceMonitorApp>,
) -> Entity<FormState<DeviceRecord>> {
    cx.new(|cx| {
        let mode_opts = vec![
            FormSelectOption::new(PowerMode::Eco, PowerMode::Eco.label()),
            FormSelectOption::new(PowerMode::Balanced, PowerMode::Balanced.label()),
            FormSelectOption::new(PowerMode::Performance, PowerMode::Performance.label()),
        ];
        let alerts_on = initial.alerts_enabled;
        let mut f = FormState::new(initial)
            .with_form_validate()
            .with_validation_mode(ValidationMode::OnChange)
            .bind_text("label", |d| &d.label, |d, v| d.label = v, w, cx)
            .bind_number_with(
                "sample_rate_hz",
                NumberFieldOpts::new()
                    .placeholder("1..100")
                    .invalid_message("Enter a whole number (1..100)"),
                |d| d.sample_rate_hz,
                |d, v| d.sample_rate_hz = v,
                w,
                cx,
            )
            .bind_slider(
                "max_temp_c",
                (35.0..=95.0, 1.0),
                |d| d.max_temp_c,
                |d, v| d.max_temp_c = v,
                w,
                cx,
            )
            .bind_select(
                "power_mode",
                mode_opts,
                |d| d.power_mode,
                |d, v| d.power_mode = v,
                w,
                cx,
            )
            .bind_optional_number_with(
                "alert_threshold_c",
                NumberFieldOpts::new()
                    .placeholder("e.g. 68")
                    .invalid_message("Enter a temperature in °C")
                    .cleanable(true),
                |d| d.alert_threshold_c,
                |d, v| d.alert_threshold_c = v,
                w,
                cx,
            );
        f.set_field_visible("alert_threshold_c", alerts_on, cx);
        f
    })
}

pub(super) fn build_device_list(
    records: Vec<DeviceRecord>,
    active_key: Option<String>,
    filter: Rc<Cell<StatusFilter>>,
    w: &mut Window,
    cx: &mut Context<DeviceMonitorApp>,
) -> Entity<ListState<FilteredListDelegate<String, DeviceRecord>>> {
    let model = FilteredListModel::new(
        records,
        |d: &DeviceRecord| d.id.clone(),
        move |d, q| d.matches_query(q, filter.get()),
    )
    .with_active_key(active_key);
    let delegate = FilteredListDelegate::new(model, |d, active, _, _| {
        let (variant, lbl) = status_badge_style(d.status);
        NorelListRow::new(
            SharedString::from(format!("dev-{}", d.id)),
            SharedString::from(d.label.clone()),
        )
        .subtitle(format!(
            "{} · {} · {} Hz",
            d.id, d.subsystem, d.sample_rate_hz
        ))
        .active(active)
        .trailing(
            NorelBadge::new(lbl)
                .size(NorelBadgeSize::Small)
                .variant(variant),
        )
    });
    cx.new(|cx| delegate.into_list_state(true, w, cx))
}

pub(super) fn status_badge_style(status: DeviceStatus) -> (NorelBadgeVariant, &'static str) {
    match status {
        DeviceStatus::Online => (NorelBadgeVariant::Success, status.label()),
        DeviceStatus::Fault => (NorelBadgeVariant::Danger, status.label()),
        DeviceStatus::Offline => (NorelBadgeVariant::Neutral, status.label()),
    }
}

pub(super) fn render_telemetry_pane(
    app: &DeviceMonitorApp,
    cx: &Context<DeviceMonitorApp>,
) -> impl IntoElement + use<> {
    let pal = active_chart_palette(cx);
    let mono = norel_mono_font(cx);
    let snap = app.telemetry.read(cx).data().cloned();
    let (chart_card, kpi_row) = if let Some(s) = snap {
        let area = AreaChart::new(s.points)
            .id("dev-telemetry-chart")
            .appear(false)
            .x(|p| p.label.clone())
            .y(|p| p.temp_c)
            .stroke(pal.series(0))
            .fill(pal.series_alpha(0, 0.24))
            .natural()
            .name("Temp °C")
            .y(|p| p.load_pct)
            .stroke(pal.series(1))
            .fill(pal.series_alpha(1, 0.16))
            .natural()
            .name("Load %");
        let (badge_var, badge_txt) = status_badge_style(s.status);
        let card = NorelChartCard::new("Simulated Telemetry (No Real Hardware)", area)
            .metric(format!("{:.1} °C", s.latest_temp_c))
            .delta(badge_txt, badge_var)
            .legend(vec![
                NorelChartLegendItem::series(0, "Temp").value(format!("{:.1} °C", s.latest_temp_c)),
                NorelChartLegendItem::series(1, "Load").value(format!("{:.0}%", s.latest_load_pct)),
            ])
            .chart_height(px(168.0));
        let kpis = h_flex()
            .w_full()
            .flex_wrap()
            .gap(px(8.0))
            .child(metric_pill(
                "Bus Voltage",
                format!("{:.2} V", s.latest_voltage_v),
                &mono,
                cx,
            ))
            .child(metric_pill(
                "Loop Latency",
                format!("{:.1} ms", s.latest_latency_ms),
                &mono,
                cx,
            ))
            .child(metric_pill(
                "Stream Rate",
                format!("{} Hz", app.stream_hz),
                &mono,
                cx,
            ));
        (card.into_any_element(), kpis.into_any_element())
    } else {
        (div().into_any_element(), div().into_any_element())
    };

    NorelSmoothScroll::new("dev-telemetry-scroll")
        .size_full()
        .child(
            v_flex()
                .w_full()
                .p(px(12.0))
                .gap(px(12.0))
                .child(chart_card)
                .child(kpi_row)
                .child(render_event_log_card(app, &mono, cx)),
        )
}

fn render_event_log_card(
    app: &DeviceMonitorApp,
    mono: &SharedString,
    cx: &Context<DeviceMonitorApp>,
) -> impl IntoElement + use<> {
    let st = active_design_preset(cx).style;
    let ev = app.events.read(cx);
    let rows = ev.items().iter().map(|entry| {
        let variant = if entry.severity == "WARN" {
            NorelBadgeVariant::Warning
        } else {
            NorelBadgeVariant::Neutral
        };
        h_flex()
            .w_full()
            .items_center()
            .gap(px(8.0))
            .text_size(px(st.typography.caption_px))
            .child(
                NorelBadge::new(entry.severity)
                    .size(NorelBadgeSize::Small)
                    .variant(variant),
            )
            .child(
                div()
                    .font_family(mono.clone())
                    .child(entry.timestamp.clone()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .truncate()
                    .child(entry.message.clone()),
            )
    });
    let has_more = ev.has_more();
    let loading_more = ev.is_loading_more();
    NorelSurface::panel()
        .w_full()
        .p(px(12.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!("Event Log ({})", ev.items().len())),
                )
                .child(
                    NorelButton::new("dev-load-more")
                        .outline()
                        .xsmall()
                        .label(if loading_more {
                            "Loading..."
                        } else {
                            "Load More"
                        })
                        .disabled(!has_more || loading_more)
                        .on_click(cx.listener(|a, _, _, cx| {
                            if let Some(id) = a.coordinator.active_list_key() {
                                a.events.update(cx, |p, cx| {
                                    let _ = p.load_more(cx, move |page| async move {
                                        Ok(simulated_event_page(&id, page))
                                    });
                                });
                            }
                        })),
                ),
        )
        .children(rows)
}

pub(super) fn render_params_pane(
    app: &DeviceMonitorApp,
    cx: &Context<DeviceMonitorApp>,
) -> impl IntoElement + use<> {
    let form = app.form.read(cx);
    let temp_readout = SharedString::from(format!("{:.0} °C", form.draft().max_temp_c));
    let panel = NorelSurface::panel()
        .w_full()
        .p(px(14.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child("Simulated Parameters"),
        )
        .child(form.text_field_with("label", "Device Alias", true, None))
        .child(form.text_field_with("sample_rate_hz", "Telemetry Rate (Hz)", true, None))
        .child(form.slider_field("max_temp_c", "Thermal Ceiling", Some(temp_readout), cx))
        .child(form.select_field::<PowerMode>(
            "power_mode",
            "Power Profile",
            "Choose profile",
            false,
            true,
        ))
        .child(FormControl::switch(
            &app.form,
            "alerts_enabled",
            "Enable Thermal Alerts",
            |d| d.alerts_enabled,
            |d, on| d.alerts_enabled = on,
            cx,
        ))
        .child(form.text_field_with(
            "alert_threshold_c",
            "Alert Threshold (°C)",
            true,
            Some("Must not exceed thermal ceiling".into()),
        ));
    NorelSmoothScroll::new("dev-params-scroll")
        .size_full()
        .child(div().w_full().p(px(12.0)).child(panel))
}

fn metric_pill(
    label: &'static str,
    value: String,
    mono: &SharedString,
    cx: &Context<DeviceMonitorApp>,
) -> impl IntoElement + use<> {
    let st = active_design_preset(cx).style;
    NorelSurface::panel()
        .px(px(10.0))
        .py(px(6.0))
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .text_size(px(st.typography.caption_px))
                .text_color(rgba_to_hsla(st.colors.on_surface_muted))
                .child(label),
        )
        .child(
            div()
                .font_family(mono.clone())
                .font_weight(FontWeight::SEMIBOLD)
                .child(value),
        )
}
