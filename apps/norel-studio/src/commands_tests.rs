use norel_design::{
    BackdropCapability, CommandId, Density, KeyChord, PresetId, SeedColor, ThemeMode,
};

use super::{
    StudioCommandIntent, build_palette_command_registry, build_studio_command_registry,
    resolve_studio_command,
};
use crate::cli::StudioPage;

#[test]
fn every_registered_command_routes_to_an_intent() {
    let registry = build_studio_command_registry();
    // 8 standard + 14 pages + 8 presets + 3 modes + 5 backdrops + 8 seeds + 3 densities + 2 code = 51.
    assert_eq!(registry.len(), 51);
    for cmd in registry.all() {
        assert!(
            resolve_studio_command(&cmd.id).is_some(),
            "unrouted command id: {}",
            cmd.id
        );
    }

    let palette = build_palette_command_registry();
    assert_eq!(palette.len(), registry.len() - 1);
    assert!(
        palette
            .get(&CommandId::new("norel.command_palette"))
            .is_none()
    );
}

#[test]
fn covers_all_pages_presets_modes_backdrops_seeds_densities_and_shortcuts() {
    let registry = build_studio_command_registry();

    for meta in StudioPage::ALL {
        let id = CommandId::new(format!("studio.page.{}", meta.slug));
        assert_eq!(
            resolve_studio_command(&id),
            Some(StudioCommandIntent::NavigatePage(meta.page))
        );
        assert!(registry.get(&id).is_some());
    }

    for preset in PresetId::ALL {
        let id = CommandId::new(format!(
            "studio.preset.{}",
            preset.label().to_ascii_lowercase()
        ));
        assert_eq!(
            resolve_studio_command(&id),
            Some(StudioCommandIntent::SetPreset(preset))
        );
        assert!(registry.get(&id).is_some());
    }

    for (slug, mode) in [
        ("light", ThemeMode::Light),
        ("dark", ThemeMode::Dark),
        ("oled", ThemeMode::Oled),
    ] {
        let id = CommandId::new(format!("studio.mode.{slug}"));
        assert_eq!(
            resolve_studio_command(&id),
            Some(StudioCommandIntent::SetMode(mode))
        );
    }

    for backdrop in BackdropCapability::ALL {
        let id = CommandId::new(format!("studio.backdrop.{}", backdrop.slug()));
        assert_eq!(
            resolve_studio_command(&id),
            Some(StudioCommandIntent::SetBackdrop(backdrop))
        );
    }

    for seed in SeedColor::BUILTIN {
        let id = CommandId::new(format!("studio.seed.{}", seed.slug()));
        assert_eq!(
            resolve_studio_command(&id),
            Some(StudioCommandIntent::SetSeed(seed))
        );
    }

    for (slug, density) in [
        ("compact", Density::Compact),
        ("standard", Density::Standard),
        ("comfortable", Density::Comfortable),
    ] {
        let id = CommandId::new(format!("studio.density.{slug}"));
        assert_eq!(
            resolve_studio_command(&id),
            Some(StudioCommandIntent::SetDensity(density))
        );
    }

    assert!(!registry.find_by_chord(KeyChord::primary('k')).is_empty());
    assert!(
        !registry
            .find_by_chord(KeyChord::primary_shift('p'))
            .is_empty()
    );
    assert!(
        !registry
            .find_by_chord(KeyChord::primary_shift('t'))
            .is_empty()
    );
    assert!(!registry.find_by_chord(KeyChord::primary('i')).is_empty());
    assert!(!registry.find_by_chord(KeyChord::primary('b')).is_empty());
    assert!(
        !registry
            .find_by_chord(KeyChord::primary_shift('e'))
            .is_empty()
    );
    assert_eq!(
        resolve_studio_command(&CommandId::new("studio.toggle_code_contract")),
        Some(StudioCommandIntent::ToggleCodeContract)
    );
    assert_eq!(
        resolve_studio_command(&CommandId::new("studio.show_norel_toml")),
        Some(StudioCommandIntent::ShowNorelToml)
    );
}

#[test]
fn bilingual_search_matches_english_and_chinese_queries() {
    let registry = build_studio_command_registry();

    assert!(
        registry
            .search("纸张")
            .iter()
            .any(|c| c.id.as_str() == "studio.preset.paper")
    );
    assert!(
        registry
            .search("毛玻璃")
            .iter()
            .any(|c| c.id.as_str() == "studio.preset.atmosphere")
    );
    assert!(
        registry
            .search("硬件")
            .iter()
            .any(|c| c.id.as_str() == "studio.preset.tactile")
    );
    assert!(
        registry
            .search("瑞士")
            .iter()
            .any(|c| c.id.as_str() == "studio.preset.swiss")
    );
    assert!(
        registry
            .search("野兽派")
            .iter()
            .any(|c| c.id.as_str() == "studio.preset.swiss")
    );
    assert!(
        registry
            .search("信号橙")
            .iter()
            .any(|c| c.id.as_str() == "studio.seed.signal")
    );
    assert!(
        registry
            .search("signal")
            .iter()
            .any(|c| c.id.as_str() == "studio.seed.signal")
    );
    assert!(
        registry
            .search("骨架屏")
            .iter()
            .any(|c| c.id.as_str() == "studio.page.lists")
    );
    assert!(
        registry
            .search("分栏")
            .iter()
            .any(|c| c.id.as_str() == "studio.page.layout")
    );
    assert!(
        registry
            .search("检查器")
            .iter()
            .any(|c| c.id.as_str() == "norel.toggle_inspector")
    );
    assert!(
        registry
            .search("重置")
            .iter()
            .any(|c| c.id.as_str() == "norel.reset_defaults")
    );
    for (query, expected_id) in [
        ("terminal", "studio.preset.terminal"),
        ("mono", "studio.preset.terminal"),
        ("终端", "studio.preset.terminal"),
        ("ceramic", "studio.preset.ceramic"),
        ("porcelain", "studio.preset.ceramic"),
        ("陶瓷", "studio.preset.ceramic"),
        ("磷光绿", "studio.seed.phosphor"),
        ("青瓷", "studio.seed.celadon"),
        ("norel.toml", "studio.show_norel_toml"),
        ("contract", "studio.toggle_code_contract"),
    ] {
        assert!(
            registry
                .search(query)
                .iter()
                .any(|c| c.id.as_str() == expected_id),
            "expected query `{query}` to match `{expected_id}`"
        );
    }
}
