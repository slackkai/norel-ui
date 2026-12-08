//! Comprehensive tests for `norel.toml` parsing, formatting, preset round-trip, and validation.

use super::validator::validate_resolved;
use super::{ContractParseErrorKind as K, *};
use crate::color::RgbaColor;
use crate::pal::{BackdropCapability, PlatformCapabilities, PlatformKind};
use crate::preset::{DesignConfig, DesignPreset, PresetId, SeedColor};
use crate::registry::{ComponentEntry, ComponentRegistry, RegistryCategory};
use crate::spec::{
    BorderStyle, ButtonStyle, CardStyle, Density, InputStyle, InteractionSignature, NavStyle,
    ShadowElevation, ShellLayoutKind, SwitchStyle, ThemeMode,
};

const REFERENCE_NOREL_TOML: &str = "\
# norel.toml - Norel design contract (schema v1)
[project]
name = \"atelier-notes\"
schema_version = 1

[theme]
preset = \"ceramic\"
mode = \"light\"
seed = \"celadon\"
density = \"comfortable\"
backdrop = \"opaque\"

[accessibility]
min_text_aa = 4.5
min_text_aaa = 7.0
min_data_contrast = 3.0
require_focus_ring = true
require_keyboard_nav = true

[components]
preferred_patterns = [\"knowledge-pattern\", \"settings-pattern\"]
disallowed_components = []
";

fn parse_ok(src: &str) -> DesignContract {
    match DesignContract::from_toml(src) {
        Ok(c) => c,
        Err(err) => panic!("expected Ok contract, got: {err}"),
    }
}

fn assert_err(src: &str, kind: K, line: usize, substr: &str) {
    let err = match DesignContract::from_toml(src) {
        Ok(c) => panic!("expected Err({kind:?} @ line {line}), got Ok({c:?})"),
        Err(e) => e,
    };
    assert_eq!((err.kind, err.line), (kind, line), "src={src:?} err={err}");
    if !substr.is_empty() {
        assert!(
            err.message.contains(substr),
            "missing `{substr}` in `{}`",
            err.message
        );
    }
    let prefix = format!("norel.toml:{line}: {kind:?}: ");
    assert!(err.to_string().starts_with(&prefix));
}

fn assert_codes(report: &ContractValidationReport, codes: &[&str]) {
    for &code in codes {
        let found = report.diagnostics.iter().any(|d| d.code == code);
        assert!(found, "missing {code} in {:?}", report.diagnostics);
    }
}

fn dummy_entry(
    id: &'static str,
    category: RegistryCategory,
    keyboard_nav: &'static str,
    a11y_role: &'static str,
    recommended_compositions: &'static [&'static str],
) -> ComponentEntry {
    ComponentEntry {
        id,
        name: id,
        category,
        summary: "Test.",
        module_path: "norel_ui::Test",
        props: &[],
        supports_scope: false,
        respects_reduce_motion: false,
        keyboard_nav,
        a11y_role,
        recommended_compositions,
        studio_page_slug: "",
        example_rust: "Test",
    }
}

#[test]
fn reference_contract_parses_validates_and_round_trips_byte_for_byte() {
    let c = parse_ok(REFERENCE_NOREL_TOML);
    assert_eq!(c.project.name, "atelier-notes");
    assert_eq!(c.project.schema_version, 1);
    assert_eq!(
        (c.theme.preset, c.theme.mode),
        (PresetId::Ceramic, ThemeMode::Light)
    );
    assert_eq!(
        (c.theme.seed, c.theme.density),
        (SeedColor::Celadon, Some(Density::Comfortable))
    );
    assert_eq!(c.theme.backdrop, BackdropCapability::Opaque);
    assert_eq!(
        c.components.preferred_patterns,
        ["knowledge-pattern", "settings-pattern"]
    );
    assert!(c.components.disallowed_components.is_empty());

    let rep = c.validate(PlatformCapabilities::detect_baseline());
    assert!(rep.passed() && rep.error_count() == 0 && rep.warning_count() == 0);
    assert!(rep.badge().starts_with("PASS · AAA "));
    assert_eq!(c.to_toml(), REFERENCE_NOREL_TOML);
}

#[test]
fn parses_multiline_arrays_comments_escapes_literals_and_int_floats() {
    let src = "\
# Leading comment
[project] # inline header comment
name = \"Acme \\\"Studio\\\" \\\\ v1\\n\\t\\r\"
schema_version = 1

[theme]
preset = 'terminal' # literal string
custom_seed_hex = \"#16a34a\" # hash inside string preserved
backdrop = \"mica_alt\"

[accessibility]
min_text_aa = 5 # int accepted for float
min_text_aaa = 7.25
min_data_contrast = 3

[components]
preferred_patterns = [ # open comment
    # full-line comment inside array
    \"knowledge-pattern\", # inline item comment
    'settings-pattern', # trailing comma allowed
] # close comment
disallowed_components = [
    # empty array with comments
]
";
    let c = parse_ok(src);
    assert_eq!(c.project.name, "Acme \"Studio\" \\ v1\n\t\r");
    assert_eq!(c.theme.preset, PresetId::Terminal);
    assert_eq!(c.theme.mode, ThemeMode::Dark);
    let hex_seed = SeedColor::Custom(RgbaColor::from_hex(0x16_A3_4A));
    assert_eq!(c.theme.seed, hex_seed);
    assert_eq!(c.theme.backdrop, BackdropCapability::MicaAlt);
    assert!(
        (c.accessibility.min_text_aa - 5.0).abs() < 1e-9
            && (c.accessibility.min_text_aaa - 7.25).abs() < 1e-9
            && (c.accessibility.min_data_contrast - 3.0).abs() < 1e-9
    );
    assert_eq!(
        c.components.preferred_patterns,
        ["knowledge-pattern", "settings-pattern"]
    );
    assert_eq!(DesignContract::from_toml(&c.to_toml()), Ok(c));
}

#[test]
fn canonical_to_toml_round_trips_all_sections_and_overrides() {
    let mut c = DesignContract::new("brand-kit", PresetId::Atmosphere);
    c.theme.seed = SeedColor::Custom(RgbaColor::from_hex(0x2E_8B_7A));
    c.theme.density = Some(Density::Standard);
    c.theme.backdrop = BackdropCapability::MicaAlt;
    c.theme.serif_headings = Some(true);
    c.theme.mono_ui = Some(false);
    c.theme.custom_name = Some("Studio \"Celadon\"".to_owned());
    c.overrides = OverridesSection {
        shell_layout: Some(ShellLayoutKind::FloatingIsland),
        nav_style: Some(NavStyle::GridIndex),
        card_style: Some(CardStyle::HardOffsetCard),
        button_style: Some(ButtonStyle::RaisedKeycap),
        input_style: Some(InputStyle::RecessedWell),
        switch_style: Some(SwitchStyle::HardwareRocker),
        border_style: Some(BorderStyle::BoldInk),
        card_shadow: Some(ShadowElevation::SoftSculpted),
        overlay_shadow: Some(ShadowElevation::Floating),
        interaction_signature: Some(InteractionSignature::PhysicalDetent),
    };
    c.accessibility.min_text_aa = 4.55;
    c.accessibility.require_keyboard_nav = false;
    c.components.preferred_patterns = vec!["mini-workbench".to_owned()];
    c.components.disallowed_components = vec!["toast".to_owned()];

    let txt = c.to_toml();
    assert!(txt.starts_with("# norel.toml - Norel design contract (schema v1)\n[project]\n"));
    assert!(txt.contains("[overrides]\n") && txt.contains("min_text_aa = 4.55\n"));
    assert_eq!(DesignContract::from_toml(&txt), Ok(c));
}

#[test]
fn parser_reports_syntax_errors_with_exact_line_numbers() {
    let h = "[project]\nname = \"x\"\nschema_version = 1\n";
    let syn = |s: &str, l: usize| assert_err(s, K::Syntax, l, "");
    let hs = |s: &str, l: usize| syn(&format!("{h}{s}"), l);
    syn("name = \"x\"\n[project]\n", 1);
    syn("[project.sub]\nname = \"x\"\n", 1);
    syn("[[project]]\nname = \"x\"\n", 1);
    syn("[project]\nname = \"bad\\x20\"\nschema_version = 1\n", 2);
    syn("[project]\nname = \"\"\"multi\"\"\"\n", 2);
    syn("[project]\nname = { a = 1 }\n", 2);
    syn("[project]\nname = \"x\"\nschema_version = 2026-12-08\n", 3);
    hs("[accessibility]\nmin_text_aa = 7.\n", 5);
    hs("[accessibility]\nmin_text_aa = .5\n", 5);
    hs("[components]\npreferred_patterns = [\"a\" \"b\"]\n", 5);
    hs("[components]\npreferred_patterns = [\n\"a\"\n", 5);
    hs("[components]\npreferred_patterns = [\"a\"] extra\n", 5);
}

#[test]
fn parser_reports_all_semantic_parse_error_kinds_and_suggestions() {
    use K::*;
    let h = "[project]\nname = \"x\"\nschema_version = 1\n";
    let t = format!("{h}[theme]\npreset = \"ceramic\"\n");
    let hc = |s: &str, k: K, l: usize, sub: &str| assert_err(&format!("{h}{s}"), k, l, sub);
    let tc = |s: &str, k: K, l: usize, sub: &str| assert_err(&format!("{t}{s}"), k, l, sub);
    hc(
        "[them]\npreset = \"ceramic\"\n",
        UnknownSection,
        4,
        "`[theme]`",
    );
    hc("[theme]\nprese = \"ceramic\"\n", UnknownKey, 5, "`preset`");
    tc(
        "[accessibility]\nmin_text = 4.5\n",
        UnknownKey,
        7,
        "`min_text_aa`",
    );
    hc("[project]\nname = \"y\"\n", DuplicateSection, 4, "");
    let dup = "[project]\nname = \"x\"\nname = \"y\"\nschema_version = 1\n";
    assert_err(dup, DuplicateKey, 3, "");
    let bad_ver = "[project]\nname = \"x\"\nschema_version = \"1\"\n";
    assert_err(bad_ver, TypeMismatch, 3, "");
    tc(
        "[components]\npreferred_patterns = [123]\n",
        TypeMismatch,
        7,
        "",
    );
    tc("seed = \"#16A34A\"\n", InvalidValue, 6, "");
    tc("custom_seed_hex = \"16A34A\"\n", InvalidValue, 6, "");
    tc("[accessibility]\nmin_text_aa = 25.0\n", InvalidValue, 7, "");
    let long = format!(
        "[project]\nname = \"{}\"\nschema_version = 1\n",
        "a".repeat(65)
    );
    assert_err(&long, InvalidValue, 2, "");
    assert_err(h, MissingRequired, 0, "`[theme]`");
    let no_name = "[project]\nschema_version = 1\n[theme]\npreset = \"ceramic\"\n";
    assert_err(no_name, MissingRequired, 0, "name");
    tc(
        "seed = \"celadon\"\ncustom_seed_hex = \"#2E8B7A\"\n",
        ConflictingKeys,
        7,
        "",
    );
    let v2 = "[project]\nname = \"x\"\nschema_version = 2\n[theme]\npreset = \"ceramic\"\n";
    assert_err(v2, UnsupportedSchema, 3, "");
}

#[test]
fn preset_round_trip_preserves_style_for_all_24_preset_mode_combos() {
    let caps = PlatformCapabilities::detect_baseline();
    for preset_id in PresetId::ALL {
        for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Oled] {
            let mut cfg = DesignConfig::for_preset(preset_id);
            cfg.mode = mode;
            let orig = DesignPreset::resolve(cfg, caps);
            let contract = DesignContract::from_preset(&orig, "matrix-check");
            assert!(contract.overrides.is_empty(), "{preset_id:?}/{mode:?}");
            assert!(contract.theme.serif_headings.is_none() && contract.theme.mono_ui.is_none());
            assert_eq!(contract.to_preset(orig.capabilities).style, orig.style);
            assert_eq!(DesignContract::from_toml(&contract.to_toml()), Ok(contract));
        }
    }
}

#[test]
fn custom_mixed_preset_round_trips_overrides_and_explicit_border_mix() {
    let caps = PlatformCapabilities::for_platform(PlatformKind::Linux);
    let mixed = DesignPreset::builder(PresetId::Ceramic)
        .name("Kiln Terminal")
        .mode(ThemeMode::Dark)
        .custom_seed_hex("#2E8B7A")
        .density(Density::Compact)
        .card_style(CardStyle::HardOffsetCard)
        .border_style(BorderStyle::Hairline)
        .button_style(ButtonStyle::TonalPill)
        .nav_style(NavStyle::GridIndex)
        .card_shadow(ShadowElevation::HardOffset)
        .interaction_signature(InteractionSignature::ElasticRipple)
        .mono_ui(true)
        .typography_serif(true)
        .build();
    let baseline = DesignContract::from_preset(&mixed, "kiln").to_preset(caps);
    let contract = DesignContract::from_preset(&baseline, "kiln");

    assert_eq!(contract.theme.custom_name.as_deref(), Some("Kiln Terminal"));
    assert_eq!(contract.theme.mono_ui, Some(true));
    assert_eq!(contract.theme.serif_headings, Some(true));
    let expected_ov = OverridesSection {
        nav_style: Some(NavStyle::GridIndex),
        card_style: Some(CardStyle::HardOffsetCard),
        button_style: Some(ButtonStyle::TonalPill),
        border_style: Some(BorderStyle::Hairline),
        card_shadow: Some(ShadowElevation::HardOffset),
        interaction_signature: Some(InteractionSignature::ElasticRipple),
        ..OverridesSection::default()
    };
    assert_eq!(contract.overrides, expected_ov);

    let reparsed = parse_ok(&contract.to_toml());
    assert_eq!(reparsed, contract);
    let rebuilt = reparsed.to_preset(caps);
    assert_eq!(rebuilt.style, baseline.style);
    assert_eq!(rebuilt.interaction.nav_style, NavStyle::GridIndex);
    assert_eq!(
        rebuilt.feedback.signature,
        InteractionSignature::ElasticRipple
    );
    assert_codes(&reparsed.validate(caps), &["I051"]);
}

#[test]
fn validator_covers_all_error_warning_info_codes_and_badges() {
    let caps = PlatformCapabilities::for_platform(PlatformKind::Linux);
    let mut c = DesignContract::new("audit", PresetId::Precision);
    c.project.schema_version = 2;
    c.accessibility.min_text_aaa = 20.5;
    c.accessibility.min_text_aa = 20.5;
    c.accessibility.min_data_contrast = 20.5;
    c.theme.backdrop = BackdropCapability::Mica;
    c.overrides.card_style = Some(CardStyle::HardOffsetCard);
    c.overrides.border_style = Some(BorderStyle::Hairline);
    c.components.preferred_patterns =
        vec!["settings-pattern".into(), "button".into(), "ghost".into()];
    c.components.disallowed_components =
        vec!["settings-pattern".into(), "switch".into(), "missing".into()];
    let rep = c.validate(caps);
    assert!(!rep.passed() && rep.badge().starts_with("FAIL · "));
    let expected = [
        "E001", "E010", "E011", "E012", "E040", "E041", "E042", "W043", "W050", "I051",
    ];
    assert_codes(&rep, &expected);

    let mut warn_c = DesignContract::new("low-floors", PresetId::Ceramic);
    warn_c.accessibility.min_text_aa = 3.5;
    warn_c.accessibility.min_text_aaa = 6.0;
    warn_c.accessibility.min_data_contrast = 2.5;
    let warn_rep = warn_c.validate(caps);
    assert!(warn_rep.passed() && warn_rep.warning_count() == 3);
    assert_eq!(warn_rep.badge(), "WARN · 3 warnings");
    assert!(warn_rep.diagnostics.iter().all(|d| d.code == "W060"));

    let mut one_warn = DesignContract::new("one-warn", PresetId::Precision);
    one_warn.theme.backdrop = BackdropCapability::Mica;
    assert_eq!(one_warn.validate(caps).badge(), "WARN · 1 warning");
}

#[test]
fn validator_covers_e013_e020_e021_and_w030_via_resolved_audit() {
    let caps = PlatformCapabilities::for_platform(PlatformKind::Linux);
    let contract = DesignContract::new("resolved-audit", PresetId::Precision);
    let mut preset = contract.to_preset(caps);
    preset.style.colors.primary = preset.style.colors.surfaces.surface;
    preset.style.show_focus_ring = false;
    preset.interaction.keyboard_focus_ring = false;
    let rep = validate_resolved(&contract, &preset, caps, &ComponentRegistry::builtin());
    assert_codes(&rep, &["E013", "E020", "E021"]);

    let mut one_err = DesignContract::new("one-err", PresetId::Precision);
    one_err.project.schema_version = 9;
    assert_eq!(one_err.validate(caps).badge(), "FAIL · 1 error");

    let reg = ComponentRegistry {
        schema_version: 1,
        norel_version: "0.1.0",
        components: vec![
            dummy_entry(
                "pat",
                RegistryCategory::Patterns,
                "full",
                "Group",
                &["bad-btn", "note"],
            ),
            dummy_entry("bad-btn", RegistryCategory::Controls, "none", "Button", &[]),
            dummy_entry("note", RegistryCategory::DataDisplay, "none", "Note", &[]),
        ],
    };
    let mut kb = DesignContract::new("kb-check", PresetId::Precision);
    kb.components.preferred_patterns = vec!["pat".into()];
    let clean = kb.to_preset(caps);
    let rep = validate_resolved(&kb, &clean, caps, &reg);
    let w030s: Vec<_> = rep
        .diagnostics
        .iter()
        .filter(|d| d.code == "W030")
        .collect();
    assert_eq!(w030s.len(), 1);
    assert!(w030s[0].message.contains("bad-btn"));

    kb.accessibility.require_keyboard_nav = false;
    let suppressed = validate_resolved(&kb, &clean, caps, &reg);
    assert!(suppressed.diagnostics.iter().all(|d| d.code != "W030"));
}
