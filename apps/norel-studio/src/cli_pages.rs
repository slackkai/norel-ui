//! 3-tier [`StudioPage`] catalog (18 pages), slug parsing, and search matching.

/// Top-level 3-tier Studio navigation pages matching `docs/modules/slice1-contracts.md` §3.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StudioPage {
    Foundations(FoundationsPage),
    Components(ComponentsPage),
    Patterns(PatternsPage),
}

/// Foundations tier: color/elevation, styles/materials, typography/density, motion/feedback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FoundationsPage {
    ColorsAndElevation,
    StylesAndMaterials,
    TypographyAndDensity,
    MotionAndFeedback,
}

/// Components tier: controls, navigation, lists/data, overlays, and layout primitives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComponentsPage {
    ControlsAndInputs,
    NavigationAndTabs,
    ListsAndData,
    OverlaysAndFeedback,
    LayoutPrimitives,
}

/// Patterns tier: end-to-end reusable application patterns from `foundation/norel-ui`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PatternsPage {
    MiniWorkbench,
    Settings,
    Files,
    Chat,
    Knowledge,
    Workspace,
    Markdown,
    Graph,
    Editor,
}

/// Navigation metadata for one Studio page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageMeta {
    pub page: StudioPage,
    pub slug: &'static str,
    pub section: &'static str,
    pub label: &'static str,
    pub short_label: &'static str,
    pub keywords: &'static str,
}

impl StudioPage {
    /// Ordered catalog of all 18 Studio pages across all 3 tiers.
    pub const ALL: [PageMeta; 18] = [
        PageMeta {
            page: Self::Foundations(FoundationsPage::ColorsAndElevation),
            slug: "colors",
            section: "Foundations",
            label: "Colors & Elevation",
            short_label: "Colors",
            keywords: "color palette hct surface elevation ladder contrast wcag role",
        },
        PageMeta {
            page: Self::Foundations(FoundationsPage::StylesAndMaterials),
            slug: "materials",
            section: "Foundations",
            label: "Styles & Materials",
            short_label: "Materials",
            keywords: "style styles material materials preset paper atmosphere backdrop mica acrylic vibrancy surface policy",
        },
        PageMeta {
            page: Self::Foundations(FoundationsPage::TypographyAndDensity),
            slug: "typography",
            section: "Foundations",
            label: "Typography & Density",
            short_label: "Type",
            keywords: "typography font cjk latin density compact standard comfortable spacing",
        },
        PageMeta {
            page: Self::Foundations(FoundationsPage::MotionAndFeedback),
            slug: "motion",
            section: "Foundations",
            label: "Motion & Feedback",
            short_label: "Motion",
            keywords: "motion spring animation bezier easing feedback reduce reduced",
        },
        PageMeta {
            page: Self::Components(ComponentsPage::ControlsAndInputs),
            slug: "controls",
            section: "Components",
            label: "Controls & Inputs",
            short_label: "Controls",
            keywords: "button switch checkbox slider input textarea form ime control",
        },
        PageMeta {
            page: Self::Components(ComponentsPage::NavigationAndTabs),
            slug: "navigation",
            section: "Components",
            label: "Navigation & Tabs",
            short_label: "Nav",
            keywords: "navigation rail sidebar tabbar segmented pill underline surface scope",
        },
        PageMeta {
            page: Self::Components(ComponentsPage::ListsAndData),
            slug: "lists",
            section: "Components",
            label: "Lists & Data Views",
            short_label: "Lists",
            keywords: "list lists data table select dropdown tooltip context menu progress skeleton empty state kbd sort",
        },
        PageMeta {
            page: Self::Components(ComponentsPage::OverlaysAndFeedback),
            slug: "overlays",
            section: "Components",
            label: "Overlays & Feedback",
            short_label: "Overlays",
            keywords: "dialog sheet modal drawer popover toast notification overlay scroll",
        },
        PageMeta {
            page: Self::Components(ComponentsPage::LayoutPrimitives),
            slug: "layout",
            section: "Components",
            label: "Layout Primitives",
            short_label: "Layout",
            keywords: "layout split resizable inset frame surface scope accordion alert separator primitives",
        },
        PageMeta {
            page: Self::Patterns(PatternsPage::MiniWorkbench),
            slug: "workbench",
            section: "Patterns",
            label: "Mini Workbench",
            short_label: "Bench",
            keywords: "pattern workbench virtual list resizable logs diagnostics inspector",
        },
        PageMeta {
            page: Self::Patterns(PatternsPage::Settings),
            slug: "settings",
            section: "Patterns",
            label: "Settings",
            short_label: "Settings",
            keywords: "pattern settings preferences appearance behavior keybindings network search",
        },
        PageMeta {
            page: Self::Patterns(PatternsPage::Files),
            slug: "files",
            section: "Patterns",
            label: "File Browser",
            short_label: "Files",
            keywords: "pattern files browser explorer folder tree breadcrumb sort preview",
        },
        PageMeta {
            page: Self::Patterns(PatternsPage::Chat),
            slug: "chat",
            section: "Patterns",
            label: "Chat Agent",
            short_label: "Chat",
            keywords: "pattern chat agent ai assistant threads reasoning tool trace composer",
        },
        PageMeta {
            page: Self::Patterns(PatternsPage::Knowledge),
            slug: "knowledge",
            section: "Patterns",
            label: "Knowledge Base",
            short_label: "Notes",
            keywords: "pattern knowledge notes docs markdown outline toc reading checklist editor",
        },
        PageMeta {
            page: Self::Patterns(PatternsPage::Workspace),
            slug: "workspace",
            section: "Patterns",
            label: "Workspace Lab",
            short_label: "Dock",
            keywords: "windows detach return tabs split dock layout snapshot restore",
        },
        PageMeta {
            page: Self::Patterns(PatternsPage::Markdown),
            slug: "markdown",
            section: "Patterns",
            label: "Markdown",
            short_label: "Text",
            keywords: "markdown rich text code blocks table live preview task editor",
        },
        PageMeta {
            page: Self::Patterns(PatternsPage::Graph),
            slug: "graph",
            section: "Patterns",
            label: "Node Editor",
            short_label: "Graph",
            keywords: "node editor canvas graph workflow port link edge zoom pan dag",
        },
        PageMeta {
            page: Self::Patterns(PatternsPage::Editor),
            slug: "editor",
            section: "Patterns",
            label: "Code Editor",
            short_label: "Code",
            keywords: "code source editor syntax highlight find replace indent comment rust python javascript typescript json",
        },
    ];

    /// Parses a CLI `--page` slug case-insensitively.
    #[must_use]
    pub fn parse_slug(raw: &str) -> Option<Self> {
        let normalized = raw.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "colors" | "color" | "elevation" => {
                Some(Self::Foundations(FoundationsPage::ColorsAndElevation))
            }
            "materials" | "styles" | "backdrop" | "presets" => {
                Some(Self::Foundations(FoundationsPage::StylesAndMaterials))
            }
            "typography" | "type" | "density" => {
                Some(Self::Foundations(FoundationsPage::TypographyAndDensity))
            }
            "motion" | "feedback" | "spring" => {
                Some(Self::Foundations(FoundationsPage::MotionAndFeedback))
            }
            "controls" | "inputs" | "forms" => {
                Some(Self::Components(ComponentsPage::ControlsAndInputs))
            }
            "navigation" | "nav" | "tabs" => {
                Some(Self::Components(ComponentsPage::NavigationAndTabs))
            }
            "lists" | "data" | "table" | "lists-data" => {
                Some(Self::Components(ComponentsPage::ListsAndData))
            }
            "overlays" | "overlay" | "dialog" | "sheet" => {
                Some(Self::Components(ComponentsPage::OverlaysAndFeedback))
            }
            "layout" | "splits" | "surfaces" | "primitives" => {
                Some(Self::Components(ComponentsPage::LayoutPrimitives))
            }
            "workbench" | "mini-workbench" | "patterns" => {
                Some(Self::Patterns(PatternsPage::MiniWorkbench))
            }
            "settings" | "prefs" | "preferences" => Some(Self::Patterns(PatternsPage::Settings)),
            "files" | "file-browser" | "browser" => Some(Self::Patterns(PatternsPage::Files)),
            "chat" | "agent" | "chat-agent" => Some(Self::Patterns(PatternsPage::Chat)),
            "knowledge" | "notes" | "docs" => Some(Self::Patterns(PatternsPage::Knowledge)),
            "markdown" | "md" => Some(Self::Patterns(PatternsPage::Markdown)),
            "editor" | "code" => Some(Self::Patterns(PatternsPage::Editor)),
            "graph" | "canvas" | "nodes" => Some(Self::Patterns(PatternsPage::Graph)),
            "workspace" | "dock" => Some(Self::Patterns(PatternsPage::Workspace)),
            _ => None,
        }
    }

    /// Returns a stable `0..18` index for GPUI `ElementId` keying.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Foundations(FoundationsPage::ColorsAndElevation) => 0,
            Self::Foundations(FoundationsPage::StylesAndMaterials) => 1,
            Self::Foundations(FoundationsPage::TypographyAndDensity) => 2,
            Self::Foundations(FoundationsPage::MotionAndFeedback) => 3,
            Self::Components(ComponentsPage::ControlsAndInputs) => 4,
            Self::Components(ComponentsPage::NavigationAndTabs) => 5,
            Self::Components(ComponentsPage::ListsAndData) => 6,
            Self::Components(ComponentsPage::OverlaysAndFeedback) => 7,
            Self::Components(ComponentsPage::LayoutPrimitives) => 8,
            Self::Patterns(PatternsPage::MiniWorkbench) => 9,
            Self::Patterns(PatternsPage::Settings) => 10,
            Self::Patterns(PatternsPage::Files) => 11,
            Self::Patterns(PatternsPage::Chat) => 12,
            Self::Patterns(PatternsPage::Knowledge) => 13,
            Self::Patterns(PatternsPage::Workspace) => 14,
            Self::Patterns(PatternsPage::Markdown) => 15,
            Self::Patterns(PatternsPage::Graph) => 16,
            Self::Patterns(PatternsPage::Editor) => 17,
        }
    }

    /// Returns navigation metadata for this page.
    #[must_use]
    pub const fn meta(self) -> PageMeta {
        Self::ALL[self.index()]
    }

    /// Returns whether this page matches a case-insensitive search query.
    #[must_use]
    pub fn matches_query(self, query: &str) -> bool {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return true;
        }
        let m = self.meta();
        m.label.to_ascii_lowercase().contains(&q)
            || m.section.to_ascii_lowercase().contains(&q)
            || m.slug.contains(&q)
            || m.keywords.contains(&q)
    }
}
