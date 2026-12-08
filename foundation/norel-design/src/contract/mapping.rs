//! Schema v1 mapping (`TomlDoc` -> `DesignContract`), serde-slug enum helpers,
//! and canonical `norel.toml` formatting.

use std::fmt::Write as _;

use serde::Serialize;

use crate::color::RgbaColor;
use crate::pal::BackdropCapability as Back;
use crate::preset::{PresetId, SeedColor};
use crate::spec::{
    BorderStyle, ButtonStyle, CardStyle, Density, InputStyle, InteractionSignature, NavStyle,
    ShadowElevation, ShellLayoutKind, SwitchStyle, ThemeMode,
};

use super::toml_parse::{TomlDoc, TomlEntry, TomlSection, TomlValue, closest_match};
use super::{
    AccessibilitySection, ComponentsSection, ContractParseError as E, ContractParseErrorKind as K,
    DesignContract, OverridesSection, ProjectSection, ThemeSection,
};

const SECTIONS: &str = "project theme overrides accessibility components";
const PROJECT_KEYS: &str = "name schema_version";
const THEME_KEYS: &str =
    "preset mode seed custom_seed_hex density backdrop serif_headings mono_ui custom_name";
const OVERRIDE_KEYS: &str = "shell_layout nav_style card_style button_style input_style switch_style border_style card_shadow overlay_shadow interaction_signature";
const A11Y_KEYS: &str =
    "min_text_aa min_text_aaa min_data_contrast require_focus_ring require_keyboard_nav";
const COMP_KEYS: &str = "preferred_patterns disallowed_components";
const MODES: [ThemeMode; 3] = [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled];
const DENSITIES: [Density; 3] = [Density::Compact, Density::Standard, Density::Comfortable];

pub(super) fn map_doc(doc: &TomlDoc) -> Result<DesignContract, E> {
    let (mut project, mut theme) = (None, None);
    let mut overrides = OverridesSection::default();
    let mut accessibility = AccessibilitySection::default();
    let mut components = ComponentsSection::default();
    for sec in &doc.sections {
        match sec.name.as_str() {
            "project" => project = Some(parse_project(sec)?),
            "theme" => theme = Some(parse_theme(sec)?),
            "overrides" => overrides = parse_overrides(sec)?,
            "accessibility" => accessibility = parse_accessibility(sec)?,
            "components" => components = parse_components(sec)?,
            other => return Err(E::unknown_sec(sec.line, other, SECTIONS)),
        }
    }
    let project = project.ok_or_else(|| E::missing("missing required section `[project]`"))?;
    let theme = theme.ok_or_else(|| E::missing("missing required section `[theme]`"))?;
    Ok(DesignContract {
        project,
        theme,
        overrides,
        accessibility,
        components,
    })
}

fn parse_project(sec: &TomlSection) -> Result<ProjectSection, E> {
    let (mut name, mut ver) = (None, None);
    for e in &sec.entries {
        match e.key.as_str() {
            "name" => {
                let s = as_str(e)?;
                if s.trim().is_empty() || s.chars().count() > 64 {
                    return Err(E::bad_val(e.line, "project.name", "1..=64 non-blank chars"));
                }
                name = Some(s.to_owned());
            }
            "schema_version" => {
                let TomlValue::Int(v) = e.value else {
                    return Err(E::mismatch(e, "integer"));
                };
                if v != 1 {
                    let msg = format!("unsupported schema_version `{v}` (expected `1`)");
                    return Err(E::new(e.line, K::UnsupportedSchema, msg));
                }
                ver = Some(1);
            }
            _ => return Err(E::unknown_k(e, "project", PROJECT_KEYS)),
        }
    }
    let name = name.ok_or_else(|| E::missing("missing required key `project.name`"))?;
    let schema_version =
        ver.ok_or_else(|| E::missing("missing required key `project.schema_version`"))?;
    Ok(ProjectSection {
        name,
        schema_version,
    })
}

fn parse_theme(sec: &TomlSection) -> Result<ThemeSection, E> {
    let (mut preset, mut mode, mut density, mut backdrop) = (None, None, None, None);
    let (mut seed, mut cseed) = (None, None);
    let (mut serif_headings, mut mono_ui, mut custom_name) = (None, None, None);
    for e in &sec.entries {
        match e.key.as_str() {
            "preset" => preset = Some(as_enum(e, &PresetId::ALL, "theme")?),
            "mode" => mode = Some(as_enum(e, &MODES, "theme")?),
            "seed" => seed = Some((as_enum(e, &SeedColor::BUILTIN, "theme")?, e.line)),
            "custom_seed_hex" => cseed = Some((SeedColor::Custom(parse_hex_rgb(e)?), e.line)),
            "density" => density = Some(as_enum(e, &DENSITIES, "theme")?),
            "backdrop" => {
                let raw = as_str(e)?;
                let cap = parse_backdrop(raw).ok_or_else(|| {
                    E::bad_val(e.line, "theme.backdrop", format!("unknown `{raw}`"))
                })?;
                backdrop = Some(cap);
            }
            "serif_headings" => serif_headings = Some(as_bool(e)?),
            "mono_ui" => mono_ui = Some(as_bool(e)?),
            "custom_name" => {
                let raw = as_str(e)?;
                if raw.trim().is_empty() {
                    return Err(E::bad_val(e.line, "theme.custom_name", "must not be empty"));
                }
                custom_name = Some(raw.to_owned());
            }
            _ => return Err(E::unknown_k(e, "theme", THEME_KEYS)),
        }
    }
    if let (Some((_, sl)), Some((_, cl))) = (seed, cseed) {
        let msg = "`theme.seed` and `theme.custom_seed_hex` are mutually exclusive";
        return Err(E::new(sl.max(cl), K::ConflictingKeys, msg));
    }
    let preset = preset.ok_or_else(|| E::missing("missing required key `theme.preset`"))?;
    let seed = seed
        .or(cseed)
        .map_or_else(|| preset.default_seed(), |(s, _)| s);
    let mode = mode.unwrap_or_else(|| preset.default_mode());
    let backdrop = backdrop.unwrap_or_else(|| preset.default_backdrop());
    Ok(ThemeSection {
        preset,
        mode,
        seed,
        density,
        backdrop,
        serif_headings,
        mono_ui,
        custom_name,
    })
}

fn parse_overrides(sec: &TomlSection) -> Result<OverridesSection, E> {
    let mut ov = OverridesSection::default();
    for e in &sec.entries {
        macro_rules! set {
            ($f:ident, $t:ty) => {
                ov.$f = Some(as_enum(e, &<$t>::ALL, "overrides")?)
            };
        }
        match e.key.as_str() {
            "shell_layout" => set!(shell_layout, ShellLayoutKind),
            "nav_style" => set!(nav_style, NavStyle),
            "card_style" => set!(card_style, CardStyle),
            "button_style" => set!(button_style, ButtonStyle),
            "input_style" => set!(input_style, InputStyle),
            "switch_style" => set!(switch_style, SwitchStyle),
            "border_style" => set!(border_style, BorderStyle),
            "card_shadow" => set!(card_shadow, ShadowElevation),
            "overlay_shadow" => set!(overlay_shadow, ShadowElevation),
            "interaction_signature" => set!(interaction_signature, InteractionSignature),
            _ => return Err(E::unknown_k(e, "overrides", OVERRIDE_KEYS)),
        }
    }
    Ok(ov)
}

fn parse_accessibility(sec: &TomlSection) -> Result<AccessibilitySection, E> {
    let mut a = AccessibilitySection::default();
    for e in &sec.entries {
        match e.key.as_str() {
            "min_text_aa" => a.min_text_aa = as_contrast(e)?,
            "min_text_aaa" => a.min_text_aaa = as_contrast(e)?,
            "min_data_contrast" => a.min_data_contrast = as_contrast(e)?,
            "require_focus_ring" => a.require_focus_ring = as_bool(e)?,
            "require_keyboard_nav" => a.require_keyboard_nav = as_bool(e)?,
            _ => return Err(E::unknown_k(e, "accessibility", A11Y_KEYS)),
        }
    }
    Ok(a)
}

fn parse_components(sec: &TomlSection) -> Result<ComponentsSection, E> {
    let mut comp = ComponentsSection::default();
    for e in &sec.entries {
        match (e.key.as_str(), &e.value) {
            ("preferred_patterns", TomlValue::StrArray(v)) => comp.preferred_patterns = v.clone(),
            ("disallowed_components", TomlValue::StrArray(v)) => {
                comp.disallowed_components = v.clone()
            }
            ("preferred_patterns" | "disallowed_components", _) => {
                return Err(E::mismatch(e, "string array"));
            }
            _ => return Err(E::unknown_k(e, "components", COMP_KEYS)),
        }
    }
    Ok(comp)
}

/// Formats `c` in canonical `norel.toml` schema v1 layout.
pub(super) fn format_toml(c: &DesignContract) -> String {
    let (p, t, a) = (&c.project, &c.theme, &c.accessibility);
    let mut o = String::with_capacity(384);
    let _ = writeln!(
        o,
        "# norel.toml - Norel design contract (schema v1)\n[project]"
    );
    let _ = writeln!(
        o,
        "name = {}\nschema_version = {}",
        q(&p.name),
        p.schema_version
    );
    let (sk, sv) = match t.seed {
        SeedColor::Custom(rgb) => ("custom_seed_hex", rgb.to_hex_rgb()),
        b => ("seed", b.slug().to_owned()),
    };
    let (ps, ms, svq) = (q(t.preset.slug()), q(&enum_slug(t.mode)), q(&sv));
    let _ = writeln!(o, "\n[theme]\npreset = {ps}\nmode = {ms}\n{sk} = {svq}");
    opt_enum(&mut o, "density", t.density);
    let _ = writeln!(o, "backdrop = {}", q(t.backdrop.slug()));
    for (k, v) in [("serif_headings", t.serif_headings), ("mono_ui", t.mono_ui)] {
        if let Some(b) = v {
            let _ = writeln!(o, "{k} = {b}");
        }
    }
    if let Some(ref name) = t.custom_name {
        let _ = writeln!(o, "custom_name = {}", q(name));
    }
    if !c.overrides.is_empty() {
        let ov = &c.overrides;
        o.push_str("\n[overrides]\n");
        opt_enum(&mut o, "shell_layout", ov.shell_layout);
        opt_enum(&mut o, "nav_style", ov.nav_style);
        opt_enum(&mut o, "card_style", ov.card_style);
        opt_enum(&mut o, "button_style", ov.button_style);
        opt_enum(&mut o, "input_style", ov.input_style);
        opt_enum(&mut o, "switch_style", ov.switch_style);
        opt_enum(&mut o, "border_style", ov.border_style);
        opt_enum(&mut o, "card_shadow", ov.card_shadow);
        opt_enum(&mut o, "overlay_shadow", ov.overlay_shadow);
        opt_enum(&mut o, "interaction_signature", ov.interaction_signature);
    }
    let (aa, aaa, dc) = (
        fmt_f64(a.min_text_aa),
        fmt_f64(a.min_text_aaa),
        fmt_f64(a.min_data_contrast),
    );
    let (fr, kn) = (a.require_focus_ring, a.require_keyboard_nav);
    let _ = writeln!(
        o,
        "\n[accessibility]\nmin_text_aa = {aa}\nmin_text_aaa = {aaa}"
    );
    let _ = writeln!(
        o,
        "min_data_contrast = {dc}\nrequire_focus_ring = {fr}\nrequire_keyboard_nav = {kn}"
    );
    let fmt_arr = |v: &[String]| {
        format!(
            "[{}]",
            v.iter().map(|s| q(s)).collect::<Vec<_>>().join(", ")
        )
    };
    let (pp, dis) = (
        fmt_arr(&c.components.preferred_patterns),
        fmt_arr(&c.components.disallowed_components),
    );
    let _ = writeln!(
        o,
        "\n[components]\npreferred_patterns = {pp}\ndisallowed_components = {dis}"
    );
    o
}

fn opt_enum<T: Serialize>(out: &mut String, key: &str, val: Option<T>) {
    if let Some(v) = val {
        let _ = writeln!(out, "{key} = {}", q(&enum_slug(v)));
    }
}

fn enum_slug<T: Serialize>(value: T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(s)) => s,
        _ => String::new(),
    }
}

fn as_str(e: &TomlEntry) -> Result<&str, E> {
    match &e.value {
        TomlValue::Str(s) => Ok(s),
        _ => Err(E::mismatch(e, "string")),
    }
}

fn as_bool(e: &TomlEntry) -> Result<bool, E> {
    match e.value {
        TomlValue::Bool(b) => Ok(b),
        _ => Err(E::mismatch(e, "boolean")),
    }
}

fn as_enum<T: Serialize + Copy>(e: &TomlEntry, all: &[T], sec: &str) -> Result<T, E> {
    let raw = as_str(e)?;
    if let Some(val) = all.iter().copied().find(|&item| enum_slug(item) == raw) {
        return Ok(val);
    }
    let slugs: Vec<String> = all.iter().copied().map(enum_slug).collect();
    let hint = closest_match(raw, slugs.iter().map(String::as_str))
        .map_or_else(String::new, |s| format!("; did you mean `{s}`?"));
    let field = format!("{sec}.{}", e.key);
    Err(E::bad_val(e.line, &field, format!("unknown `{raw}`{hint}")))
}

fn parse_backdrop(raw: &str) -> Option<Back> {
    match raw {
        "opaque" => Some(Back::Opaque),
        "mica" => Some(Back::Mica),
        "mica_alt" | "mica-alt" => Some(Back::MicaAlt),
        "acrylic" => Some(Back::Acrylic),
        "vibrancy" => Some(Back::Vibrancy),
        _ => None,
    }
}

fn parse_hex_rgb(e: &TomlEntry) -> Result<RgbaColor, E> {
    let raw = as_str(e)?;
    if raw.len() == 7
        && raw.starts_with('#')
        && let Ok(rgb) = RgbaColor::from_hex_str(raw)
    {
        return Ok(rgb);
    }
    let msg = format!("expected `#RRGGBB`, got `{raw}`");
    Err(E::bad_val(e.line, "theme.custom_seed_hex", msg))
}

fn as_contrast(e: &TomlEntry) -> Result<f64, E> {
    let v = match e.value {
        TomlValue::Float(f) => f,
        TomlValue::Int(i) => i as f64,
        _ => return Err(E::mismatch(e, "float")),
    };
    if !v.is_finite() || !(1.0..=21.0).contains(&v) {
        let (field, msg) = (
            format!("accessibility.{}", e.key),
            format!("`{v}` outside 1.0..=21.0"),
        );
        return Err(E::bad_val(e.line, &field, msg));
    }
    Ok(v)
}

fn q(raw: &str) -> String {
    let esc = raw
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
        .replace('\r', "\\r");
    format!("\"{esc}\"")
}

fn fmt_f64(v: f64) -> String {
    let one = format!("{v:.1}");
    if one.parse::<f64>().ok() == Some(v) {
        return one;
    }
    let full = format!("{v}");
    if full.contains('.') {
        full
    } else {
        format!("{full}.0")
    }
}
