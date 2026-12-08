//! UI-framework-agnostic RGBA color representation, WCAG contrast math,
//! hex serialization, and `material-colors` interop.

use std::fmt;
use std::str::FromStr;

use material_colors::color::Rgb as MaterialRgb;
use material_colors::hct::Hct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Error returned when parsing a hexadecimal color string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorParseError {
    input: String,
}

impl fmt::Display for ColorParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid hex color `{}` (expected #RRGGBB or #RRGGBBAA)",
            self.input
        )
    }
}

impl std::error::Error for ColorParseError {}

/// An 8-bit-per-channel sRGBA color token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RgbaColor {
    /// Red channel (`0..=255`).
    pub r: u8,
    /// Green channel (`0..=255`).
    pub g: u8,
    /// Blue channel (`0..=255`).
    pub b: u8,
    /// Alpha channel (`0..=255`, where `255` is fully opaque).
    pub a: u8,
}

impl RgbaColor {
    /// Constructs an opaque RGB color.
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Constructs an RGBA color with explicit alpha.
    #[must_use]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Constructs an opaque color from a `0xRRGGBB` literal.
    #[must_use]
    pub const fn from_hex(hex: u32) -> Self {
        Self {
            r: ((hex >> 16) & 0xFF) as u8,
            g: ((hex >> 8) & 0xFF) as u8,
            b: (hex & 0xFF) as u8,
            a: 255,
        }
    }

    /// Constructs a color from a `0xRRGGBBAA` literal.
    #[must_use]
    pub const fn from_hex_alpha(hex: u32) -> Self {
        Self {
            r: ((hex >> 24) & 0xFF) as u8,
            g: ((hex >> 16) & 0xFF) as u8,
            b: ((hex >> 8) & 0xFF) as u8,
            a: (hex & 0xFF) as u8,
        }
    }

    /// Constructs a color from a Material-style `0xAARRGGBB` ARGB integer.
    #[must_use]
    pub const fn from_argb_u32(argb: u32) -> Self {
        Self {
            a: ((argb >> 24) & 0xFF) as u8,
            r: ((argb >> 16) & 0xFF) as u8,
            g: ((argb >> 8) & 0xFF) as u8,
            b: (argb & 0xFF) as u8,
        }
    }

    /// Converts a `material-colors` [`MaterialRgb`] into an opaque [`RgbaColor`].
    #[must_use]
    pub const fn from_material_rgb(rgb: MaterialRgb) -> Self {
        Self::rgb(rgb.red, rgb.green, rgb.blue)
    }

    /// Converts a `material-colors` [`Hct`] color into an opaque [`RgbaColor`].
    #[must_use]
    pub fn from_hct(hct: Hct) -> Self {
        Self::from_material_rgb(MaterialRgb::from(hct))
    }

    /// Parses `#RRGGBB`, `RRGGBB`, `#RRGGBBAA`, or `RRGGBBAA`.
    pub fn from_hex_str(raw: &str) -> Result<Self, ColorParseError> {
        let trimmed = raw.trim();
        let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
        if !hex.is_ascii() || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ColorParseError {
                input: raw.to_string(),
            });
        }
        match hex.len() {
            6 => {
                let packed = u32::from_str_radix(hex, 16).map_err(|_| ColorParseError {
                    input: raw.to_string(),
                })?;
                Ok(Self::from_hex(packed))
            }
            8 => {
                let packed = u32::from_str_radix(hex, 16).map_err(|_| ColorParseError {
                    input: raw.to_string(),
                })?;
                Ok(Self::from_hex_alpha(packed))
            }
            _ => Err(ColorParseError {
                input: raw.to_string(),
            }),
        }
    }

    /// Returns a copy of this color with a new alpha byte.
    #[must_use]
    pub const fn with_alpha(self, a: u8) -> Self {
        Self { a, ..self }
    }

    /// Linearly blends `self` toward `other` by factor `t` (clamped to `0.0..=1.0`).
    #[must_use]
    pub fn blend(self, other: Self, t: f32) -> Self {
        let ratio = t.clamp(0.0, 1.0);
        let inv = 1.0 - ratio;
        let mix = |a: u8, b: u8| -> u8 {
            ((f32::from(a) * inv + f32::from(b) * ratio).round()).clamp(0.0, 255.0) as u8
        };
        Self {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
            a: mix(self.a, other.a),
        }
    }

    /// Standard Porter-Duff `src-over` alpha compositing of `self` over opaque `backdrop`.
    /// Used to prove WCAG 2.1 contrast of translucent `Atmosphere` surfaces over worst-case DWM colors.
    #[must_use]
    pub fn composite_over(self, backdrop: Self) -> Self {
        if self.a == 255 {
            return self;
        }
        if self.a == 0 {
            return backdrop;
        }
        let sa = f64::from(self.a) / 255.0;
        let da = f64::from(backdrop.a) / 255.0;
        let out_a = sa + da * (1.0 - sa);
        if out_a <= f64::EPSILON {
            return Self::rgba(0, 0, 0, 0);
        }
        let mix = |fg: u8, bg: u8| -> u8 {
            let val = (f64::from(fg) * sa + f64::from(bg) * da * (1.0 - sa)) / out_a;
            val.round().clamp(0.0, 255.0) as u8
        };
        Self {
            r: mix(self.r, backdrop.r),
            g: mix(self.g, backdrop.g),
            b: mix(self.b, backdrop.b),
            a: (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
        }
    }

    /// Packs RGB channels into `0x00RRGGBB` (compatible with GPUI `rgb(...)`).
    #[must_use]
    pub const fn to_u32_rgb(self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    /// Packs RGBA channels into `0xRRGGBBAA` (compatible with GPUI `rgba(...)`).
    #[must_use]
    pub const fn to_u32_rgba(self) -> u32 {
        ((self.r as u32) << 24) | ((self.g as u32) << 16) | ((self.b as u32) << 8) | (self.a as u32)
    }

    /// Packs channels into Material-style `0xAARRGGBB` ARGB format.
    #[must_use]
    pub const fn to_argb_u32(self) -> u32 {
        ((self.a as u32) << 24) | ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    /// Converts the RGB channels to `material-colors` [`MaterialRgb`].
    #[must_use]
    pub const fn to_material_rgb(self) -> MaterialRgb {
        MaterialRgb::new(self.r, self.g, self.b)
    }

    /// Converts the RGB channels into Material HCT space.
    #[must_use]
    pub fn to_hct(self) -> Hct {
        Hct::new(self.to_material_rgb())
    }

    /// Formats as `#RRGGBB` (always omitting alpha).
    #[must_use]
    pub fn to_hex_rgb(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    /// Formats as `#RRGGBB` when opaque, or `#RRGGBBAA` when translucent.
    #[must_use]
    pub fn to_hex_string(self) -> String {
        if self.a == 255 {
            self.to_hex_rgb()
        } else {
            format!("#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a)
        }
    }

    /// Returns alpha normalized to `0.0..=1.0`.
    #[must_use]
    pub fn alpha_f32(self) -> f32 {
        f32::from(self.a) / 255.0
    }

    /// Computes WCAG 2.1 relative luminance for the RGB channels (`0.0..=1.0`).
    #[must_use]
    pub fn relative_luminance(self) -> f64 {
        let r = linearize_channel(self.r);
        let g = linearize_channel(self.g);
        let b = linearize_channel(self.b);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// Computes the WCAG 2.1 contrast ratio against `other` (`1.0..=21.0`).
    #[must_use]
    pub fn contrast_ratio(self, other: Self) -> f64 {
        let l1 = self.relative_luminance();
        let l2 = other.relative_luminance();
        let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (lighter + 0.05) / (darker + 0.05)
    }
}

impl From<MaterialRgb> for RgbaColor {
    fn from(value: MaterialRgb) -> Self {
        Self::from_material_rgb(value)
    }
}

impl From<RgbaColor> for MaterialRgb {
    fn from(value: RgbaColor) -> Self {
        value.to_material_rgb()
    }
}

impl FromStr for RgbaColor {
    type Err = ColorParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_hex_str(s)
    }
}

impl fmt::Display for RgbaColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex_string())
    }
}

impl Serialize for RgbaColor {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex_string())
    }
}

impl<'de> Deserialize<'de> for RgbaColor {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::from_hex_str(&raw).map_err(serde::de::Error::custom)
    }
}

fn linearize_channel(channel: u8) -> f64 {
    let srgb = f64::from(channel) / 255.0;
    if srgb <= 0.03928 {
        srgb / 12.92
    } else {
        ((srgb + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_and_argb_conversions_round_trip() {
        let indigo = RgbaColor::from_hex(0x67_50_A4);
        assert_eq!(indigo.to_hex_string(), "#6750A4");
        assert_eq!(indigo.to_u32_rgb(), 0x0067_50A4);
        assert_eq!(indigo.to_u32_rgba(), 0x6750_A4FF);
        assert_eq!(indigo.to_argb_u32(), 0xFF67_50A4);
        assert_eq!(RgbaColor::from_argb_u32(0xFF67_50A4), indigo);
        assert_eq!(RgbaColor::from_hex_str("#6750a4"), Ok(indigo));

        let scrim = RgbaColor::from_hex_alpha(0x0F_14_1E_52);
        assert_eq!(scrim.to_hex_string(), "#0F141E52");
        assert_eq!(RgbaColor::from_hex_str("#0F141E52"), Ok(scrim));
        assert!(RgbaColor::from_hex_str("#12345").is_err());

        let material_rgb: MaterialRgb = indigo.into();
        assert_eq!(RgbaColor::from(material_rgb), indigo);
    }

    #[test]
    fn blend_and_serde_work_deterministically() {
        let black = RgbaColor::rgb(0, 0, 0);
        let white = RgbaColor::rgb(255, 255, 255);
        assert_eq!(black.blend(white, 0.0), black);
        assert_eq!(black.blend(white, 1.0), white);
        let mid = black.blend(white, 0.5);
        assert_eq!(mid, RgbaColor::rgb(128, 128, 128));

        let json = serde_json::to_string(&RgbaColor::from_hex(0x38_6A_E0));
        assert_eq!(json.as_deref().ok(), Some("\"#386AE0\""));
        if let Ok(encoded) = json {
            let decoded: Result<RgbaColor, _> = serde_json::from_str(&encoded);
            assert_eq!(decoded.ok(), Some(RgbaColor::from_hex(0x38_6A_E0)));
        }
    }

    #[test]
    fn composite_over_matches_porter_duff_src_over() {
        let black = RgbaColor::rgb(0, 0, 0);
        let white = RgbaColor::rgb(255, 255, 255);
        let half_white = RgbaColor::rgba(255, 255, 255, 128);
        assert_eq!(white.composite_over(black), white);
        assert_eq!(
            RgbaColor::rgba(200, 100, 50, 0).composite_over(black),
            black
        );

        let over_black = half_white.composite_over(black);
        assert_eq!(over_black, RgbaColor::rgb(128, 128, 128));

        let surface = RgbaColor::from_hex(0x14_17_1F).with_alpha(184);
        let dwm_dark = RgbaColor::from_hex(0x3A_3A_3A);
        let composited = surface.composite_over(dwm_dark);
        assert_eq!(composited.a, 255);
        assert!(composited.r > surface.r && composited.r < dwm_dark.r);
    }
}
