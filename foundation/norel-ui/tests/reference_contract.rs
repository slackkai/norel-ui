#![forbid(unsafe_code)]

use norel_ui::norel_design::{
    BackdropCapability, Density, DesignContract, PlatformCapabilities, PresetId, SeedColor,
    ThemeMode,
};

const REFERENCE_CONTRACT_TOML: &str = include_str!("../../../docs/examples/norel.toml");

#[test]
fn reference_contract_parses_validates_builds_and_round_trips_byte_for_byte() {
    let contract = match DesignContract::from_toml(REFERENCE_CONTRACT_TOML) {
        Ok(contract) => contract,
        Err(err) => panic!("docs/examples/norel.toml failed to parse: {err}"),
    };

    assert_eq!(contract.project.name, "atelier-notes");
    assert_eq!(contract.project.schema_version, 1);
    assert_eq!(contract.theme.preset, PresetId::Ceramic);
    assert_eq!(contract.theme.mode, ThemeMode::Light);
    assert_eq!(contract.theme.seed, SeedColor::Celadon);
    assert_eq!(contract.theme.density, Some(Density::Comfortable));
    assert_eq!(contract.theme.backdrop, BackdropCapability::Opaque);
    assert_eq!(
        contract.components.preferred_patterns,
        ["knowledge-pattern", "settings-pattern"]
    );
    assert!(contract.components.disallowed_components.is_empty());

    let caps = PlatformCapabilities::detect_baseline();
    let report = contract.validate(caps);
    assert!(
        report.passed(),
        "reference contract failed validation: {:?}",
        report.diagnostics
    );
    assert_eq!(report.error_count(), 0);
    assert_eq!(
        report.warning_count(),
        0,
        "reference contract emitted warnings: {:?}",
        report.diagnostics
    );
    assert!(
        report.badge().starts_with("PASS · AAA "),
        "unexpected validation badge: {}",
        report.badge()
    );

    let preset = contract.to_preset(caps);
    assert_eq!(preset.id, PresetId::Ceramic);
    assert_eq!(preset.style.mode, ThemeMode::Light);
    assert_eq!(preset.config.seed, SeedColor::Celadon);
    assert_eq!(preset.config.density, Some(Density::Comfortable));
    assert_eq!(preset.style.resolved_backdrop, BackdropCapability::Opaque);
    assert!(preset.validate_contrast().is_all_pass());

    assert_eq!(
        contract.to_toml(),
        REFERENCE_CONTRACT_TOML,
        "docs/examples/norel.toml must match DesignContract::to_toml() byte-for-byte"
    );

    let round_tripped = DesignContract::from_preset(&preset, "atelier-notes").to_preset(caps);
    assert_eq!(round_tripped.style, preset.style);
}
