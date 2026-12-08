//! Norel Studio command palette registry (`CommandRegistry`) and pure command intent router.

use norel_design::{
    BackdropCapability, CommandDescriptor, CommandId, CommandRegistry, Density, PresetId,
    SeedColor, ThemeMode,
};

use crate::cli::{ComponentsPage, FoundationsPage, PatternsPage, StudioPage};

/// Pure execution intent resolved from a Studio [`CommandId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudioCommandIntent {
    NavigatePage(StudioPage),
    SetPreset(PresetId),
    CyclePreset,
    SetMode(ThemeMode),
    CycleThemeMode,
    SetBackdrop(BackdropCapability),
    SetSeed(SeedColor),
    SetDensity(Density),
    ToggleInspector,
    ToggleSidebar,
    FocusNavSearch,
    CloseInspector,
    ResetPresetDefaults,
    OpenCommandPalette,
}

/// Builds the full Norel Studio [`CommandRegistry`] used for global keybinding registration
/// and command search: standard suite actions + all 14 pages, 6 presets, 3 theme modes,
/// backdrop materials, 6 curated seeds, and 3 densities with bilingual EN/中文 keywords.
#[must_use]
pub fn build_studio_command_registry() -> CommandRegistry {
    let mut registry = CommandRegistry::with_standard_commands();
    register_page_commands(&mut registry);
    register_preset_commands(&mut registry);
    register_mode_commands(&mut registry);
    register_backdrop_commands(&mut registry);
    register_seed_commands(&mut registry);
    register_density_commands(&mut registry);
    registry
}

/// Builds the command registry displayed inside the live [`norel_ui::NorelCommandPalette`],
/// omitting the self-referential `norel.command_palette` entry while preserving every executable
/// navigation, appearance, backdrop, seed, density, layout, and reset command.
#[must_use]
pub fn build_palette_command_registry() -> CommandRegistry {
    let mut registry = build_studio_command_registry();
    registry.unregister(&CommandId::new("norel.command_palette"));
    registry
}

/// Routes a [`CommandId`] from [`build_studio_command_registry`] into a pure [`StudioCommandIntent`].
#[must_use]
pub fn resolve_studio_command(id: &CommandId) -> Option<StudioCommandIntent> {
    let raw = id.as_str();
    match raw {
        "norel.command_palette" => Some(StudioCommandIntent::OpenCommandPalette),
        "norel.find" => Some(StudioCommandIntent::FocusNavSearch),
        "norel.close_pane" => Some(StudioCommandIntent::CloseInspector),
        "norel.switch_preset" => Some(StudioCommandIntent::CyclePreset),
        "norel.cycle_theme" => Some(StudioCommandIntent::CycleThemeMode),
        "norel.toggle_inspector" => Some(StudioCommandIntent::ToggleInspector),
        "norel.toggle_sidebar" => Some(StudioCommandIntent::ToggleSidebar),
        "norel.reset_defaults" => Some(StudioCommandIntent::ResetPresetDefaults),
        _ => resolve_prefixed_command(raw),
    }
}

fn resolve_prefixed_command(raw: &str) -> Option<StudioCommandIntent> {
    if let Some(slug) = raw.strip_prefix("studio.page.") {
        return StudioPage::parse_slug(slug).map(StudioCommandIntent::NavigatePage);
    }
    if let Some(slug) = raw.strip_prefix("studio.preset.") {
        return PresetId::parse_str(slug).map(StudioCommandIntent::SetPreset);
    }
    if let Some(slug) = raw.strip_prefix("studio.mode.") {
        return ThemeMode::parse_str(slug).map(StudioCommandIntent::SetMode);
    }
    if let Some(slug) = raw.strip_prefix("studio.backdrop.") {
        return BackdropCapability::parse_str(slug).map(StudioCommandIntent::SetBackdrop);
    }
    if let Some(slug) = raw.strip_prefix("studio.seed.") {
        return SeedColor::parse_str(slug).map(StudioCommandIntent::SetSeed);
    }
    if let Some(slug) = raw.strip_prefix("studio.density.") {
        return Density::parse_str(slug).map(StudioCommandIntent::SetDensity);
    }
    None
}

fn register_page_commands(registry: &mut CommandRegistry) {
    for meta in StudioPage::ALL {
        let mut keywords: Vec<String> = meta
            .keywords
            .split_whitespace()
            .map(ToOwned::to_owned)
            .collect();
        keywords.push(meta.slug.to_string());
        keywords.push(meta.section.to_ascii_lowercase());
        keywords.push("page".to_string());
        keywords.push("页面".to_string());
        keywords.push("导航".to_string());
        keywords.extend(
            page_cjk_keywords(meta.page)
                .iter()
                .map(|s| (*s).to_string()),
        );

        registry.register(
            CommandDescriptor::new(
                format!("studio.page.{}", meta.slug),
                format!("Go to {}", meta.label),
                "Pages",
            )
            .with_description(format!("Open {} · {}", meta.section, meta.label))
            .with_keywords(keywords),
        );
    }
}

const PRESET_COMMAND_ENTRIES: [(PresetId, &str, &[&str]); 6] = [
    (
        PresetId::Precision,
        "precision",
        &[
            "precision",
            "preset",
            "hairline",
            "ide",
            "精密",
            "预设",
            "设计语言",
        ],
    ),
    (
        PresetId::Tonal,
        "tonal",
        &[
            "tonal",
            "preset",
            "material",
            "hct",
            "色阶",
            "预设",
            "设计语言",
        ],
    ),
    (
        PresetId::Paper,
        "paper",
        &[
            "paper", "preset", "reading", "ink", "warm", "纸张", "阅读", "预设",
        ],
    ),
    (
        PresetId::Atmosphere,
        "atmosphere",
        &[
            "atmosphere",
            "preset",
            "mica",
            "acrylic",
            "vibrancy",
            "translucent",
            "半透明",
            "氛围",
            "毛玻璃",
            "预设",
        ],
    ),
    (
        PresetId::Tactile,
        "tactile",
        &[
            "tactile",
            "preset",
            "hardware",
            "braun",
            "rams",
            "anodized",
            "keycap",
            "硬件",
            "工业",
            "触感",
            "键帽",
            "预设",
            "设计语言",
        ],
    ),
    (
        PresetId::Swiss,
        "swiss",
        &[
            "swiss",
            "preset",
            "grid",
            "brutalist",
            "typographic",
            "ink",
            "offset",
            "瑞士",
            "网格",
            "野兽派",
            "平面",
            "预设",
            "设计语言",
        ],
    ),
];

fn register_preset_commands(registry: &mut CommandRegistry) {
    for (preset, slug, keywords) in PRESET_COMMAND_ENTRIES {
        registry.register(
            CommandDescriptor::new(
                format!("studio.preset.{slug}"),
                format!("Preset: {}", preset.label()),
                "Presets",
            )
            .with_description(preset.description())
            .with_keywords(keywords.iter().copied()),
        );
    }
}

fn register_mode_commands(registry: &mut CommandRegistry) {
    let entries: [(ThemeMode, &str, &str, &[&str]); 3] = [
        (
            ThemeMode::Light,
            "light",
            "Switch Studio appearance to Light mode",
            &["light", "theme", "mode", "浅色", "亮色", "明暗"],
        ),
        (
            ThemeMode::Dark,
            "dark",
            "Switch Studio appearance to Dark mode",
            &["dark", "theme", "mode", "深色", "暗色", "明暗"],
        ),
        (
            ThemeMode::Oled,
            "oled",
            "Switch Studio appearance to pure #000000 OLED dark mode",
            &[
                "oled",
                "black",
                "true black",
                "theme",
                "mode",
                "纯黑",
                "明暗",
            ],
        ),
    ];

    for (mode, slug, description, keywords) in entries {
        registry.register(
            CommandDescriptor::new(
                format!("studio.mode.{slug}"),
                format!("Theme Mode: {}", mode.label()),
                "Appearance",
            )
            .with_description(description)
            .with_keywords(keywords.iter().copied()),
        );
    }
}

fn register_backdrop_commands(registry: &mut CommandRegistry) {
    for capability in BackdropCapability::ALL {
        let extra = match capability {
            BackdropCapability::Opaque => &["opaque", "solid", "不透明", "实色"][..],
            BackdropCapability::Mica => &["mica", "win11", "dwm", "云母", "半透明"][..],
            BackdropCapability::MicaAlt => &["mica-alt", "tabbed", "win11", "云母", "半透明"][..],
            BackdropCapability::Acrylic => &["acrylic", "blur", "frosted", "亚克力", "毛玻璃"][..],
            BackdropCapability::Vibrancy => &["vibrancy", "macos", "blur", "毛玻璃", "半透明"][..],
        };
        let mut keywords = vec!["backdrop", "material", "window", "背景", "材质"];
        keywords.extend_from_slice(extra);

        registry.register(
            CommandDescriptor::new(
                format!("studio.backdrop.{}", capability.slug()),
                format!("Backdrop: {}", capability.label()),
                "Backdrop",
            )
            .with_description(format!(
                "Request {} window backdrop (degrades safely to Opaque if unsupported)",
                capability.label()
            ))
            .with_keywords(keywords),
        );
    }
}

fn register_seed_commands(registry: &mut CommandRegistry) {
    for seed in SeedColor::BUILTIN {
        let cjk = match seed {
            SeedColor::Indigo => "靛蓝",
            SeedColor::Cobalt => "钴蓝",
            SeedColor::Sage => "鼠尾草",
            SeedColor::Terracotta => "赤陶",
            SeedColor::Rose => "玫瑰",
            SeedColor::Signal => "信号橙",
            SeedColor::Custom(_) => "自定义",
        };
        let hex = seed.color().to_hex_rgb();
        registry.register(
            CommandDescriptor::new(
                format!("studio.seed.{}", seed.slug()),
                format!("Seed Color: {} ({hex})", seed.label()),
                "Seed Color",
            )
            .with_description(format!("Apply curated {} HCT seed color", seed.label()))
            .with_keywords([
                seed.slug(),
                "seed",
                "color",
                "accent",
                "主题色",
                "种子色",
                cjk,
                &hex,
            ]),
        );
    }
}

fn register_density_commands(registry: &mut CommandRegistry) {
    let entries: [(Density, &str, &str, &[&str]); 3] = [
        (
            Density::Compact,
            "compact",
            "Tight desktop information density for pro tools",
            &["compact", "density", "spacing", "紧凑", "密度"],
        ),
        (
            Density::Standard,
            "standard",
            "Balanced default desktop spacing and control heights",
            &["standard", "density", "spacing", "标准", "默认", "密度"],
        ),
        (
            Density::Comfortable,
            "comfortable",
            "Generous reading and touch-friendly spacing rhythm",
            &["comfortable", "density", "spacing", "舒适", "宽敞", "密度"],
        ),
    ];

    for (density, slug, description, keywords) in entries {
        registry.register(
            CommandDescriptor::new(
                format!("studio.density.{slug}"),
                format!("Density: {}", density.label()),
                "Density",
            )
            .with_description(description)
            .with_keywords(keywords.iter().copied()),
        );
    }
}

const fn page_cjk_keywords(page: StudioPage) -> &'static [&'static str] {
    match page {
        StudioPage::Foundations(FoundationsPage::ColorsAndElevation) => {
            &["颜色", "调色板", "对比度", "层级"]
        }
        StudioPage::Foundations(FoundationsPage::StylesAndMaterials) => {
            &["风格", "材质", "背景", "预设对比", "毛玻璃"]
        }
        StudioPage::Foundations(FoundationsPage::TypographyAndDensity) => {
            &["排版", "字体", "密度", "间距"]
        }
        StudioPage::Foundations(FoundationsPage::MotionAndFeedback) => {
            &["动效", "弹簧", "反馈", "动画"]
        }
        StudioPage::Components(ComponentsPage::ControlsAndInputs) => {
            &["控件", "按钮", "开关", "输入框"]
        }
        StudioPage::Components(ComponentsPage::NavigationAndTabs) => &["导航", "标签页", "侧边栏"],
        StudioPage::Components(ComponentsPage::ListsAndData) => &[
            "列表",
            "数据",
            "表格",
            "下拉框",
            "骨架屏",
            "空状态",
            "快捷键",
        ],
        StudioPage::Components(ComponentsPage::OverlaysAndFeedback) => {
            &["浮层", "弹窗", "抽屉", "通知"]
        }
        StudioPage::Components(ComponentsPage::LayoutPrimitives) => {
            &["布局", "分栏", "表面", "手风琴", "原语"]
        }
        StudioPage::Patterns(PatternsPage::MiniWorkbench) => &["工作台", "日志", "诊断"],
        StudioPage::Patterns(PatternsPage::Settings) => &["设置", "偏好"],
        StudioPage::Patterns(PatternsPage::Files) => &["文件", "浏览器", "目录"],
        StudioPage::Patterns(PatternsPage::Chat) => &["对话", "聊天", "智能体"],
        StudioPage::Patterns(PatternsPage::Knowledge) => &["知识库", "笔记", "文档"],
    }
}

#[cfg(test)]
#[path = "commands_tests.rs"]
mod tests;
