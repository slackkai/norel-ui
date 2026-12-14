use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use norel_ui::norel_design::keymap::{CommandDescriptor, KeyChord};
use norel_ui::norel_design::paths::{AppPaths as _, StandardAppPaths};
use norel_ui::norel_design::preset::PresetId;
use norel_ui::{
    CodeLanguage, FieldErrors, FormValidate, WorkspaceSnapshot, require_non_empty, require_range,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkbenchSection {
    #[default]
    Workspace,
    Settings,
    Shortcuts,
}

impl WorkbenchSection {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Workspace => "workspace",
            Self::Settings => "settings",
            Self::Shortcuts => "shortcuts",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id {
            "settings" => Self::Settings,
            "shortcuts" => Self::Shortcuts,
            _ => Self::Workspace,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DocMeta {
    pub key: String,
    pub title: String,
    pub path_hint: String,
    pub language: CodeLanguage,
    pub author: String,
    pub soft_wrap: bool,
    pub line_numbers: bool,
    pub zoom_percent: f32,
}

impl FormValidate for DocMeta {
    fn validate(&self) -> FieldErrors {
        let mut errs = FieldErrors::new();
        require_non_empty(
            &mut errs,
            "title",
            &self.title,
            "Document title is required",
        );
        require_non_empty(
            &mut errs,
            "author",
            &self.author,
            "Owner/author is required",
        );
        require_range(
            &mut errs,
            "zoom_percent",
            self.zoom_percent,
            75.0,
            200.0,
            "Zoom must be between 75% and 200%",
        );
        errs
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorkbenchSettings {
    pub preset: PresetId,
    pub dark_mode: bool,
    pub locale: String,
    pub auto_restore_layout: bool,
    pub default_zoom_pct: f32,
}

impl Default for WorkbenchSettings {
    fn default() -> Self {
        Self {
            preset: PresetId::Precision,
            dark_mode: true,
            locale: "en".into(),
            auto_restore_layout: true,
            default_zoom_pct: 100.0,
        }
    }
}

impl FormValidate for WorkbenchSettings {
    fn validate(&self) -> FieldErrors {
        let mut errs = FieldErrors::new();
        require_range(
            &mut errs,
            "default_zoom_pct",
            self.default_zoom_pct,
            75.0,
            200.0,
            "Editor zoom must be between 75% and 200%",
        );
        errs
    }
}

pub fn sample_documents() -> Vec<(DocMeta, &'static str)> {
    vec![
        (
            DocMeta {
                key: "doc-main".into(),
                title: "main.rs".into(),
                path_hint: "src/main.rs".into(),
                language: CodeLanguage::Rust,
                author: "Platform Team".into(),
                soft_wrap: false,
                line_numbers: true,
                zoom_percent: 100.0,
            },
            "use norel_ui::{NorelApp, NorelTitlebar};\n\n\
             fn main() {\n\
                 // Standalone Norel Workbench sample buffer.\n\
                 println!(\"Norel Workbench ready\");\n\
             }\n",
        ),
        (
            DocMeta {
                key: "doc-config".into(),
                title: "manifest.json".into(),
                path_hint: "config/manifest.json".into(),
                language: CodeLanguage::Json,
                author: "Build Systems".into(),
                soft_wrap: true,
                line_numbers: true,
                zoom_percent: 100.0,
            },
            "{\n  \"workspace\": \"pro-workbench\",\n  \"preset\": \"precision\",\n  \"restoreLayout\": true\n}\n",
        ),
        (
            DocMeta {
                key: "doc-notes".into(),
                title: "notes.md".into(),
                path_hint: "docs/notes.md".into(),
                language: CodeLanguage::PlainText,
                author: "Architecture".into(),
                soft_wrap: true,
                line_numbers: false,
                zoom_percent: 105.0,
            },
            "# Architecture Notes\n\n\
             - Drag tabs or dock edges to rearrange panes.\n\
             - Press Ctrl/Cmd+K to open the Command Palette.\n\
             - Drop a local source file on Explorer to load it.\n",
        ),
    ]
}

/// Standard command descriptors registered into [`norel_ui::CommandHub`].
pub fn workbench_command_descriptors() -> Vec<CommandDescriptor> {
    vec![
        CommandDescriptor::new("wb.palette", "Open Command Palette", "General")
            .with_description("Search and invoke workbench actions")
            .with_shortcut(KeyChord::primary('k'))
            .with_when("Workbench"),
        CommandDescriptor::new("wb.save_active", "Save Active Document", "File")
            .with_description("Commit active editor buffer and metadata")
            .with_shortcut(KeyChord::primary('s'))
            .with_when("Editor"),
        CommandDescriptor::new("wb.open_file", "Open File...", "File")
            .with_description("Load a local file into the active editor")
            .with_shortcut(KeyChord::primary('o'))
            .with_when("Workbench"),
        CommandDescriptor::new("wb.save_layout", "Save Workspace Layout", "Layout")
            .with_description("Persist current dock & tab layout to disk")
            .with_shortcut(KeyChord::primary_shift('s'))
            .with_when("Workbench"),
        CommandDescriptor::new("wb.restore_layout", "Restore Saved Layout", "Layout")
            .with_description("Re-apply the last saved dock snapshot"),
        CommandDescriptor::new("wb.reset_layout", "Reset Default Layout", "Layout")
            .with_description("Return all panels to initial dock regions"),
        CommandDescriptor::new("wb.toggle_theme", "Toggle Dark / Light Mode", "Appearance")
            .with_description("Switch color scheme live across the window")
            .with_shortcut(KeyChord::primary_shift('d'))
            .with_when("Workbench"),
        CommandDescriptor::new("wb.cycle_preset", "Cycle Design Preset", "Appearance")
            .with_description("Step through all 8 Norel design languages")
            .with_shortcut(KeyChord::primary_shift('p'))
            .with_when("Workbench"),
        CommandDescriptor::new(
            "wb.toggle_locale",
            "Switch UI Language (EN / 中文)",
            "Appearance",
        )
        .with_description("Verify CJK and English layout resilience"),
    ]
}

/// File store persisting [`WorkspaceSnapshot`] JSON to the OS app config directory.
#[derive(Clone, Debug)]
pub struct WorkbenchLayoutStore {
    path: PathBuf,
}

impl WorkbenchLayoutStore {
    pub fn default_app_store() -> Self {
        let dir = StandardAppPaths::current()
            .config_dir("NorelProWorkbenchExample")
            .unwrap_or_else(|_| std::env::temp_dir().join("norel-pro-workbench"));
        Self {
            path: dir.join("workspace-layout.json"),
        }
    }

    #[cfg(test)]
    pub fn at_path(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    #[cfg(test)]
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> Result<Option<WorkspaceSnapshot>, String> {
        let raw = match fs::read_to_string(&self.path) {
            Ok(s) => s,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(format!("read layout failed: {err}")),
        };
        WorkspaceSnapshot::from_json(&raw)
            .map(Some)
            .map_err(|err| format!("invalid layout snapshot: {err}"))
    }

    pub fn save(&self, snapshot: &WorkspaceSnapshot) -> Result<(), String> {
        let json = snapshot
            .to_json()
            .map_err(|err| format!("serialize layout failed: {err}"))?;
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|err| format!("mkdir failed: {err}"))?;
        }
        let tmp = temp_sibling(&self.path);
        fs::write(&tmp, json.as_bytes()).map_err(|err| format!("write failed: {err}"))?;
        if fs::rename(&tmp, &self.path).is_err() {
            let res = fs::write(&self.path, json.as_bytes());
            let _ = fs::remove_file(&tmp);
            res.map_err(|err| format!("write failed: {err}"))?;
        }
        Ok(())
    }
}

fn temp_sibling(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_else(|| "workspace-layout.json".into());
    name.push(format!(".tmp.{}", std::process::id()));
    path.with_file_name(name)
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
