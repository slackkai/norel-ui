//! Static preference catalog and category descriptors for [`super::SettingsPattern`].

/// Top-level category groups in [`super::SettingsPattern`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SettingsCategory {
    #[default]
    Appearance,
    Behavior,
    Keybindings,
    Network,
}

impl SettingsCategory {
    /// All categories in canonical display order.
    pub const ALL: [Self; 4] = [
        Self::Appearance,
        Self::Behavior,
        Self::Keybindings,
        Self::Network,
    ];

    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Appearance => "appearance",
            Self::Behavior => "behavior",
            Self::Keybindings => "keybindings",
            Self::Network => "network",
        }
    }

    #[must_use]
    pub fn from_id(raw: &str) -> Self {
        match raw {
            "behavior" => Self::Behavior,
            "keybindings" => Self::Keybindings,
            "network" => Self::Network,
            _ => Self::Appearance,
        }
    }

    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    #[must_use]
    pub const fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Behavior,
            2 => Self::Keybindings,
            3 => Self::Network,
            _ => Self::Appearance,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Appearance => "Appearance",
            Self::Behavior => "Behavior",
            Self::Keybindings => "Keybindings",
            Self::Network => "Network",
        }
    }

    #[must_use]
    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::Appearance => "Zoom, tinting & contrast",
            Self::Behavior => "Auto-save & session flow",
            Self::Keybindings => "Chords & keymap presets",
            Self::Network => "Proxy, timeout & telemetry",
        }
    }

    #[must_use]
    pub const fn keywords(self) -> &'static str {
        match self {
            Self::Appearance => "appearance theme display 外观 主题 显示",
            Self::Behavior => "behavior tabs session workflow 行为 标签 会话 工作流",
            Self::Keybindings => "keybindings shortcuts keymap 快捷键 键位 映射",
            Self::Network => "network http sync 网络 连接 同步",
        }
    }
}

/// Stable identifier for every configurable setting in [`super::settings_data::SettingsModel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingId {
    UiScale,
    AccentSurface,
    HighContrast,
    AutosaveDelayMs,
    ConfirmClose,
    RestoreSession,
    ChordPrefix,
    KeymapProfile,
    VimNavigation,
    ProxyEndpoint,
    TimeoutSecs,
    TelemetryOptIn,
}

impl SettingId {
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// Total number of registered workspace preferences.
pub const SETTING_COUNT: usize = 12;

/// Control kind and parameter metadata for a setting row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SettingKind {
    Toggle,
    Choice {
        options: &'static [&'static str],
    },
    Slider {
        min: f32,
        max: f32,
        step: f32,
        unit: &'static str,
        max_sample: &'static str,
    },
    Text {
        placeholder: &'static str,
    },
}

/// Static descriptor for a single configurable preference.
#[derive(Clone, Copy, Debug)]
pub struct SettingDescriptor {
    pub id: SettingId,
    pub category: SettingsCategory,
    pub title: &'static str,
    pub description: &'static str,
    pub keywords: &'static str,
    pub kind: SettingKind,
}

#[must_use]
pub const fn setting_descriptor(id: SettingId) -> &'static SettingDescriptor {
    &SETTINGS_CATALOG[id.index()]
}

const fn item(
    id: SettingId,
    category: SettingsCategory,
    title: &'static str,
    description: &'static str,
    keywords: &'static str,
    kind: SettingKind,
) -> SettingDescriptor {
    SettingDescriptor {
        id,
        category,
        title,
        description,
        keywords,
        kind,
    }
}

/// Complete catalog of 12 editable settings spanning all 4 categories.
pub const SETTINGS_CATALOG: [SettingDescriptor; SETTING_COUNT] = [
    item(
        SettingId::UiScale,
        SettingsCategory::Appearance,
        "Interface Zoom",
        "Scale UI typography and control rhythm across displays.",
        "zoom scale font dpi 缩放 比例 字体 界面",
        SettingKind::Slider {
            min: 85.0,
            max: 130.0,
            step: 5.0,
            unit: "%",
            max_sample: "130%",
        },
    ),
    item(
        SettingId::AccentSurface,
        SettingsCategory::Appearance,
        "Surface Tinting",
        "Blend seed hue subtly into elevated cards and inspector rails.",
        "surface tint color accent theme 表面 着色 色调 主题",
        SettingKind::Choice {
            options: &["Adaptive", "Neutral", "Vibrant"],
        },
    ),
    item(
        SettingId::HighContrast,
        SettingsCategory::Appearance,
        "High-Contrast Hairlines",
        "Strengthen 1px structural dividers for daylight and OLED clarity.",
        "contrast hairline border oled visibility 高对比度 边框 线条 清晰度",
        SettingKind::Toggle,
    ),
    item(
        SettingId::AutosaveDelayMs,
        SettingsCategory::Behavior,
        "Auto-Save Debounce",
        "Wait duration after the last edit before flushing buffers to disk.",
        "autosave debounce save delay flush 自动保存 防抖 延迟 保存",
        SettingKind::Slider {
            min: 200.0,
            max: 2000.0,
            step: 100.0,
            unit: " ms",
            max_sample: "2000 ms",
        },
    ),
    item(
        SettingId::ConfirmClose,
        SettingsCategory::Behavior,
        "Confirm Before Closing Tabs",
        "Prompt before closing panes or tabs that hold modified drafts.",
        "confirm close tab prompt guard 关闭 确认 标签 提示",
        SettingKind::Choice {
            options: &["Never", "Dirty Only", "Always"],
        },
    ),
    item(
        SettingId::RestoreSession,
        SettingsCategory::Behavior,
        "Restore Previous Workspace",
        "Re-open active panes, scroll offsets, and filters on launch.",
        "restore session startup workspace history 恢复 会话 启动 工作区",
        SettingKind::Toggle,
    ),
    item(
        SettingId::ChordPrefix,
        SettingsCategory::Keybindings,
        "Command Chord Prefix",
        "Primary shortcut prefix triggering multi-key workspace commands.",
        "chord prefix shortcut hotkey command 快捷键 前缀 和弦 命令",
        SettingKind::Text {
            placeholder: "e.g. Ctrl+K or Alt+Space",
        },
    ),
    item(
        SettingId::KeymapProfile,
        SettingsCategory::Keybindings,
        "Base Keymap Preset",
        "Select baseline navigation and editor bindings for all panes.",
        "keymap preset vscode jetbrains bindings 键位 方案 映射",
        SettingKind::Choice {
            options: &["Norel", "VS Code", "JetBrains"],
        },
    ),
    item(
        SettingId::VimNavigation,
        SettingsCategory::Keybindings,
        "Modal List Navigation (j/k)",
        "Navigate virtual lists and file trees using home-row keys.",
        "vim modal navigation list keyboard 键盘 导航 列表 模式",
        SettingKind::Toggle,
    ),
    item(
        SettingId::ProxyEndpoint,
        SettingsCategory::Network,
        "HTTP Proxy Endpoint",
        "Upstream HTTPS proxy URL used for package and telemetry sync.",
        "proxy endpoint url http network gateway 代理 服务器 地址 网络",
        SettingKind::Text {
            placeholder: "https://host:port",
        },
    ),
    item(
        SettingId::TimeoutSecs,
        SettingsCategory::Network,
        "Request Timeout",
        "Abort stalled sync or LSP health probes after this interval.",
        "timeout network request probe retry 超时 请求 网络 重试",
        SettingKind::Slider {
            min: 5.0,
            max: 60.0,
            step: 5.0,
            unit: " s",
            max_sample: "60 s",
        },
    ),
    item(
        SettingId::TelemetryOptIn,
        SettingsCategory::Network,
        "Share Anonymous Frame Metrics",
        "Upload frame-time histograms without workspace paths or content.",
        "telemetry metrics diagnostics privacy 遥测 性能 诊断 隐私",
        SettingKind::Toggle,
    ),
];
