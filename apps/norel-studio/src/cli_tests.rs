use norel_design::{Density, PresetId, RgbaColor, SeedColor, ThemeMode};

use super::{ComponentsPage, FoundationsPage, PatternsPage, StudioCliArgs, StudioPage};

#[test]
fn defaults_match_precision_workbench() {
    let parsed = StudioCliArgs::parse_iter(Vec::<&str>::new());
    assert!(parsed.is_ok());
    if let Ok(args) = parsed {
        assert_eq!(args.config.preset, PresetId::Precision);
        assert_eq!(args.config.seed, SeedColor::Cobalt);
        assert_eq!(args.config.mode, ThemeMode::Dark);
        assert_eq!(args.config.density, None);
        assert_eq!(args.config.effective_density(), Density::Compact);
        assert_eq!(args.page, StudioPage::Patterns(PatternsPage::MiniWorkbench));
        assert!(args.inspector_open);
        assert!(!args.open_dialog);
        assert!(!args.open_sheet);
        assert_eq!(args.auto_exit_ms, None);
    }
}

#[test]
fn tonal_inherits_indigo_and_standard_density() {
    let parsed = StudioCliArgs::parse_iter(["--preset", "tonal", "--theme", "light"]);
    assert!(parsed.is_ok());
    if let Ok(args) = parsed {
        assert_eq!(args.config.preset, PresetId::Tonal);
        assert_eq!(args.config.seed, SeedColor::Indigo);
        assert_eq!(args.config.mode, ThemeMode::Light);
        assert_eq!(args.config.effective_density(), Density::Standard);
    }
}

#[test]
fn full_flags_and_hex_seed_parse_cleanly() {
    let parsed = StudioCliArgs::parse_iter([
        "--preset=tonal",
        "--seed",
        "#1E88E5",
        "--theme=oled",
        "--density",
        "comfortable",
        "--page",
        "overlays",
        "--inspector=closed",
        "--open-dialog",
        "--open-sheet",
        "--auto-exit-ms",
        "2500",
        "--width",
        "960",
        "--height",
        "640",
    ]);
    assert!(parsed.is_ok());
    if let Ok(args) = parsed {
        assert_eq!(args.config.preset, PresetId::Tonal);
        assert_eq!(
            args.config.seed,
            SeedColor::Custom(RgbaColor::from_hex(0x1E_88_E5))
        );
        assert_eq!(args.config.mode, ThemeMode::Oled);
        assert_eq!(args.config.density, Some(Density::Comfortable));
        assert_eq!(
            args.page,
            StudioPage::Components(ComponentsPage::OverlaysAndFeedback)
        );
        assert!(!args.inspector_open);
        assert!(args.open_dialog);
        assert!(args.open_sheet);
        assert_eq!(args.auto_exit_ms, Some(2500));
        assert_eq!(args.window_width, 960.0);
        assert_eq!(args.window_height, 640.0);
    }
}

#[test]
fn rejects_invalid_values() {
    assert!(StudioCliArgs::parse_iter(["--preset", "unknown"]).is_err());
    assert!(StudioCliArgs::parse_iter(["--theme", "neon"]).is_err());
    assert!(StudioCliArgs::parse_iter(["--page", "missing"]).is_err());
    assert!(StudioCliArgs::parse_iter(["--inspector", "maybe"]).is_err());
    assert!(StudioCliArgs::parse_iter(["--auto-exit-ms", "abc"]).is_err());
    assert!(StudioCliArgs::parse_iter(["--preset"]).is_err());
}

#[test]
fn page_search_matches_slug_label_and_keywords() {
    let colors = StudioPage::Foundations(FoundationsPage::ColorsAndElevation);
    assert!(colors.matches_query(""));
    assert!(colors.matches_query("WCAG"));
    assert!(colors.matches_query("foundations"));
    assert!(!colors.matches_query("virtual"));

    let chat = StudioPage::Patterns(PatternsPage::Chat);
    assert!(chat.matches_query("reasoning"));
    assert!(chat.matches_query("patterns"));
}

#[test]
fn phase3_pattern_pages_and_aliases_parse_cleanly() {
    assert_eq!(StudioPage::ALL.len(), 11);
    for (idx, meta) in StudioPage::ALL.iter().enumerate() {
        assert_eq!(meta.page.index(), idx);
        assert_eq!(meta.page.meta().slug, meta.slug);
        assert_eq!(StudioPage::parse_slug(meta.slug), Some(meta.page));
    }

    let cases = [
        ("settings", PatternsPage::Settings),
        ("prefs", PatternsPage::Settings),
        ("files", PatternsPage::Files),
        ("file-browser", PatternsPage::Files),
        ("browser", PatternsPage::Files),
        ("chat", PatternsPage::Chat),
        ("agent", PatternsPage::Chat),
        ("knowledge", PatternsPage::Knowledge),
        ("notes", PatternsPage::Knowledge),
        ("docs", PatternsPage::Knowledge),
    ];
    for (flag, expected) in cases {
        let parsed = StudioCliArgs::parse_iter(["--page", flag]);
        assert!(parsed.is_ok(), "failed to parse --page {flag}");
        if let Ok(args) = parsed {
            assert_eq!(args.page, StudioPage::Patterns(expected));
        }
    }
}
