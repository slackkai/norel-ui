//! Four `Code & Contract` content views (`Rust`, `Props & A11y`, `norel.toml`, `JSON`)
//! inside a paradigm-bordered `NorelSmoothScroll` code surface with zero horizontal overflow.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{
    Div, FontWeight, ParentElement as _, SharedString, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::{
    BorderStyle, ComponentEntry, ContractDiagnostic, ContractValidationReport, DesignPreset,
    DiagnosticSeverity, PropSpec,
};
use norel_ui::{NorelBadge, NorelChip, NorelSmoothScroll};

use super::code_contract::builtin_registry;
use super::{CodeView, InspectorAction, InspectorHandler, InspectorState};
use crate::theme_ext::{color_with_alpha, rgba_hsla};

const MAX_TOML_DIAGNOSTICS: usize = 3;
const COMPACT_DEFAULT_BADGE_MAX_LEN: usize = 16;

fn wrap_box() -> Div {
    div().w_full().min_w(px(0.0))
}

pub(super) fn wrap_col() -> Div {
    v_flex().w_full().min_w(px(0.0))
}

pub(super) fn wrap_row() -> Div {
    h_flex().w_full().min_w(px(0.0)).flex_wrap().items_center()
}

/// Renders the active `Code & Contract` view inside the paradigm-styled scrollable surface.
pub(super) fn render_code_contract_view(
    entry: Option<&'static ComponentEntry>,
    state: &InspectorState,
    preset: &DesignPreset,
    mono_font: &SharedString,
    on_action: InspectorHandler,
) -> Div {
    let spacing = &preset.style.spacing;
    let inner = match state.code.view {
        CodeView::Rust | CodeView::Json => {
            render_mono_code_lines(state.code.cached_text.as_ref(), preset, mono_font)
        }
        CodeView::PropsA11y => render_props_a11y_view(entry, preset, mono_font, on_action),
        CodeView::Toml => render_toml_view(
            state.code.cached_text.as_ref(),
            state.code.cached_report.as_ref(),
            preset,
            mono_font,
        ),
    };

    // Outer surface carries corner radius & border (NO overflow_hidden); inner `NorelSmoothScroll`
    // provides plain non-rounded vertical clipping with slim scrollbar.
    apply_code_surface_chrome(preset).child(
        NorelSmoothScroll::new("code-contract-content-scroll")
            .flex_1()
            .w_full()
            .min_h(px(0.0))
            .min_w(px(0.0))
            .child(
                wrap_col()
                    .px(px(spacing.md))
                    .py(px(spacing.sm))
                    .child(inner),
            ),
    )
}

fn apply_code_surface_chrome(preset: &DesignPreset) -> Div {
    let style = &preset.style;
    let colors = &style.colors;
    let bg = if style.mode.is_dark() {
        colors.surfaces.surface_container_lowest
    } else {
        colors.surfaces.surface_container_low
    };
    let base = wrap_col()
        .flex_1()
        .min_h(px(0.0))
        .rounded(px(style.radius.md))
        .bg(rgba_hsla(bg));

    match style.border_style {
        BorderStyle::BoldInk => base.border_2().border_color(rgba_hsla(colors.outline)),
        BorderStyle::EditorialRule => base
            .border_t_1()
            .border_b_1()
            .border_color(rgba_hsla(colors.outline_variant)),
        BorderStyle::None => base,
        BorderStyle::Hairline | BorderStyle::BeveledChassis => base
            .border_1()
            .border_color(rgba_hsla(colors.outline_variant)),
    }
}

fn render_mono_code_lines(text: &str, preset: &DesignPreset, mono_font: &SharedString) -> Div {
    let typo = &preset.style.typography;
    let fg = rgba_hsla(preset.style.colors.on_surface);
    let lh = px(typo.mono_px * 1.55);

    let mut stack = wrap_col();
    for line in text.lines() {
        let display = if line.is_empty() { " " } else { line }.to_string();
        stack = stack.child(
            wrap_box()
                .font_family(mono_font.clone())
                .text_size(px(typo.mono_px))
                .line_height(lh)
                .text_color(fg)
                .child(display),
        );
    }
    stack
}

fn render_props_a11y_view(
    entry: Option<&'static ComponentEntry>,
    preset: &DesignPreset,
    mono_font: &SharedString,
    on_action: InspectorHandler,
) -> Div {
    let Some(entry) = entry else {
        return muted_caption(
            "Select a component to inspect props and accessibility details.",
            preset,
        );
    };
    let typo = &preset.style.typography;

    wrap_col()
        .gap(px(12.0))
        .child(
            wrap_box()
                .text_size(px(typo.body_px))
                .line_height(px(typo.body_px * 1.45))
                .text_color(rgba_hsla(preset.style.colors.on_surface_muted))
                .child(strip_backticks(entry.summary)),
        )
        .child(render_props_list(entry.props, preset, mono_font))
        .child(render_a11y_capabilities(entry, preset))
        .child(render_compositions_section(
            entry.recommended_compositions,
            preset,
            on_action,
        ))
}

fn render_props_list(
    props: &'static [PropSpec],
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> Div {
    let colors = &preset.style.colors;
    let typo = &preset.style.typography;
    let mut stack = wrap_col()
        .gap(px(6.0))
        .child(subsection_heading("Props", preset));
    if props.is_empty() {
        return stack.child(muted_caption("No configurable builder props.", preset));
    }

    for (idx, prop) in props.iter().enumerate() {
        let row = wrap_col()
            .gap(px(3.0))
            .when(idx + 1 < props.len(), |d| {
                d.pb(px(6.0))
                    .border_b_1()
                    .border_color(color_with_alpha(colors.outline_variant, 0.55))
            })
            .child(
                wrap_row()
                    .gap(px(6.0))
                    .child(
                        div()
                            .font_family(mono_font.clone())
                            .text_size(px(typo.mono_px))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgba_hsla(colors.on_surface))
                            .child(prop.name),
                    )
                    .child(
                        div()
                            .font_family(mono_font.clone())
                            .text_size(px(typo.caption_px))
                            .text_color(rgba_hsla(colors.on_surface_muted))
                            .child(prop.type_name),
                    )
                    .child(render_prop_default(prop.default_value, preset, mono_font)),
            )
            .child(
                muted_caption(strip_backticks(prop.description), preset)
                    .line_height(px(typo.caption_px * 1.45)),
            );
        stack = stack.child(row);
    }
    stack
}

fn render_prop_default(
    value: &'static str,
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> Div {
    if value.len() <= COMPACT_DEFAULT_BADGE_MAX_LEN {
        return div().child(NorelBadge::new(value).small().neutral());
    }
    let colors = &preset.style.colors;
    div()
        .max_w_full()
        .min_w(px(0.0))
        .px(px(6.0))
        .py(px(2.0))
        .rounded(px(preset.style.radius.sm))
        .bg(rgba_hsla(colors.surfaces.surface_container_high))
        .font_family(mono_font.clone())
        .text_size(px(preset.style.typography.caption_px))
        .text_color(rgba_hsla(colors.on_surface))
        .child(value)
}

fn render_a11y_capabilities(entry: &'static ComponentEntry, preset: &DesignPreset) -> Div {
    let style = &preset.style;
    let colors = &style.colors;
    let scope = bool_badge("Scope", entry.supports_scope);
    let motion = bool_badge("Reduce motion", entry.respects_reduce_motion);

    section_block("Accessibility", preset)
        .child(
            wrap_box()
                .flex()
                .flex_wrap()
                .gap(px(6.0))
                .child(
                    NorelBadge::new(format!("Role: {}", entry.a11y_role))
                        .small()
                        .outline(),
                )
                .child(scope)
                .child(motion),
        )
        .child(
            wrap_box()
                .px(px(8.0))
                .py(px(5.0))
                .rounded(px(style.radius.sm))
                .bg(rgba_hsla(colors.surfaces.surface_container))
                .text_size(px(style.typography.caption_px))
                .line_height(px(style.typography.caption_px * 1.45))
                .text_color(rgba_hsla(colors.on_surface))
                .child(format!("⌨ {}", strip_backticks(entry.keyboard_nav))),
        )
}

fn bool_badge(name: &'static str, enabled: bool) -> NorelBadge {
    if enabled {
        NorelBadge::new(format!("{name} ✓")).small().success()
    } else {
        NorelBadge::new(format!("{name} —")).small().neutral()
    }
}

fn render_compositions_section(
    compositions: &'static [&'static str],
    preset: &DesignPreset,
    on_action: InspectorHandler,
) -> Div {
    let reg = builtin_registry();
    let mut chips = wrap_box()
        .flex()
        .flex_wrap()
        .gap(px(preset.style.spacing.xs));
    for (idx, &comp_id) in compositions.iter().enumerate() {
        let label = reg.find(comp_id).map_or(comp_id, |e| e.name);
        let cb = on_action.clone();
        chips = chips.child(
            NorelChip::new(("code-comp-ref", idx), label)
                .aria_label(format!("Inspect {label}"))
                .on_click(move |_, w, cx| cb(InspectorAction::SelectCodeComponent(comp_id), w, cx)),
        );
    }
    section_block("Works well with", preset).child(chips)
}

fn render_toml_view(
    toml_text: &str,
    report: Option<&ContractValidationReport>,
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> Div {
    let mut stack = wrap_col()
        .gap(px(10.0))
        .child(render_mono_code_lines(toml_text, preset, mono_font));
    let Some(report) = report else {
        return stack;
    };

    let mut diag_box = section_block("Contract Diagnostics", preset);
    if report.diagnostics.is_empty() {
        diag_box = diag_box.child(muted_caption(
            "All WCAG, focus-ring, and registry checks passed (0 diagnostics).",
            preset,
        ));
    } else {
        for diag in report.diagnostics.iter().take(MAX_TOML_DIAGNOSTICS) {
            diag_box = diag_box.child(render_diagnostic_row(diag, preset, mono_font));
        }
        let extra = report
            .diagnostics
            .len()
            .saturating_sub(MAX_TOML_DIAGNOSTICS);
        if extra > 0 {
            diag_box = diag_box.child(muted_caption(format!("+{extra} more diagnostics"), preset));
        }
    }
    stack = stack.child(diag_box);
    stack
}

fn render_diagnostic_row(
    diag: &ContractDiagnostic,
    preset: &DesignPreset,
    mono_font: &SharedString,
) -> Div {
    let colors = &preset.style.colors;
    let typo = &preset.style.typography;
    let code_badge = match diag.severity {
        DiagnosticSeverity::Error => NorelBadge::new(diag.code).small().danger(),
        DiagnosticSeverity::Warning => NorelBadge::new(diag.code).small().warning(),
        DiagnosticSeverity::Info => NorelBadge::new(diag.code).small().neutral(),
    };

    wrap_col()
        .gap(px(2.0))
        .child(
            wrap_row().gap(px(6.0)).child(code_badge).child(
                div()
                    .font_family(mono_font.clone())
                    .text_size(px(typo.caption_px))
                    .text_color(rgba_hsla(colors.on_surface_muted))
                    .child(diag.field.clone()),
            ),
        )
        .child(
            wrap_box()
                .text_size(px(typo.caption_px))
                .line_height(px(typo.caption_px * 1.45))
                .text_color(rgba_hsla(colors.on_surface))
                .child(strip_backticks(&diag.message)),
        )
}

fn section_block(title: &'static str, preset: &DesignPreset) -> Div {
    wrap_col()
        .gap(px(6.0))
        .pt(px(8.0))
        .border_t_1()
        .border_color(color_with_alpha(preset.style.colors.outline_variant, 0.55))
        .child(subsection_heading(title, preset))
}

fn subsection_heading(label: &'static str, preset: &DesignPreset) -> Div {
    wrap_box()
        .text_size(px(preset.style.typography.caption_px))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgba_hsla(preset.style.colors.on_surface))
        .child(label)
}

fn muted_caption(text: impl Into<SharedString>, preset: &DesignPreset) -> Div {
    wrap_box()
        .text_size(px(preset.style.typography.caption_px))
        .text_color(rgba_hsla(preset.style.colors.on_surface_muted))
        .child(text.into())
}

/// Strips literal markdown backticks from prose so raw backticks never leak into UI labels.
fn strip_backticks(raw: &str) -> String {
    raw.replace('`', "")
}
