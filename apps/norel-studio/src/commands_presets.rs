//! Eight-preset command descriptors and Slice 4 Code & Contract command entries
//! extracted from [`super`] to keep command modules concise and readable.

use norel_design::{CommandDescriptor, CommandRegistry, KeyChord, PresetId};

/// All eight built-in Norel presets paired with CLI slugs and bilingual EN/中文 search keywords.
pub(super) const PRESET_COMMAND_ENTRIES: [(PresetId, &str, &str); 8] = [
    (
        PresetId::Precision,
        "precision",
        "precision preset hairline ide 精密 预设 设计语言",
    ),
    (
        PresetId::Tonal,
        "tonal",
        "tonal preset material hct 色阶 预设 设计语言",
    ),
    (
        PresetId::Paper,
        "paper",
        "paper preset reading ink warm 纸张 阅读 预设",
    ),
    (
        PresetId::Atmosphere,
        "atmosphere",
        "atmosphere preset mica acrylic vibrancy translucent 半透明 氛围 毛玻璃 预设",
    ),
    (
        PresetId::Tactile,
        "tactile",
        "tactile preset hardware braun rams anodized keycap 硬件 工业 触感 键帽 预设 设计语言",
    ),
    (
        PresetId::Swiss,
        "swiss",
        "swiss preset grid brutalist typographic ink offset 瑞士 网格 野兽派 平面 预设 设计语言",
    ),
    (
        PresetId::Terminal,
        "terminal",
        "terminal mono preset phosphor 终端 命令 预设 设计语言",
    ),
    (
        PresetId::Ceramic,
        "ceramic",
        "ceramic porcelain preset celadon 陶瓷 青瓷 预设 设计语言",
    ),
];

/// Registers all 8 built-in design preset commands into `registry`.
pub(super) fn register_preset_commands(registry: &mut CommandRegistry) {
    for (preset, slug, keywords) in PRESET_COMMAND_ENTRIES {
        registry.register(
            CommandDescriptor::new(
                format!("studio.preset.{slug}"),
                format!("Preset: {}", preset.label()),
                "Presets",
            )
            .with_description(preset.description())
            .with_keywords(keywords.split_whitespace()),
        );
    }
}

/// Registers Slice 4 Code & Contract inspector drawer commands (`Primary+Shift+E` and `norel.toml`).
pub(super) fn register_code_contract_commands(registry: &mut CommandRegistry) {
    registry.register(
        CommandDescriptor::new(
            "studio.toggle_code_contract",
            "Toggle Code & Contract",
            "Inspector",
        )
        .with_shortcut(KeyChord::primary_shift('e'))
        .with_description("Toggle the Code & Contract tab in the right Inspector drawer")
        .with_keywords(
            "code contract export registry rust json props a11y 代码 契约 导出".split_whitespace(),
        ),
    );

    registry.register(
        CommandDescriptor::new("studio.show_norel_toml", "Show norel.toml", "Inspector")
            .with_description("Open Code & Contract directly on the live norel.toml contract")
            .with_keywords(
                "toml norel.toml contract code export validation 契约 配置".split_whitespace(),
            ),
    );
}
