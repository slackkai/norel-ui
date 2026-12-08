//! `Code & Contract` right-drawer tab: lazy registry/contract cache, component chip strip,
//! entry header, gliding view tabs, and live contract validation footer.

use std::fmt::Write as _;
use std::sync::OnceLock;

use gpui_kit::component::{IconName, h_flex};
use gpui_kit::{
    Div, FontWeight, ParentElement as _, SharedString, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use norel_design::{
    ComponentEntry, ComponentRegistry, ContractValidationReport, DesignContract, DesignPreset,
    PlatformCapabilities, ShellLayoutKind,
};
use norel_ui::{
    NorelBadge, NorelButton, NorelButtonSize, NorelChip, NorelSmoothScroll, NorelTabItem, NorelTabs,
};

use super::code_contract_views::{render_code_contract_view, wrap_col, wrap_row};
use super::drawer_tabs::CODE_WIDTH_NARROW_PX;
use super::{
    CodeContractState, CodeView, InspectorAction, InspectorHandler, InspectorRenderProps,
    InspectorState,
};
use crate::theme_ext::{color_with_alpha, rgba_hsla};

/// Lazily initialized static built-in 63-entry [`ComponentRegistry`] (zero per-frame allocs).
#[must_use]
pub(crate) fn builtin_registry() -> &'static ComponentRegistry {
    static REGISTRY: OnceLock<ComponentRegistry> = OnceLock::new();
    REGISTRY.get_or_init(ComponentRegistry::builtin)
}

/// Synchronizes component selection on page navigation, auto-enabling `show_all = true` for pages
/// without dedicated registry entries (`colors`, `typography`).
pub fn sync_code_contract_for_page(code: &mut CodeContractState, page_slug: &str) {
    let reg = builtin_registry();
    let page_entries = reg.for_studio_page(page_slug);
    code.show_all = page_entries.is_empty();
    code.selected_id = page_entries
        .first()
        .copied()
        .or_else(|| reg.components.first())
        .map(|e| e.id);
    code.dirty = true;
}

/// Toggles between page-scoped entries and all 63 registry entries.
pub fn toggle_show_all_components(code: &mut CodeContractState, page_slug: &str) {
    let reg = builtin_registry();
    let page_entries = reg.for_studio_page(page_slug);
    if code.show_all && !page_entries.is_empty() {
        code.show_all = false;
        let in_page = code
            .selected_id
            .is_some_and(|id| page_entries.iter().any(|e| e.id == id));
        if !in_page {
            code.selected_id = page_entries.first().map(|e| e.id);
        }
    } else {
        code.show_all = true;
        code.selected_id = code
            .selected_id
            .or_else(|| reg.components.first().map(|e| e.id));
    }
    code.dirty = true;
}

/// Selects a component entry by ID, expanding to `"All (63)"` when jumping across pages.
pub fn select_code_component(code: &mut CodeContractState, id: &'static str, page_slug: &str) {
    let Some(entry) = builtin_registry().find(id) else {
        return;
    };
    if !code.show_all && !entry.studio_page_slug.eq_ignore_ascii_case(page_slug) {
        code.show_all = true;
    }
    code.selected_id = Some(entry.id);
    code.dirty = true;
}

/// Resolves the active [`ComponentEntry`] with safe fallback to the first visible item.
#[must_use]
pub(super) fn resolve_active_entry(
    code: &CodeContractState,
    page_slug: &str,
) -> Option<&'static ComponentEntry> {
    let reg = builtin_registry();
    code.selected_id
        .and_then(|id| reg.find(id))
        .or_else(|| reg.for_studio_page(page_slug).into_iter().next())
        .or_else(|| reg.components.first())
}

/// Recomputes `cached_text` and `cached_report` ONLY when `code.dirty` is set.
pub fn refresh_code_contract_cache(
    code: &mut CodeContractState,
    preset: &DesignPreset,
    caps: PlatformCapabilities,
    page_slug: &str,
) {
    if !code.dirty {
        return;
    }
    if !code.show_all && builtin_registry().for_studio_page(page_slug).is_empty() {
        code.show_all = true;
    }
    let entry = resolve_active_entry(code, page_slug);
    code.selected_id = entry.map(|e| e.id);

    let contract = DesignContract::from_preset(preset, "my-norel-app");
    let report = contract.validate(caps);
    let text = match code.view {
        CodeView::Rust => entry.map_or_else(String::new, |e| e.example_rust.to_string()),
        CodeView::PropsA11y => entry.map_or_else(String::new, format_props_a11y_copy_text),
        CodeView::Toml => contract.to_toml(),
        CodeView::Json => entry.map_or_else(
            || "{}".to_string(),
            |e| {
                e.to_json_pretty()
                    .unwrap_or_else(|err| format!("// JSON error: {err}"))
            },
        ),
    };
    code.cached_text = text.into();
    code.cached_report = Some(report);
    code.dirty = false;
}

fn format_props_a11y_copy_text(entry: &ComponentEntry) -> String {
    let mut out = String::new();
    let (sc, rm) = (
        if entry.supports_scope { "yes" } else { "no" },
        if entry.respects_reduce_motion {
            "yes"
        } else {
            "no"
        },
    );
    let _ = writeln!(
        out,
        "{} ({})\n{}\nRole: {} | Keyboard: {} | Scope: {sc} | Reduce motion: {rm}",
        entry.name, entry.module_path, entry.summary, entry.a11y_role, entry.keyboard_nav
    );
    for p in entry.props {
        let _ = writeln!(
            out,
            "- {}: {} = {} — {}",
            p.name, p.type_name, p.default_value, p.description
        );
    }
    if !entry.recommended_compositions.is_empty() {
        let _ = writeln!(
            out,
            "Works well with: {}",
            entry.recommended_compositions.join(", ")
        );
    }
    out
}

/// Renders the `Code & Contract` body (chip strip, entry header, view tabs, scrollable content).
pub(super) fn render_code_contract_body(
    props: &InspectorRenderProps<'_>,
    on_action: InspectorHandler,
) -> Div {
    let (state, preset) = (props.state, props.preset);
    let narrow = props.width <= px(CODE_WIDTH_NARROW_PX + 0.5);
    let entry = resolve_active_entry(&state.code, props.page_slug);
    let view = render_code_contract_view(entry, state, preset, props.mono_font, on_action.clone());
    let (pad_x, pad_y, gap) = if narrow {
        (10.0, 8.0, 8.0)
    } else {
        (12.0, 10.0, 10.0)
    };
    let chip_strip = render_chip_strip(&state.code, entry, props, narrow, on_action.clone());

    wrap_col()
        .flex_1()
        .min_h(px(0.0))
        .px(px(pad_x))
        .py(px(pad_y))
        .gap(px(gap))
        .child(chip_strip)
        .when_some(entry, |d, e| {
            d.child(render_entry_header(
                e,
                preset,
                props.mono_font,
                props.serif_font,
            ))
        })
        .child(render_view_tabs(state.code.view, narrow, on_action))
        .child(view)
}

fn render_chip_strip(
    code: &CodeContractState,
    active: Option<&'static ComponentEntry>,
    props: &InspectorRenderProps<'_>,
    narrow: bool,
    on_action: InspectorHandler,
) -> Div {
    let reg = builtin_registry();
    let page_entries = reg.for_studio_page(props.page_slug);
    let show_all = code.show_all || page_entries.is_empty();
    let visible: Vec<&'static ComponentEntry> = if show_all {
        reg.components.iter().collect()
    } else {
        page_entries
    };
    let active_id = active.map(|e| e.id);
    let style = &props.preset.style;
    let colors = &style.colors;
    let toggle_cb = on_action.clone();

    let cap = px(style.typography.caption_px);
    let title = h_flex()
        .flex_1()
        .min_w(px(0.0))
        .items_center()
        .gap(px(5.0))
        .child(
            div()
                .text_size(cap)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba_hsla(colors.on_surface))
                .whitespace_nowrap()
                .child("On this page"),
        )
        .child(
            div()
                .min_w(px(0.0))
                .truncate()
                .text_size(cap)
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child(props.page_label),
        );
    let all_chip = NorelChip::new("code-contract-toggle-all", format!("All ({})", reg.len()))
        .selected(show_all)
        .aria_label("Toggle all components")
        .on_click(move |_, w, cx| toggle_cb(InspectorAction::ToggleShowAllComponents, w, cx));
    let header = h_flex()
        .w_full()
        .min_w(px(0.0))
        .justify_between()
        .items_center()
        .gap(px(6.0))
        .child(title)
        .child(all_chip);

    let mut chips = wrap_row().gap(px(style.spacing.xs));
    for (idx, entry) in visible.iter().enumerate() {
        let (id, cb) = (entry.id, on_action.clone());
        chips = chips.child(
            NorelChip::new(("code-comp-chip", idx), entry.name)
                .selected(active_id == Some(id))
                .on_click(move |_, w, cx| cb(InspectorAction::SelectCodeComponent(id), w, cx)),
        );
    }

    let host = if visible.len() > 8 {
        let host_h = if narrow { px(68.0) } else { px(96.0) };
        let padded = chips.pb(px(8.0)).pr(px(6.0));
        div().w_full().min_w(px(0.0)).h(host_h).child(
            NorelSmoothScroll::new("code-contract-chips-scroll")
                .size_full()
                .min_w(px(0.0))
                .child(padded),
        )
    } else {
        chips
    };

    wrap_col().gap(px(6.0)).child(header).child(host)
}

fn render_entry_header(
    entry: &'static ComponentEntry,
    preset: &DesignPreset,
    mono_font: &SharedString,
    serif_font: &SharedString,
) -> Div {
    let style = &preset.style;
    let colors = &style.colors;
    let is_editorial =
        style.use_serif_headings || style.shell_layout == ShellLayoutKind::EditorialCanvas;

    wrap_col()
        .gap(px(2.0))
        .child(
            wrap_row()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(style.typography.subheading_px))
                        .font_weight(FontWeight::SEMIBOLD)
                        .when(is_editorial, |d| d.font_family(serif_font.clone()))
                        .text_color(rgba_hsla(colors.on_surface))
                        .child(entry.name),
                )
                .child(NorelBadge::new(entry.category.label()).small().primary()),
        )
        .child(
            div()
                .w_full()
                .min_w(px(0.0))
                .font_family(mono_font.clone())
                .text_size(px(style.typography.caption_px))
                .text_color(rgba_hsla(colors.on_surface_muted))
                .child(entry.module_path),
        )
}

const fn view_tab_label(view: CodeView, narrow: bool) -> &'static str {
    if !narrow {
        return view.label();
    }
    match view {
        CodeView::Rust => "Rust",
        CodeView::PropsA11y => "A11y",
        CodeView::Toml => "TOML",
        CodeView::Json => "JSON",
    }
}

fn render_view_tabs(active: CodeView, narrow: bool, on_action: InspectorHandler) -> NorelTabs {
    let items: Vec<NorelTabItem> = CodeView::ALL
        .into_iter()
        .map(|v| NorelTabItem::new(v.slug(), view_tab_label(v, narrow)))
        .collect();
    NorelTabs::new("code-contract-view-tabs", items, active.slug())
        .size(NorelButtonSize::XSmall)
        .w_full()
        .min_w(px(0.0))
        .on_select(move |slug, w, cx| {
            if let Some(view) = CodeView::parse_slug(slug.as_ref()) {
                on_action(InspectorAction::SetCodeView(view), w, cx);
            }
        })
}

/// Renders the `Code & Contract` footer with live contract status badge (left) and `Copy` (right).
pub(super) fn render_code_contract_footer(
    state: &InspectorState,
    preset: &DesignPreset,
    translucent: bool,
    on_action: InspectorHandler,
) -> Div {
    let style = &preset.style;
    let colors = &style.colors;
    let (ov, ol) = (colors.outline_variant, colors.outline);
    let glass_a = if translucent {
        style.backdrop_alpha.border_alpha * 0.85
    } else {
        0.65
    };
    let border_top = match style.shell_layout {
        ShellLayoutKind::DockedGrid => Some((1.0, color_with_alpha(ov, 0.85))),
        ShellLayoutKind::EditorialCanvas => Some((1.0, color_with_alpha(ov, 0.65))),
        ShellLayoutKind::FloatingIsland => Some((1.0, color_with_alpha(ov, glass_a))),
        ShellLayoutKind::HardwareChassis => Some((1.0, rgba_hsla(ol))),
        ShellLayoutKind::SwissGrid => Some((2.0, rgba_hsla(ol))),
        ShellLayoutKind::TonalBlocks => None,
    };
    let badge = contract_status_badge(state.code.cached_report.as_ref());
    let copy_btn = NorelButton::new("code-contract-copy-btn")
        .small()
        .outline()
        .icon(IconName::Copy)
        .label("Copy")
        .on_click(move |_, w, cx| on_action(InspectorAction::CopyCodeContract, w, cx));

    h_flex()
        .w_full()
        .min_w(px(0.0))
        .px(px(12.0))
        .py(px(10.0))
        .justify_between()
        .items_center()
        .gap(px(8.0))
        .when_some(border_top, |d, (w, c)| d.border_t(px(w)).border_color(c))
        .child(div().min_w(px(0.0)).overflow_hidden().child(badge))
        .child(copy_btn)
}

fn contract_status_badge(report: Option<&ContractValidationReport>) -> NorelBadge {
    let Some(r) = report else {
        return NorelBadge::new("Pending").small().neutral();
    };
    let badge = NorelBadge::new(r.badge()).small().dot(true);
    if r.error_count() > 0 {
        badge.danger()
    } else if r.warning_count() > 0 {
        badge.warning()
    } else {
        badge.success()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_view_tab_labels_stay_at_most_four_chars() {
        let narrow = CodeView::ALL.map(|v| view_tab_label(v, true));
        assert_eq!(narrow, ["Rust", "A11y", "TOML", "JSON"]);
        assert!(narrow.iter().all(|l| l.chars().count() <= 4));
        assert_eq!(
            CodeView::ALL.map(|v| view_tab_label(v, false)),
            CodeView::ALL.map(CodeView::label)
        );
    }
}
