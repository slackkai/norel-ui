//! Deterministic CLI argument parsing and 3-tier [`StudioPage`] metadata for `norel-studio`.

use norel_design::{Density, DesignConfig, PresetId, SeedColor, ThemeMode};

/// Top-level 3-tier Studio navigation pages matching `docs/modules/phase1-contracts.md` §4.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StudioPage {
    Foundations(FoundationsPage),
    Components(ComponentsPage),
    Patterns(PatternsPage),
}

/// Foundations tier: color/elevation, typography/density, motion/feedback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FoundationsPage {
    ColorsAndElevation,
    TypographyAndDensity,
    MotionAndFeedback,
}

/// Components tier: production controls, navigation/tabs, and overlays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComponentsPage {
    ControlsAndInputs,
    NavigationAndTabs,
    OverlaysAndFeedback,
}

/// Patterns tier: end-to-end reusable application patterns from `foundation/norel-ui`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PatternsPage {
    MiniWorkbench,
    Settings,
    Files,
    Chat,
    Knowledge,
}

/// Navigation metadata for one Studio page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageMeta {
    pub page: StudioPage,
    pub slug: &'static str,
    pub section: &'static str,
    pub label: &'static str,
    pub short_label: &'static str,
    pub keywords: &'static str,
}

impl StudioPage {
    /// Ordered catalog of all Studio pages across all 3 tiers.
    pub const ALL: [PageMeta; 11] = [
        PageMeta {
            page: Self::Foundations(FoundationsPage::ColorsAndElevation),
            slug: "colors",
            section: "Foundations",
            label: "Colors & Elevation",
            short_label: "Colors",
            keywords: "color palette hct surface elevation ladder contrast wcag role",
        },
        PageMeta {
            page: Self::Foundations(FoundationsPage::TypographyAndDensity),
            slug: "typography",
            section: "Foundations",
            label: "Typography & Density",
            short_label: "Type",
            keywords: "typography font cjk latin density compact standard comfortable spacing",
        },
        PageMeta {
            page: Self::Foundations(FoundationsPage::MotionAndFeedback),
            slug: "motion",
            section: "Foundations",
            label: "Motion & Feedback",
            short_label: "Motion",
            keywords: "motion spring animation bezier easing feedback reduce reduced",
        },
        PageMeta {
            page: Self::Components(ComponentsPage::ControlsAndInputs),
            slug: "controls",
            section: "Components",
            label: "Controls & Inputs",
            short_label: "Controls",
            keywords: "button switch checkbox slider input textarea form ime control",
        },
        PageMeta {
            page: Self::Components(ComponentsPage::NavigationAndTabs),
            slug: "navigation",
            section: "Components",
            label: "Navigation & Tabs",
            short_label: "Nav",
            keywords: "navigation rail sidebar tabbar segmented pill underline surface scope",
        },
        PageMeta {
            page: Self::Components(ComponentsPage::OverlaysAndFeedback),
            slug: "overlays",
            section: "Components",
            label: "Overlays & Feedback",
            short_label: "Overlays",
            keywords: "dialog sheet modal drawer popover toast notification overlay scroll",
        },
        PageMeta {
            page: Self::Patterns(PatternsPage::MiniWorkbench),
            slug: "workbench",
            section: "Patterns",
            label: "Mini Workbench",
            short_label: "Bench",
            keywords: "pattern workbench virtual list resizable logs diagnostics inspector",
        },
        PageMeta {
            page: Self::Patterns(PatternsPage::Settings),
            slug: "settings",
            section: "Patterns",
            label: "Settings",
            short_label: "Settings",
            keywords: "pattern settings preferences appearance behavior keybindings network search",
        },
        PageMeta {
            page: Self::Patterns(PatternsPage::Files),
            slug: "files",
            section: "Patterns",
            label: "File Browser",
            short_label: "Files",
            keywords: "pattern files browser explorer folder tree breadcrumb sort preview",
        },
        PageMeta {
            page: Self::Patterns(PatternsPage::Chat),
            slug: "chat",
            section: "Patterns",
            label: "Chat Agent",
            short_label: "Chat",
            keywords: "pattern chat agent ai assistant threads reasoning tool trace composer",
        },
        PageMeta {
            page: Self::Patterns(PatternsPage::Knowledge),
            slug: "knowledge",
            section: "Patterns",
            label: "Knowledge Base",
            short_label: "Notes",
            keywords: "pattern knowledge notes docs markdown outline toc reading checklist editor",
        },
    ];

    /// Parses a CLI `--page` slug case-insensitively.
    #[must_use]
    pub fn parse_slug(raw: &str) -> Option<Self> {
        let normalized = raw.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "colors" | "color" | "elevation" => {
                Some(Self::Foundations(FoundationsPage::ColorsAndElevation))
            }
            "typography" | "type" | "density" => {
                Some(Self::Foundations(FoundationsPage::TypographyAndDensity))
            }
            "motion" | "feedback" | "spring" => {
                Some(Self::Foundations(FoundationsPage::MotionAndFeedback))
            }
            "controls" | "inputs" | "forms" => {
                Some(Self::Components(ComponentsPage::ControlsAndInputs))
            }
            "navigation" | "nav" | "tabs" => {
                Some(Self::Components(ComponentsPage::NavigationAndTabs))
            }
            "overlays" | "overlay" | "dialog" | "sheet" => {
                Some(Self::Components(ComponentsPage::OverlaysAndFeedback))
            }
            "workbench" | "mini-workbench" | "patterns" => {
                Some(Self::Patterns(PatternsPage::MiniWorkbench))
            }
            "settings" | "prefs" | "preferences" => Some(Self::Patterns(PatternsPage::Settings)),
            "files" | "file-browser" | "browser" => Some(Self::Patterns(PatternsPage::Files)),
            "chat" | "agent" | "chat-agent" => Some(Self::Patterns(PatternsPage::Chat)),
            "knowledge" | "notes" | "docs" => Some(Self::Patterns(PatternsPage::Knowledge)),
            _ => None,
        }
    }

    /// Returns a stable `0..11` index for GPUI `ElementId` keying.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Foundations(FoundationsPage::ColorsAndElevation) => 0,
            Self::Foundations(FoundationsPage::TypographyAndDensity) => 1,
            Self::Foundations(FoundationsPage::MotionAndFeedback) => 2,
            Self::Components(ComponentsPage::ControlsAndInputs) => 3,
            Self::Components(ComponentsPage::NavigationAndTabs) => 4,
            Self::Components(ComponentsPage::OverlaysAndFeedback) => 5,
            Self::Patterns(PatternsPage::MiniWorkbench) => 6,
            Self::Patterns(PatternsPage::Settings) => 7,
            Self::Patterns(PatternsPage::Files) => 8,
            Self::Patterns(PatternsPage::Chat) => 9,
            Self::Patterns(PatternsPage::Knowledge) => 10,
        }
    }

    /// Returns navigation metadata for this page.
    #[must_use]
    pub const fn meta(self) -> PageMeta {
        Self::ALL[self.index()]
    }

    /// Returns whether this page matches a case-insensitive search query.
    #[must_use]
    pub fn matches_query(self, query: &str) -> bool {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return true;
        }
        let m = self.meta();
        m.label.to_ascii_lowercase().contains(&q)
            || m.section.to_ascii_lowercase().contains(&q)
            || m.slug.contains(&q)
            || m.keywords.contains(&q)
    }
}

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
            auto_exit_ms: None,
            window_width: DEFAULT_WINDOW_WIDTH,
            window_height: DEFAULT_WINDOW_HEIGHT,
            show_help: false,
        }
    }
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
        let mut explicit_seed: Option<SeedColor> = None;
        let mut idx = 0;

        while idx < raw.len() {
            let token = raw[idx].as_str();
            let (flag, inline_val) = split_flag(token);
            match flag {
                "-h" | "--help" => {
                    parsed.show_help = true;
                    return Ok(parsed);
                }
                "--preset" => {
                    let val = take_value(&raw, &mut idx, flag, inline_val)?;
                    parsed.config.preset = PresetId::parse_str(&val).ok_or_else(|| {
                        format!("invalid --preset '{val}' (expected precision|tonal)")
                    })?;
                }
                "--seed" => {
                    let val = take_value(&raw, &mut idx, flag, inline_val)?;
                    let seed = SeedColor::parse_str(&val).ok_or_else(|| {
                        format!(
                            "invalid --seed '{val}' (expected indigo|cobalt|sage|terracotta|rose|#RRGGBB)"
                        )
                    })?;
                    explicit_seed = Some(seed);
                }
                "--theme" => {
                    let val = take_value(&raw, &mut idx, flag, inline_val)?;
                    parsed.config.mode = ThemeMode::parse_str(&val).ok_or_else(|| {
                        format!("invalid --theme '{val}' (expected light|dark|oled)")
                    })?;
                }
                "--density" => {
                    let val = take_value(&raw, &mut idx, flag, inline_val)?;
                    let density = Density::parse_str(&val).ok_or_else(|| {
                        format!("invalid --density '{val}' (expected compact|standard|comfortable)")
                    })?;
                    parsed.config.density = Some(density);
                }
                "--page" => {
                    let val = take_value(&raw, &mut idx, flag, inline_val)?;
                    parsed.page = StudioPage::parse_slug(&val).ok_or_else(|| {
                        format!(
                            "invalid --page '{val}' (expected colors|typography|motion|controls|navigation|overlays|workbench|settings|files|chat|knowledge)"
                        )
                    })?;
                }
                "--inspector" => {
                    let val = take_value(&raw, &mut idx, flag, inline_val)?;
                    parsed.inspector_open = parse_inspector_state(&val)?;
                }
                "--open-dialog" => parsed.open_dialog = true,
                "--open-sheet" => parsed.open_sheet = true,
                "--auto-exit-ms" => {
                    let val = take_value(&raw, &mut idx, flag, inline_val)?;
                    let ms = val.trim().parse::<u64>().map_err(|_| {
                        format!("invalid --auto-exit-ms '{val}' (expected integer ms)")
                    })?;
                    parsed.auto_exit_ms = Some(ms);
                }
                "--width" => {
                    let val = take_value(&raw, &mut idx, flag, inline_val)?;
                    parsed.window_width = parse_dimension("--width", &val, 640.0, 3840.0)?;
                }
                "--height" => {
                    let val = take_value(&raw, &mut idx, flag, inline_val)?;
                    parsed.window_height = parse_dimension("--height", &val, 480.0, 2160.0)?;
                }
                other => {
                    return Err(format!("unknown argument '{other}' (run with --help)"));
                }
            }
            idx += 1;
        }

        parsed.config.seed = explicit_seed.unwrap_or_else(|| parsed.config.preset.default_seed());
        Ok(parsed)
    }

    /// Returns concise CLI usage help text.
    #[must_use]
    pub const fn help_text() -> &'static str {
        "Norel Studio — Native Design System Studio\n\n\
         USAGE:\n  norel-studio [OPTIONS]\n\n\
         OPTIONS:\n  \
           --preset <precision|tonal>                                  Design preset (default: precision)\n  \
           --seed <indigo|cobalt|sage|terracotta|rose|#RRGGBB>         Seed color (default: preset seed)\n  \
           --theme <light|dark|oled>                                   Appearance mode (default: dark)\n  \
           --density <compact|standard|comfortable>                    Density override (default: preset)\n  \
           --page <colors|typography|motion|controls|navigation|overlays|workbench|settings|files|chat|knowledge>  Initial page (default: workbench)\n  \
           --inspector <open|closed>                                   Right Inspector panel (default: open)\n  \
           --open-dialog                                               Open NorelRoot dialog on startup\n  \
           --open-sheet                                                Open NorelRoot sheet on startup\n  \
           --auto-exit-ms <ms>                                         Optional auto-exit delay in ms\n  \
           --width <px> / --height <px>                                Initial window size (default: 1200x760)\n  \
           -h, --help                                                  Print this help message"
    }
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
