//! Deterministic CLI argument parsing and 3-tier [`StudioPage`] metadata for `norel-studio`.

#[path = "cli_pages.rs"]
mod pages;

pub use pages::{ComponentsPage, FoundationsPage, PatternsPage, StudioPage};

use norel_design::{BackdropCapability, Density, DesignConfig, PresetId, SeedColor, ThemeMode};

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
        let args: Vec<String> = std::env::args().skip(1).collect();
        Self::parse_iter(args)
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
            let token = raw[idx].as_str();
            let (flag, inline_val) = split_flag(token);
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
        Ok(parsed)
    }

    /// Returns concise CLI usage help text.
    #[must_use]
    pub const fn help_text() -> &'static str {
        "Norel Studio — Native Design System Studio\n\n\
         USAGE:\n  norel-studio [OPTIONS]\n\n\
         OPTIONS:\n  \
           --preset <precision|tonal|paper|atmosphere|tactile|swiss>   Design preset (default: precision)\n  \
           --seed <indigo|cobalt|sage|terracotta|rose|signal|#RRGGBB>  Seed color (default: preset seed)\n  \
           --theme <light|dark|oled>                                   Appearance mode (default: preset mode)\n  \
           --backdrop <opaque|mica|mica-alt|acrylic|vibrancy>          Window backdrop (default: preset)\n  \
           --density <compact|standard|comfortable>                    Density override (default: preset)\n  \
           --page <colors|materials|typography|motion|controls|navigation|lists|overlays|layout|workbench|settings|files|chat|knowledge>  Initial page (default: workbench)\n  \
           --inspector <open|closed>                                   Right Inspector panel (default: open)\n  \
           --open-dialog                                               Open NorelRoot dialog on startup\n  \
           --open-sheet                                                Open NorelRoot sheet on startup\n  \
           --open-palette                                              Open NorelCommandPalette on startup\n  \
           --auto-exit-ms <ms>                                         Optional auto-exit delay in ms\n  \
           --width <px> / --height <px>                                Initial window size (default: 1200x760)\n  \
           -h, --help                                                  Print this help message"
    }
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
            let val = take_value(raw, idx, flag, inline_val)?;
            parsed.config.preset = PresetId::parse_str(&val).ok_or_else(|| {
                format!(
                    "invalid --preset '{val}' (expected precision|tonal|paper|atmosphere|tactile|swiss)"
                )
            })?;
        }
        "--seed" => {
            let val = take_value(raw, idx, flag, inline_val)?;
            let seed = SeedColor::parse_str(&val).ok_or_else(|| {
                format!(
                    "invalid --seed '{val}' (expected indigo|cobalt|sage|terracotta|rose|signal|#RRGGBB)"
                )
            })?;
            overrides.seed = Some(seed);
        }
        "--theme" => {
            let val = take_value(raw, idx, flag, inline_val)?;
            let mode = ThemeMode::parse_str(&val)
                .ok_or_else(|| format!("invalid --theme '{val}' (expected light|dark|oled)"))?;
            overrides.theme = Some(mode);
        }
        "--backdrop" => {
            let val = take_value(raw, idx, flag, inline_val)?;
            let backdrop = BackdropCapability::parse_str(&val).ok_or_else(|| {
                format!(
                    "invalid --backdrop '{val}' (expected opaque|mica|mica-alt|acrylic|vibrancy)"
                )
            })?;
            overrides.backdrop = Some(backdrop);
        }
        "--density" => {
            let val = take_value(raw, idx, flag, inline_val)?;
            let density = Density::parse_str(&val).ok_or_else(|| {
                format!("invalid --density '{val}' (expected compact|standard|comfortable)")
            })?;
            parsed.config.density = Some(density);
        }
        "--page" => {
            let val = take_value(raw, idx, flag, inline_val)?;
            parsed.page = StudioPage::parse_slug(&val).ok_or_else(|| {
                format!(
                    "invalid --page '{val}' (expected colors|materials|typography|motion|controls|navigation|lists|overlays|layout|workbench|settings|files|chat|knowledge)"
                )
            })?;
        }
        "--inspector" => {
            let val = take_value(raw, idx, flag, inline_val)?;
            parsed.inspector_open = parse_inspector_state(&val)?;
        }
        "--open-dialog" => parsed.open_dialog = true,
        "--open-sheet" => parsed.open_sheet = true,
        "--open-palette" => parsed.open_palette = true,
        "--auto-exit-ms" => {
            let val = take_value(raw, idx, flag, inline_val)?;
            let ms = val
                .trim()
                .parse::<u64>()
                .map_err(|_| format!("invalid --auto-exit-ms '{val}' (expected integer ms)"))?;
            parsed.auto_exit_ms = Some(ms);
        }
        "--width" => {
            let val = take_value(raw, idx, flag, inline_val)?;
            parsed.window_width = parse_dimension("--width", &val, 640.0, 3840.0)?;
        }
        "--height" => {
            let val = take_value(raw, idx, flag, inline_val)?;
            parsed.window_height = parse_dimension("--height", &val, 480.0, 2160.0)?;
        }
        other => {
            return Err(format!("unknown argument '{other}' (run with --help)"));
        }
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
    match args.get(next) {
        Some(val) => {
            *idx = next;
            Ok(val.clone())
        }
        None => Err(format!("missing value for {flag}")),
    }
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
    if !px_val.is_finite() || px_val < min || px_val > max {
        return Err(format!("{flag} must be between {min} and {max}"));
    }
    Ok(px_val)
}

#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
