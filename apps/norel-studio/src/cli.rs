//! Deterministic CLI argument parsing and 3-tier [`StudioPage`] metadata for `norel-studio`.

#[path = "cli_pages.rs"]
mod pages;

pub use pages::{ComponentsPage, FoundationsPage, PatternsPage, StudioPage};

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use norel_design::{
    BackdropCapability, ComponentRegistry, Density, DesignConfig, DesignContract, DesignPreset,
    PlatformCapabilities, PresetId, SeedColor, ThemeMode,
};

use crate::inspector::CodeView;

/// Default initial window width in logical pixels.
pub const DEFAULT_WINDOW_WIDTH: f32 = 1200.0;
/// Default initial window height in logical pixels.
pub const DEFAULT_WINDOW_HEIGHT: f32 = 760.0;

/// Parsed CLI options for deterministic startup, screenshot capture, and testing.
#[derive(Debug, Clone, PartialEq)]
pub struct StudioCliArgs {
    pub config: DesignConfig,
    pub page: StudioPage,
    pub inspector_open: bool,
    pub open_export: bool,
    pub export_view: CodeView,
    pub export_registry: Option<PathBuf>,
    pub export_contract: Option<PathBuf>,
    pub check_workspace: bool,
    pub check_renderers: bool,
    pub bench_interaction: Option<crate::bench::Scenario>,
    pub bench_out: Option<PathBuf>,
    pub bench_quick: bool,
    pub bench_lite: bool,
    pub visual_state: Option<crate::bench::Visual>,
    pub open_dialog: bool,
    pub open_sheet: bool,
    pub open_palette: bool,
    pub auto_exit_ms: Option<u64>,
    pub window_width: f32,
    pub window_height: f32,
    pub show_help: bool,
}

impl Default for StudioCliArgs {
    fn default() -> Self {
        Self {
            config: DesignConfig::precision(),
            page: StudioPage::Patterns(PatternsPage::MiniWorkbench),
            inspector_open: true,
            open_export: false,
            export_view: CodeView::Rust,
            export_registry: None,
            export_contract: None,
            check_workspace: false,
            check_renderers: false,
            bench_interaction: None,
            bench_out: None,
            bench_quick: false,
            bench_lite: false,
            visual_state: None,
            open_dialog: false,
            open_sheet: false,
            open_palette: false,
            auto_exit_ms: None,
            window_width: DEFAULT_WINDOW_WIDTH,
            window_height: DEFAULT_WINDOW_HEIGHT,
            show_help: false,
        }
    }
}

#[derive(Default)]
struct ExplicitOverrides {
    seed: Option<SeedColor>,
    theme: Option<ThemeMode>,
    backdrop: Option<BackdropCapability>,
}

impl StudioCliArgs {
    /// Parses CLI options from `std::env::args().skip(1)`.
    pub fn parse_env() -> Result<Self, String> {
        Self::parse_iter(std::env::args().skip(1))
    }

    /// Parses CLI options from any iterator of string arguments.
    pub fn parse_iter<I, S>(iter: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let raw: Vec<String> = iter.into_iter().map(|s| s.as_ref().to_string()).collect();
        let mut parsed = Self::default();
        let mut overrides = ExplicitOverrides::default();
        let mut idx = 0;
        while idx < raw.len() {
            let (flag, inline_val) = split_flag(raw[idx].as_str());
            if matches!(flag, "-h" | "--help") {
                parsed.show_help = true;
                return Ok(parsed);
            }
            apply_cli_flag(
                flag,
                inline_val,
                &raw,
                &mut idx,
                &mut parsed,
                &mut overrides,
            )?;
            idx += 1;
        }
        let preset = parsed.config.preset;
        parsed.config.seed = overrides.seed.unwrap_or_else(|| preset.default_seed());
        parsed.config.mode = overrides.theme.unwrap_or_else(|| preset.default_mode());
        parsed.config.requested_backdrop = overrides
            .backdrop
            .unwrap_or_else(|| preset.default_backdrop());
        if let Some(visual) = parsed.visual_state {
            parsed.page = visual.page();
        }
        parsed.validate_bench()?;
        Ok(parsed)
    }

    fn validate_bench(&self) -> Result<(), String> {
        let replay = self.bench_interaction.is_some()
            || self.bench_out.is_some()
            || self.bench_quick
            || self.bench_lite;
        if !replay && self.visual_state.is_none() {
            return Ok(());
        }
        if replay && (self.bench_interaction.is_none() || self.bench_out.is_none()) {
            return Err("provide both --bench-interaction and --bench-out".into());
        }
        if self.check_workspace
            || self.check_renderers
            || self.export_contract.is_some()
            || self.export_registry.is_some()
            || (replay && (self.auto_exit_ms.is_some() || self.visual_state.is_some()))
            || self.open_export
            || self.open_palette
            || self.open_sheet
            || self.open_dialog
        {
            return Err(
                "visual capture and interaction replay each need an exclusive window".into(),
            );
        }
        Ok(())
    }

    /// Returns concise CLI usage help text.
    #[must_use]
    pub const fn help_text() -> &'static str {
        "Norel Studio — Native Design System Studio\n\n\
         USAGE:\n  norel-studio [OPTIONS]\n\n\
         OPTIONS:\n  \
           --preset <precision|tonal|paper|atmosphere|tactile|swiss|terminal|ceramic>  Design preset (default: precision)\n  \
           --seed <indigo|cobalt|sage|terracotta|rose|signal|phosphor|celadon|#RRGGBB> Seed color (default: preset seed)\n  \
           --theme <light|dark|oled>                                   Appearance mode (default: preset mode)\n  \
           --backdrop <opaque|mica|mica-alt|acrylic|vibrancy>          Window backdrop (default: preset)\n  \
           --density <compact|standard|comfortable>                    Density override (default: preset)\n  \
           --page <colors|materials|typography|motion|controls|navigation|lists|overlays|layout|workbench|settings|files|chat|knowledge|workspace|markdown|graph|editor>  Initial page (default: workbench)\n  \
           --inspector <open|closed>                                   Right Inspector panel (default: open)\n  \
           --open-export                                               Open right drawer on Code & Contract\n  \
           --export-view <rust|props|toml|json>                        Initial Code & Contract view (default: rust)\n  \
           --export-registry <path>                                    Headless export of ComponentRegistry JSON and exit 0\n  \
           --export-contract <path>                                    Headless export of norel.toml for resolved preset and exit 0\n  \
           --visual-state <E0|E1|E2|G0|G-Wire>                        Stage a deterministic Studio screenshot\n  \
           --bench-interaction <S1|C1|G1> --bench-out <new.csv>        Replay scroll, caret or drag and record GPUI paints\n  \
           --bench-lite                                                Skip detailed geometry sampling\n  \
           --bench-quick                                               Short diagnostic replay (3 seconds)\n  \
           --check-renderers                                           Verify native canvas, Markdown and editor input and exit\n  \
           --check-workspace                                           Run native workspace lifecycle checks and exit\n  \
           --open-dialog                                               Open NorelRoot dialog on startup\n  \
           --open-sheet                                                Open NorelRoot sheet on startup\n  \
           --open-palette                                              Open NorelCommandPalette on startup\n  \
           --auto-exit-ms <ms>                                         Optional auto-exit delay in ms\n  \
           --width <px> / --height <px>                                Initial window size (default: 1200x760)\n  \
           -h, --help                                                  Print this help message"
    }
}

/// Executes headless `--export-registry` and/or `--export-contract` flags without opening a window.
///
/// Returns `None` when neither headless export flag was supplied so GUI boot proceeds normally.
#[must_use]
pub fn run_headless_exports(args: &StudioCliArgs) -> Option<ExitCode> {
    if args.export_registry.is_none() && args.export_contract.is_none() {
        return None;
    }
    if let Some(path) = &args.export_registry {
        let json = match ComponentRegistry::builtin().to_json_pretty() {
            Ok(text) => text,
            Err(err) => {
                eprintln!("norel-studio: failed to serialize component registry: {err}");
                return Some(ExitCode::FAILURE);
            }
        };
        if let Err(err) = write_export_file(path, &json, "registry") {
            eprintln!("norel-studio: {err}");
            return Some(ExitCode::FAILURE);
        }
    }
    if let Some(path) = &args.export_contract {
        let preset =
            DesignPreset::resolve(args.config.clone(), PlatformCapabilities::detect_baseline());
        let toml = DesignContract::from_preset(&preset, "my-norel-app").to_toml();
        if let Err(err) = write_export_file(path, &toml, "contract") {
            eprintln!("norel-studio: {err}");
            return Some(ExitCode::FAILURE);
        }
    }
    Some(ExitCode::SUCCESS)
}

fn write_export_file(path: &Path, content: &str, kind: &str) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create '{}': {e}", parent.display()))?;
    }
    fs::write(path, content)
        .map_err(|e| format!("failed to write {kind} '{}': {e}", path.display()))?;
    println!("{}", path.display());
    Ok(())
}

fn apply_cli_flag(
    flag: &str,
    inline_val: Option<&str>,
    raw: &[String],
    idx: &mut usize,
    parsed: &mut StudioCliArgs,
    overrides: &mut ExplicitOverrides,
) -> Result<(), String> {
    match flag {
        "--preset" => {
            let v = take_value(raw, idx, flag, inline_val)?;
            parsed.config.preset = PresetId::parse_str(&v).ok_or_else(|| {
                format!("invalid --preset '{v}' (expected precision|tonal|paper|atmosphere|tactile|swiss|terminal|ceramic)")
            })?;
        }
        "--seed" => {
            let v = take_value(raw, idx, flag, inline_val)?;
            overrides.seed = Some(SeedColor::parse_str(&v).ok_or_else(|| {
                format!("invalid --seed '{v}' (expected indigo|cobalt|sage|terracotta|rose|signal|phosphor|celadon|#RRGGBB)")
            })?);
        }
        "--theme" => {
            let v = take_value(raw, idx, flag, inline_val)?;
            overrides.theme = Some(
                ThemeMode::parse_str(&v)
                    .ok_or_else(|| format!("invalid --theme '{v}' (expected light|dark|oled)"))?,
            );
        }
        "--backdrop" => {
            let v = take_value(raw, idx, flag, inline_val)?;
            overrides.backdrop = Some(BackdropCapability::parse_str(&v).ok_or_else(|| {
                format!("invalid --backdrop '{v}' (expected opaque|mica|mica-alt|acrylic|vibrancy)")
            })?);
        }
        "--density" => {
            let v = take_value(raw, idx, flag, inline_val)?;
            parsed.config.density = Some(Density::parse_str(&v).ok_or_else(|| {
                format!("invalid --density '{v}' (expected compact|standard|comfortable)")
            })?);
        }
        "--page" => {
            let v = take_value(raw, idx, flag, inline_val)?;
            parsed.page = StudioPage::parse_slug(&v).ok_or_else(|| {
                format!("invalid --page '{v}' (expected colors|materials|typography|motion|controls|navigation|lists|overlays|layout|workbench|settings|files|chat|knowledge|workspace|markdown|graph|editor)")
            })?;
        }
        _ => apply_window_and_export_flag(flag, inline_val, raw, idx, parsed)?,
    }
    Ok(())
}

fn apply_window_and_export_flag(
    flag: &str,
    inline_val: Option<&str>,
    raw: &[String],
    idx: &mut usize,
    parsed: &mut StudioCliArgs,
) -> Result<(), String> {
    match flag {
        "--inspector" => {
            parsed.inspector_open = parse_inspector_state(&take_value(raw, idx, flag, inline_val)?)?
        }
        "--open-export" => parsed.open_export = true,
        "--export-view" => {
            let v = take_value(raw, idx, flag, inline_val)?;
            parsed.export_view = CodeView::parse_slug(&v).ok_or_else(|| {
                format!("invalid --export-view '{v}' (expected rust|props|toml|json)")
            })?;
        }
        "--export-registry" => {
            parsed.export_registry = Some(PathBuf::from(take_value(raw, idx, flag, inline_val)?));
        }
        "--export-contract" => {
            parsed.export_contract = Some(PathBuf::from(take_value(raw, idx, flag, inline_val)?));
        }
        "--visual-state" => {
            parsed.visual_state = Some(crate::bench::Visual::parse(&take_value(
                raw, idx, flag, inline_val,
            )?)?)
        }
        "--bench-interaction" => {
            parsed.bench_interaction = Some(crate::bench::Scenario::parse(&take_value(
                raw, idx, flag, inline_val,
            )?)?)
        }
        "--bench-out" => {
            parsed.bench_out = Some(PathBuf::from(take_value(raw, idx, flag, inline_val)?))
        }
        "--bench-quick" => parsed.bench_quick = true,
        "--bench-lite" => parsed.bench_lite = true,
        "--check-renderers" => parsed.check_renderers = true,
        "--check-workspace" => parsed.check_workspace = true,
        "--open-dialog" => parsed.open_dialog = true,
        "--open-sheet" => parsed.open_sheet = true,
        "--open-palette" => parsed.open_palette = true,
        "--auto-exit-ms" => {
            let v = take_value(raw, idx, flag, inline_val)?;
            parsed.auto_exit_ms = Some(
                v.trim()
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --auto-exit-ms '{v}' (expected integer ms)"))?,
            );
        }
        "--width" => {
            let v = take_value(raw, idx, flag, inline_val)?;
            parsed.window_width = parse_dimension("--width", &v, 640.0, 3840.0)?;
        }
        "--height" => {
            let v = take_value(raw, idx, flag, inline_val)?;
            parsed.window_height = parse_dimension("--height", &v, 480.0, 2160.0)?;
        }
        other => return Err(format!("unknown argument '{other}' (run with --help)")),
    }
    Ok(())
}

fn split_flag(token: &str) -> (&str, Option<&str>) {
    match token.split_once('=') {
        Some((k, v)) if k.starts_with("--") => (k, Some(v)),
        _ => (token, None),
    }
}

fn take_value(
    args: &[String],
    idx: &mut usize,
    flag: &str,
    inline: Option<&str>,
) -> Result<String, String> {
    if let Some(val) = inline {
        return Ok(val.to_string());
    }
    let next = *idx + 1;
    let Some(val) = args.get(next) else {
        return Err(format!("missing value for {flag}"));
    };
    *idx = next;
    Ok(val.clone())
}

fn parse_inspector_state(raw: &str) -> Result<bool, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "open" | "true" | "1" => Ok(true),
        "closed" | "close" | "false" | "0" => Ok(false),
        _ => Err(format!(
            "invalid --inspector '{raw}' (expected open|closed)"
        )),
    }
}

fn parse_dimension(flag: &str, raw: &str, min: f32, max: f32) -> Result<f32, String> {
    let px_val = raw
        .trim()
        .parse::<f32>()
        .map_err(|_| format!("invalid {flag} '{raw}' (expected pixels)"))?;
    if !px_val.is_finite() || !(min..=max).contains(&px_val) {
        return Err(format!("{flag} must be between {min} and {max}"));
    }
    Ok(px_val)
}

#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
