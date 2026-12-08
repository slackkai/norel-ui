use norel_design::{BackdropCapability, Density, PresetId, RgbaColor, SeedColor, ThemeMode};

use super::{ComponentsPage, FoundationsPage, PatternsPage, StudioCliArgs, StudioPage};

#[test]
fn defaults_match_precision_workbench() {
    let parsed = StudioCliArgs::parse_iter(Vec::<&str>::new());
    assert!(parsed.is_ok());
    if let Ok(args) = parsed {
        assert_eq!(args.config.preset, PresetId::Precision);
        assert_eq!(args.config.seed, SeedColor::Cobalt);
        assert_eq!(args.config.mode, ThemeMode::Dark);
        assert_eq!(args.config.requested_backdrop, BackdropCapability::Opaque);
        assert_eq!(args.config.density, None);
        assert_eq!(args.config.effective_density(), Density::Compact);
        assert_eq!(args.page, StudioPage::Patterns(PatternsPage::MiniWorkbench));
        assert!(args.inspector_open);
        assert!(!args.open_dialog);
        assert!(!args.open_sheet);
        assert!(!args.open_palette);
        assert_eq!(args.auto_exit_ms, None);
    }
}

#[test]
fn tonal_paper_and_atmosphere_inherit_preset_defaults() {
    let tonal = StudioCliArgs::parse_iter(["--preset", "tonal", "--theme", "light"]);
    assert!(tonal.is_ok());
    if let Ok(args) = tonal {
        assert_eq!(args.config.preset, PresetId::Tonal);
        assert_eq!(args.config.seed, SeedColor::Indigo);
        assert_eq!(args.config.mode, ThemeMode::Light);
        assert_eq!(args.config.requested_backdrop, BackdropCapability::Opaque);
        assert_eq!(args.config.effective_density(), Density::Standard);
    }

    let paper = StudioCliArgs::parse_iter(["--preset", "paper"]);
    assert!(paper.is_ok());
    if let Ok(args) = paper {
        assert_eq!(args.config.preset, PresetId::Paper);
        assert_eq!(args.config.seed, SeedColor::Terracotta);
        assert_eq!(args.config.mode, ThemeMode::Light);
        assert_eq!(args.config.requested_backdrop, BackdropCapability::Opaque);
        assert_eq!(args.config.effective_density(), Density::Comfortable);
    }

    let paper_dark = StudioCliArgs::parse_iter(["--preset=paper", "--theme=dark"]);
    assert!(paper_dark.is_ok());
    if let Ok(args) = paper_dark {
        assert_eq!(args.config.preset, PresetId::Paper);
        assert_eq!(args.config.mode, ThemeMode::Dark);
    }

    let atmosphere = StudioCliArgs::parse_iter(["--preset", "atmosphere"]);
    assert!(atmosphere.is_ok());
    if let Ok(args) = atmosphere {
        assert_eq!(args.config.preset, PresetId::Atmosphere);
        assert_eq!(args.config.seed, SeedColor::Sage);
        assert_eq!(args.config.mode, ThemeMode::Dark);
        assert_eq!(
            args.config.requested_backdrop,
            PresetId::Atmosphere.default_backdrop()
        );
        assert_eq!(args.config.effective_density(), Density::Standard);
    }
}

#[test]
fn tactile_swiss_and_signal_seed_parse_with_preset_defaults() {
    let tactile = StudioCliArgs::parse_iter(["--preset", "tactile"]);
    assert!(tactile.is_ok());
    if let Ok(args) = tactile {
        assert_eq!(args.config.preset, PresetId::Tactile);
        assert_eq!(args.config.seed, SeedColor::Signal);
        assert_eq!(args.config.mode, ThemeMode::Light);
        assert_eq!(args.config.requested_backdrop, BackdropCapability::Opaque);
        assert_eq!(args.config.effective_density(), Density::Standard);
    }

    let swiss = StudioCliArgs::parse_iter(["--preset=swiss", "--seed=signal", "--theme=dark"]);
    assert!(swiss.is_ok());
    if let Ok(args) = swiss {
        assert_eq!(args.config.preset, PresetId::Swiss);
        assert_eq!(args.config.seed, SeedColor::Signal);
        assert_eq!(args.config.mode, ThemeMode::Dark);
        assert_eq!(args.config.requested_backdrop, BackdropCapability::Opaque);
        assert_eq!(args.config.effective_density(), Density::Standard);
    }

    let swiss_default = StudioCliArgs::parse_iter(["--preset", "swiss"]);
    assert!(swiss_default.is_ok());
    if let Ok(args) = swiss_default {
        assert_eq!(args.config.preset, PresetId::Swiss);
        assert_eq!(args.config.seed, SeedColor::Rose);
        assert_eq!(args.config.mode, ThemeMode::Light);
    }

    let help = StudioCliArgs::help_text();
    assert!(help.contains("tactile"));
    assert!(help.contains("swiss"));
    assert!(help.contains("signal"));
}

#[test]
fn full_flags_backdrop_palette_and_hex_seed_parse_cleanly() {
    let parsed = StudioCliArgs::parse_iter([
        "--preset=atmosphere",
        "--seed",
        "#1E88E5",
        "--theme=oled",
        "--backdrop=mica-alt",
        "--density",
        "comfortable",
        "--page",
        "lists",
        "--inspector=closed",
        "--open-dialog",
        "--open-sheet",
        "--open-palette",
        "--auto-exit-ms",
        "2500",
        "--width",
        "960",
        "--height",
        "640",
    ]);
    assert!(parsed.is_ok());
    if let Ok(args) = parsed {
        assert_eq!(args.config.preset, PresetId::Atmosphere);
        assert_eq!(
            args.config.seed,
            SeedColor::Custom(RgbaColor::from_hex(0x1E_88_E5))
        );
        assert_eq!(args.config.mode, ThemeMode::Oled);
        assert_eq!(args.config.requested_backdrop, BackdropCapability::MicaAlt);
        assert_eq!(args.config.density, Some(Density::Comfortable));
        assert_eq!(
            args.page,
            StudioPage::Components(ComponentsPage::ListsAndData)
        );
        assert!(!args.inspector_open);
        assert!(args.open_dialog);
        assert!(args.open_sheet);
        assert!(args.open_palette);
        assert_eq!(args.auto_exit_ms, Some(2500));
        assert_eq!(args.window_width, 960.0);
        assert_eq!(args.window_height, 640.0);
    }
}

#[test]
fn rejects_invalid_values() {
    assert!(StudioCliArgs::parse_iter(["--preset", "unknown"]).is_err());
    assert!(StudioCliArgs::parse_iter(["--theme", "neon"]).is_err());
    assert!(StudioCliArgs::parse_iter(["--backdrop", "glass"]).is_err());
    assert!(StudioCliArgs::parse_iter(["--page", "missing"]).is_err());
    assert!(StudioCliArgs::parse_iter(["--inspector", "maybe"]).is_err());
    assert!(StudioCliArgs::parse_iter(["--auto-exit-ms", "abc"]).is_err());
    assert!(StudioCliArgs::parse_iter(["--preset"]).is_err());
    assert!(StudioCliArgs::parse_iter(["--backdrop"]).is_err());
}

#[test]
fn page_search_matches_slug_label_and_keywords() {
    let colors = StudioPage::Foundations(FoundationsPage::ColorsAndElevation);
    assert!(colors.matches_query(""));
    assert!(colors.matches_query("WCAG"));
    assert!(colors.matches_query("foundations"));
    assert!(!colors.matches_query("virtual"));

    let materials = StudioPage::Foundations(FoundationsPage::StylesAndMaterials);
    assert!(materials.matches_query("mica"));
    assert!(materials.matches_query("paper"));

    let lists = StudioPage::Components(ComponentsPage::ListsAndData);
    assert!(lists.matches_query("skeleton"));
    assert!(lists.matches_query("kbd"));

    let layout = StudioPage::Components(ComponentsPage::LayoutPrimitives);
    assert!(layout.matches_query("resizable"));
    assert!(layout.matches_query("accordion"));

    let chat = StudioPage::Patterns(PatternsPage::Chat);
    assert!(chat.matches_query("reasoning"));
    assert!(chat.matches_query("patterns"));
}

#[test]
fn all_14_pages_and_aliases_parse_cleanly() {
    assert_eq!(StudioPage::ALL.len(), 14);
    for (idx, meta) in StudioPage::ALL.iter().enumerate() {
        assert_eq!(meta.page.index(), idx);
        assert_eq!(meta.page.meta().slug, meta.slug);
        assert_eq!(StudioPage::parse_slug(meta.slug), Some(meta.page));
    }

    let cases = [
        (
            "materials",
            StudioPage::Foundations(FoundationsPage::StylesAndMaterials),
        ),
        (
            "styles",
            StudioPage::Foundations(FoundationsPage::StylesAndMaterials),
        ),
        (
            "backdrop",
            StudioPage::Foundations(FoundationsPage::StylesAndMaterials),
        ),
        (
            "presets",
            StudioPage::Foundations(FoundationsPage::StylesAndMaterials),
        ),
        (
            "lists",
            StudioPage::Components(ComponentsPage::ListsAndData),
        ),
        ("data", StudioPage::Components(ComponentsPage::ListsAndData)),
        (
            "table",
            StudioPage::Components(ComponentsPage::ListsAndData),
        ),
        (
            "lists-data",
            StudioPage::Components(ComponentsPage::ListsAndData),
        ),
        (
            "layout",
            StudioPage::Components(ComponentsPage::LayoutPrimitives),
        ),
        (
            "splits",
            StudioPage::Components(ComponentsPage::LayoutPrimitives),
        ),
        (
            "surfaces",
            StudioPage::Components(ComponentsPage::LayoutPrimitives),
        ),
        (
            "primitives",
            StudioPage::Components(ComponentsPage::LayoutPrimitives),
        ),
        ("settings", StudioPage::Patterns(PatternsPage::Settings)),
        ("prefs", StudioPage::Patterns(PatternsPage::Settings)),
        ("files", StudioPage::Patterns(PatternsPage::Files)),
        ("file-browser", StudioPage::Patterns(PatternsPage::Files)),
        ("browser", StudioPage::Patterns(PatternsPage::Files)),
        ("chat", StudioPage::Patterns(PatternsPage::Chat)),
        ("agent", StudioPage::Patterns(PatternsPage::Chat)),
        ("knowledge", StudioPage::Patterns(PatternsPage::Knowledge)),
        ("notes", StudioPage::Patterns(PatternsPage::Knowledge)),
        ("docs", StudioPage::Patterns(PatternsPage::Knowledge)),
    ];
    for (flag, expected) in cases {
        let parsed = StudioCliArgs::parse_iter(["--page", flag]);
        assert!(parsed.is_ok(), "failed to parse --page {flag}");
        if let Ok(args) = parsed {
            assert_eq!(args.page, expected);
        }
    }
}
