//! HCT-derived 8-series categorical data-visualization palette ([`DataPalette`])
//! and mode-aware 6-hue base + light semantic palette ([`NamedPalette`]).

use material_colors::palette::TonalPalette;
use serde::{Deserialize, Serialize};

use crate::color::RgbaColor;
use crate::preset::SeedColor;
use crate::spec::style::ThemeMode;

/// Canonical 8-series HCT hue offsets from the seed hue.
///
/// Adjacent offsets are separated by at least `120°` and every pair by at least `35°`.
const SERIES_HUE_OFFSETS: [f64; 8] = [0.0, 145.0, 265.0, 45.0, 195.0, 315.0, 95.0, 230.0];
const SERIES_CHROMA: f64 = 48.0;
const BULLISH_HUE: f64 = 148.0;
const BULLISH_CHROMA: f64 = 48.0;
const BEARISH_HUE: f64 = 25.0;
const BEARISH_CHROMA: f64 = 52.0;

/// 8-series categorical HCT data-visualization palette plus financial & grid tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataPalette {
    /// 8 perceptually separated series colors (`series[0..5]` project to `ThemeColor::chart_1..chart_5`).
    pub series: [RgbaColor; 8],
    /// Upward / positive financial candle & delta color (`ThemeColor::chart_bullish`).
    pub bullish: RgbaColor,
    /// Downward / negative financial candle & delta color (`ThemeColor::chart_bearish`).
    pub bearish: RgbaColor,
    /// Subtle structural chart gridline color (`ThemeColor::chart_grid`).
    pub grid: RgbaColor,
}

impl DataPalette {
    /// Derives an 8-series categorical data palette, bullish/bearish financial accents,
    /// and a subtle gridline color from `seed`, `mode`, and `outline_variant`.
    #[must_use]
    pub fn from_seed(seed: RgbaColor, mode: ThemeMode, outline_variant: RgbaColor) -> Self {
        let base_hue = seed.to_hct().get_hue();
        let is_dark = mode.is_dark();
        let (even_tone, odd_tone) = if is_dark { (68, 75) } else { (44, 50) };

        let mut series = [RgbaColor::from_hex(0x00_00_00); 8];
        for (idx, offset) in SERIES_HUE_OFFSETS.iter().enumerate() {
            let hue = (base_hue + offset).rem_euclid(360.0);
            let tone = if idx % 2 == 0 { even_tone } else { odd_tone };
            series[idx] = hct_tone(hue, SERIES_CHROMA, tone);
        }

        let bullish = hct_tone(BULLISH_HUE, BULLISH_CHROMA, if is_dark { 70 } else { 44 });
        let bearish = hct_tone(BEARISH_HUE, BEARISH_CHROMA, if is_dark { 68 } else { 45 });
        let grid = outline_variant.with_alpha(if is_dark { 115 } else { 140 });

        Self {
            series,
            bullish,
            bearish,
            grid,
        }
    }

    /// Returns the series color at `index` wrapping modulo `8` (never panics).
    #[must_use]
    pub const fn series_at(&self, index: usize) -> RgbaColor {
        self.series[index % 8]
    }

    /// Computes the minimum HCT hue angular separation (in degrees, `0.0..=180.0`)
    /// across adjacent `series[i]` / `series[i + 1]` entries.
    #[must_use]
    pub fn min_adjacent_hue_diff_deg(&self) -> f64 {
        let mut min_deg = 180.0_f64;
        for pair in self.series.windows(2) {
            let h1 = pair[0].to_hct().get_hue();
            let h2 = pair[1].to_hct().get_hue();
            min_deg = min_deg.min(hue_distance_deg(h1, h2));
        }
        min_deg
    }
}

impl Default for DataPalette {
    fn default() -> Self {
        Self::from_seed(
            SeedColor::Cobalt.color(),
            ThemeMode::Dark,
            RgbaColor::from_hex(0x26_2B_35),
        )
    }
}

/// Mode-aware 6-hue base + light named palette projecting the remaining 12 `ThemeColor` fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedPalette {
    pub red: RgbaColor,
    pub red_light: RgbaColor,
    pub green: RgbaColor,
    pub green_light: RgbaColor,
    pub blue: RgbaColor,
    pub blue_light: RgbaColor,
    pub yellow: RgbaColor,
    pub yellow_light: RgbaColor,
    pub magenta: RgbaColor,
    pub magenta_light: RgbaColor,
    pub cyan: RgbaColor,
    pub cyan_light: RgbaColor,
}

impl NamedPalette {
    /// Derives the 6-hue base + light named palette tuned for `mode`.
    #[must_use]
    pub fn for_mode(mode: ThemeMode) -> Self {
        let (base_chroma, base_tone, light_chroma, light_tone) = if mode.is_dark() {
            (48.0, 68, 36.0, 82)
        } else {
            (52.0, 44, 26.0, 86)
        };
        let pair = |hue: f64| -> (RgbaColor, RgbaColor) {
            (
                hct_tone(hue, base_chroma, base_tone),
                hct_tone(hue, light_chroma, light_tone),
            )
        };

        let (red, red_light) = pair(25.0);
        let (green, green_light) = pair(145.0);
        let (blue, blue_light) = pair(255.0);
        let (yellow, yellow_light) = pair(92.0);
        let (magenta, magenta_light) = pair(325.0);
        let (cyan, cyan_light) = pair(200.0);

        Self {
            red,
            red_light,
            green,
            green_light,
            blue,
            blue_light,
            yellow,
            yellow_light,
            magenta,
            magenta_light,
            cyan,
            cyan_light,
        }
    }

    /// Returns the 6 base hues as `(name, color)` pairs for contrast auditing.
    #[must_use]
    pub const fn base_colors(&self) -> [(&'static str, RgbaColor); 6] {
        [
            ("red", self.red),
            ("green", self.green),
            ("blue", self.blue),
            ("yellow", self.yellow),
            ("magenta", self.magenta),
            ("cyan", self.cyan),
        ]
    }
}

impl Default for NamedPalette {
    fn default() -> Self {
        Self::for_mode(ThemeMode::Dark)
    }
}

fn hct_tone(hue: f64, chroma: f64, tone: i32) -> RgbaColor {
    let palette = TonalPalette::from_hue_and_chroma(hue, chroma);
    RgbaColor::from_material_rgb(palette.tone(tone))
}

/// Shortest angular distance between two HCT hue angles in degrees (`0.0..=180.0`).
#[must_use]
pub(crate) fn hue_distance_deg(a: f64, b: f64) -> f64 {
    let diff = (a - b).abs().rem_euclid(360.0);
    if diff > 180.0 { 360.0 - diff } else { diff }
}
