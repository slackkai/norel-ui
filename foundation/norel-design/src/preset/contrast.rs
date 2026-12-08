//! Automated WCAG 2.1 text & graphical contrast auditing for [`StyleSpec`] and custom presets.

use serde::{Deserialize, Serialize};

use crate::color::RgbaColor;
use crate::spec::StyleSpec;

const AAA_MIN: f64 = 7.0;
const AA_MIN: f64 = 4.5;
const GRAPHICAL_MIN: f64 = 3.0;

macro_rules! eval_role_pairs {
    ($chk:expr, $c:expr, $req:expr; $(($fg:ident, $bg:ident)),* $(,)?) => {{
        let mut min_r = f64::INFINITY;
        $(min_r = min_r.min($chk(concat!(stringify!($fg), " / ", stringify!($bg)), $c.$fg, $c.$bg, $req));)*
        min_r
    }};
}

/// A single foreground/background pair that failed its required WCAG 2.1 contrast threshold.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContrastIssue {
    /// Human-readable role pair identifier (e.g. `"on_surface / surface"`).
    pub pair_name: String,
    /// Measured WCAG 2.1 contrast ratio (`1.0..=21.0`).
    pub actual_ratio: f64,
    /// Required minimum contrast ratio (`7.0`, `4.5`, or `3.0`).
    pub required_ratio: f64,
    /// Foreground color evaluated.
    pub foreground: RgbaColor,
    /// Background color evaluated.
    pub background: RgbaColor,
}

/// Complete WCAG 2.1 AAA text, AA semantic, and graphical data-palette contrast audit report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContrastReport {
    /// Minimum measured contrast across primary AAA text pairs (`on_surface`, `inverse_on_surface`).
    pub min_aaa_text_ratio: f64,
    /// Minimum measured contrast across muted text and 10 semantic fg/bg pairs.
    pub min_aa_text_ratio: f64,
    /// Minimum measured contrast across `DataPalette` series + bullish/bearish vs surface & container.
    pub min_data_graphical_ratio: f64,
    /// Minimum HCT hue angular separation (degrees) across adjacent `DataPalette::series` colors.
    pub min_series_adjacent_hue_deg: f64,
    /// `true` when AA text (`>= 4.5`), AAA text (`>= 4.5`), and `primary / surface` (`>= 3.0`) pass.
    pub passes_wcag_aa: bool,
    /// `true` when primary & inverse text pairs meet WCAG AAA (`>= 7.0`).
    pub passes_wcag_aaa_text: bool,
    /// `true` when all `DataPalette` series + financial accents meet graphical contrast (`>= 3.0`).
    pub passes_data_graphical: bool,
    /// Detailed list of every failing pair (empty when [`Self::is_all_pass`] is `true`).
    pub issues: Vec<ContrastIssue>,
}

impl ContrastReport {
    /// Audits all text, semantic, primary, and data-visualization contrast pairs on `style`.
    #[must_use]
    pub fn evaluate(style: &StyleSpec) -> Self {
        let (c, s) = (&style.colors, style.colors.surfaces);
        let mut issues = Vec::new();
        let mut chk = |name: &str, fg: RgbaColor, bg: RgbaColor, req: f64| -> f64 {
            record(name, fg, bg, req, &mut issues)
        };

        let min_aaa = chk("on_surface / surface", c.on_surface, s.surface, AAA_MIN)
            .min(eval_role_pairs!(chk, c, AAA_MIN; (inverse_on_surface, inverse_surface)));
        let min_muted = chk(
            "on_surface_muted / surface",
            c.on_surface_muted,
            s.surface,
            AA_MIN,
        )
        .min(chk(
            "on_surface_muted / surface_container_low",
            c.on_surface_muted,
            s.surface_container_low,
            AA_MIN,
        ));
        let min_sem = eval_role_pairs!(chk, c, AA_MIN;
            (on_primary, primary), (on_primary_container, primary_container),
            (on_secondary_container, secondary_container), (on_tertiary_container, tertiary_container),
            (on_danger, danger), (on_danger_container, danger_container),
            (on_success, success), (on_success_container, success_container),
            (on_warning, warning), (on_warning_container, warning_container),
        );
        let min_aa = min_muted.min(min_sem);
        let primary_r = chk("primary / surface", c.primary, s.surface, GRAPHICAL_MIN);
        let min_data = eval_data_palette(style, &mut issues);

        Self {
            min_aaa_text_ratio: min_aaa,
            min_aa_text_ratio: min_aa,
            min_data_graphical_ratio: min_data,
            min_series_adjacent_hue_deg: c.data.min_adjacent_hue_diff_deg(),
            passes_wcag_aa: min_aa >= AA_MIN && min_aaa >= AA_MIN && primary_r >= GRAPHICAL_MIN,
            passes_wcag_aaa_text: min_aaa >= AAA_MIN,
            passes_data_graphical: min_data >= GRAPHICAL_MIN,
            issues,
        }
    }

    /// Returns `true` when AAA text, AA semantic, primary, and data graphical gates all pass.
    #[must_use]
    pub fn is_all_pass(&self) -> bool {
        self.passes_wcag_aa
            && self.passes_wcag_aaa_text
            && self.passes_data_graphical
            && self.issues.is_empty()
    }

    /// Concise human-readable status badge text for Studio inspectors and custom theme mixers.
    #[must_use]
    pub fn summary_badge(&self) -> String {
        if self.is_all_pass() {
            format!(
                "WCAG AAA {:.1}:1 · Data {:.1}:1",
                self.min_aaa_text_ratio, self.min_data_graphical_ratio
            )
        } else if self.passes_wcag_aa && self.passes_data_graphical {
            format!(
                "WCAG AA {:.1}:1 · {} AAA miss",
                self.min_aa_text_ratio,
                self.issues.len()
            )
        } else {
            format!("Contrast Fail · {} issue(s)", self.issues.len())
        }
    }
}

fn eval_data_palette(style: &StyleSpec, issues: &mut Vec<ContrastIssue>) -> f64 {
    let d = &style.colors.data;
    let bgs = [
        ("surface", style.colors.surfaces.surface),
        ("surface_container", style.colors.surfaces.surface_container),
    ];
    let tokens = [
        ("data.series[0]", d.series[0]),
        ("data.series[1]", d.series[1]),
        ("data.series[2]", d.series[2]),
        ("data.series[3]", d.series[3]),
        ("data.series[4]", d.series[4]),
        ("data.series[5]", d.series[5]),
        ("data.series[6]", d.series[6]),
        ("data.series[7]", d.series[7]),
        ("data.bullish", d.bullish),
        ("data.bearish", d.bearish),
    ];
    let mut min_ratio = f64::INFINITY;
    for (label, fg) in tokens {
        for (surf, bg) in bgs {
            let pair = format!("{label} / {surf}");
            min_ratio = min_ratio.min(record(&pair, fg, bg, GRAPHICAL_MIN, issues));
        }
    }
    min_ratio
}

fn record(
    pair_name: &str,
    foreground: RgbaColor,
    background: RgbaColor,
    required_ratio: f64,
    issues: &mut Vec<ContrastIssue>,
) -> f64 {
    let actual_ratio = foreground.contrast_ratio(background);
    if actual_ratio < required_ratio {
        issues.push(ContrastIssue {
            pair_name: pair_name.to_string(),
            actual_ratio,
            required_ratio,
            foreground,
            background,
        });
    }
    actual_ratio
}
