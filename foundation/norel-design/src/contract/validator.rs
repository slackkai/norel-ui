//! Automated WCAG, focus-ring, backdrop, override, and component-registry
//! validation for [`DesignContract`] (`E001`–`I051`).

use serde::Serialize;

use crate::pal::{BackdropFallbackReason as Bfr, PlatformCapabilities};
use crate::preset::{ContrastReport, DesignPreset};
use crate::registry::{ComponentEntry, ComponentRegistry, RegistryCategory};
use crate::spec::{BorderStyle, FocusRingSpec};

use super::DesignContract;
use DiagnosticSeverity as S;

/// Diagnostic severity emitted by [`DesignContract::validate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Info,
}

/// A single actionable validation finding tied to a frozen rule code and contract field.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ContractDiagnostic {
    pub severity: DiagnosticSeverity,
    pub code: &'static str,
    pub field: String,
    pub message: String,
}

/// Complete audit report returned by [`DesignContract::validate`].
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ContractValidationReport {
    pub preset_slug: String,
    pub contrast: ContrastReport,
    pub focus_ring: FocusRingSpec,
    pub diagnostics: Vec<ContractDiagnostic>,
}

impl ContractValidationReport {
    /// Returns `true` when zero [`DiagnosticSeverity::Error`] diagnostics were recorded.
    #[must_use]
    pub fn passed(&self) -> bool {
        self.error_count() == 0
    }

    /// Number of [`DiagnosticSeverity::Error`] findings.
    #[must_use]
    pub fn error_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == S::Error)
            .count()
    }

    /// Number of [`DiagnosticSeverity::Warning`] findings.
    #[must_use]
    pub fn warning_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == S::Warning)
            .count()
    }

    /// Concise Studio drawer status badge (`PASS · AAA 12.3:1` | `WARN · 2 warnings` | `FAIL · 1 error`).
    #[must_use]
    pub fn badge(&self) -> String {
        let errs = self.error_count();
        if errs > 0 {
            let unit = if errs == 1 { "error" } else { "errors" };
            return format!("FAIL · {errs} {unit}");
        }
        let warns = self.warning_count();
        if warns > 0 {
            let unit = if warns == 1 { "warning" } else { "warnings" };
            return format!("WARN · {warns} {unit}");
        }
        format!("PASS · AAA {:.1}:1", self.contrast.min_aaa_text_ratio)
    }
}

struct Sink(Vec<ContractDiagnostic>);

impl Sink {
    fn add(
        &mut self,
        sev: S,
        code: &'static str,
        field: impl Into<String>,
        msg: impl Into<String>,
    ) {
        self.0.push(ContractDiagnostic {
            severity: sev,
            code,
            field: field.into(),
            message: msg.into(),
        });
    }
    fn err(&mut self, code: &'static str, field: impl Into<String>, msg: impl Into<String>) {
        self.add(S::Error, code, field, msg);
    }
    fn warn(&mut self, code: &'static str, field: impl Into<String>, msg: impl Into<String>) {
        self.add(S::Warning, code, field, msg);
    }
}

pub(super) fn validate_contract(
    contract: &DesignContract,
    caps: PlatformCapabilities,
) -> ContractValidationReport {
    let preset = contract.to_preset(caps);
    validate_resolved(contract, &preset, caps, &ComponentRegistry::builtin())
}

pub(crate) fn validate_resolved(
    c: &DesignContract,
    preset: &DesignPreset,
    caps: PlatformCapabilities,
    reg: &ComponentRegistry,
) -> ContractValidationReport {
    let contrast = preset.validate_contrast();
    let focus_ring = FocusRingSpec::resolve(&preset.style, &preset.feedback);
    let mut s = Sink(Vec::new());
    if c.project.schema_version != 1 {
        let msg = format!(
            "unsupported schema_version {} (expected 1)",
            c.project.schema_version
        );
        s.err("E001", "project.schema_version", msg);
    }
    check_contrast(c, preset, &contrast, &mut s);
    check_focus_ring(c, preset, &focus_ring, &mut s);
    check_components(c, reg, &mut s);
    check_backdrop_and_overrides(c, preset, caps, &mut s);
    ContractValidationReport {
        preset_slug: preset.slug(),
        contrast,
        focus_ring,
        diagnostics: s.0,
    }
}

fn check_contrast(c: &DesignContract, preset: &DesignPreset, cr: &ContrastReport, s: &mut Sink) {
    let a = &c.accessibility;
    let (aaa, aa, data) = (
        cr.min_aaa_text_ratio,
        cr.min_aa_text_ratio,
        cr.min_data_graphical_ratio,
    );
    for (code, key, got, req) in [
        ("E010", "min_text_aaa", aaa, a.min_text_aaa),
        ("E011", "min_text_aa", aa, a.min_text_aa),
        ("E012", "min_data_contrast", data, a.min_data_contrast),
    ] {
        if got < req {
            let msg = format!("measured contrast {got:.2}:1 < required {req:.1}:1");
            s.err(code, format!("accessibility.{key}"), msg);
        }
    }
    let colors = &preset.style.colors;
    let pri_r = colors.primary.contrast_ratio(colors.surfaces.surface);
    if pri_r < 3.0 {
        let msg = format!("primary/surface contrast {pri_r:.2}:1 < 3.0:1");
        s.err("E013", "theme.seed", msg);
    }
    for (key, val, wcag) in [
        ("min_text_aa", a.min_text_aa, 4.5),
        ("min_text_aaa", a.min_text_aaa, 7.0),
        ("min_data_contrast", a.min_data_contrast, 3.0),
    ] {
        if val < wcag {
            let msg = format!("{key} ({val:.1}) is below WCAG default {wcag:.1}");
            s.warn("W060", format!("accessibility.{key}"), msg);
        }
    }
}

fn check_focus_ring(c: &DesignContract, preset: &DesignPreset, ring: &FocusRingSpec, s: &mut Sink) {
    if !c.accessibility.require_focus_ring {
        return;
    }
    let field = "accessibility.require_focus_ring";
    if !preset.style.show_focus_ring || !preset.interaction.keyboard_focus_ring {
        s.err("E020", field, "preset disabled focus ring");
    }
    let surfs = &preset.style.colors.surfaces;
    let gap_r = ring.contrast_against(ring.gap_color.unwrap_or(surfs.surface));
    let cont_r = ring.contrast_against(surfs.surface_container);
    if gap_r < 3.0 || cont_r < 3.0 {
        let msg =
            format!("focus ring contrast ({gap_r:.2}:1 gap / {cont_r:.2}:1 container) < 3.0:1");
        s.err("E021", field, msg);
    }
}

fn check_components(c: &DesignContract, reg: &ComponentRegistry, s: &mut Sink) {
    let pref = &c.components.preferred_patterns;
    let dis = &c.components.disallowed_components;
    let mut patterns: Vec<&ComponentEntry> = Vec::new();
    for (i, id) in pref.iter().enumerate() {
        let field = format!("components.preferred_patterns[{i}]");
        match reg.find(id) {
            None => s.err("E040", field, format!("unknown component id `{id}`")),
            Some(e) if e.category != RegistryCategory::Patterns => {
                let msg = format!("`{id}` is `{}` (expected `patterns`)", e.category.slug());
                s.err("E041", field, msg);
            }
            Some(e) => patterns.push(e),
        }
    }
    for (i, id) in dis.iter().enumerate() {
        if reg.find(id).is_none() {
            let field = format!("components.disallowed_components[{i}]");
            s.err("E040", field, format!("unknown component id `{id}`"));
        }
    }
    let mut seen: Vec<String> = Vec::new();
    for id in pref {
        let key = id.to_ascii_lowercase();
        if dis.iter().any(|d| d.eq_ignore_ascii_case(id)) && !seen.contains(&key) {
            seen.push(key);
            s.err(
                "E042",
                "components",
                format!("`{id}` is both preferred and disallowed"),
            );
        }
    }
    if c.accessibility.require_keyboard_nav {
        check_pattern_keyboard_nav(&patterns, reg, s);
    }
    for (i, id) in dis.iter().enumerate() {
        let refs: Vec<&str> = patterns
            .iter()
            .filter(|p| {
                p.recommended_compositions
                    .iter()
                    .any(|k| k.eq_ignore_ascii_case(id))
            })
            .map(|p| p.id)
            .collect();
        if !refs.is_empty() {
            let field = format!("components.disallowed_components[{i}]");
            let msg = format!("disallowed `{id}` recommended by: {}", refs.join(", "));
            s.warn("W043", field, msg);
        }
    }
}

fn check_pattern_keyboard_nav(patterns: &[&ComponentEntry], reg: &ComponentRegistry, s: &mut Sink) {
    let mut warned: Vec<&str> = Vec::new();
    for pat in patterns {
        for &cid in pat.recommended_compositions {
            let Some(comp) = reg.find(cid) else { continue };
            let interactive = !matches!(
                comp.a11y_role,
                "none" | "Note" | "Status" | "Image" | "Figure" | "ProgressIndicator" | "Alert"
            );
            if comp.keyboard_nav == "none" && interactive && !warned.contains(&comp.id) {
                warned.push(comp.id);
                let msg = format!(
                    "pattern `{}` composes interactive `{}` (role `{}`) with keyboard_nav = \"none\"",
                    pat.id, comp.id, comp.a11y_role
                );
                s.warn("W030", "accessibility.require_keyboard_nav", msg);
            }
        }
    }
}

fn check_backdrop_and_overrides(
    c: &DesignContract,
    preset: &DesignPreset,
    caps: PlatformCapabilities,
    s: &mut Sink,
) {
    let (res, reason) = caps.explain_backdrop(c.theme.backdrop, c.theme.mode);
    if res != c.theme.backdrop || !matches!(reason, Bfr::None | Bfr::ExplicitOpaque) {
        let (req_s, res_s, desc) = (c.theme.backdrop.slug(), res.slug(), reason.description());
        s.warn(
            "W050",
            "theme.backdrop",
            format!("backdrop `{req_s}` degrades to `{res_s}`: {desc}"),
        );
    }
    if let Some(card) = c.overrides.card_style {
        let expected = BorderStyle::for_card_style(card);
        if preset.style.border_style != expected {
            let (cl, el, bl) = (
                card.label(),
                expected.label(),
                preset.style.border_style.label(),
            );
            let msg = format!("cross-paradigm mix: `{cl}` pairs with `{el}` instead of `{bl}`");
            s.add(S::Info, "I051", "overrides.border_style", msg);
        }
    }
}
