//! Safe UTF-8 local file I/O helpers and `EditorLab` native open/save dialog handlers.

use std::fs;
use std::path::{Path, PathBuf};

use gpui_kit::{Context, Entity, EntityId, SharedString, Window};
use norel_design::pane::ToastLevel;
use norel_ui::{CodeLanguage, CodeSnapshot, NorelCodeEditor, NorelFileDialog, NorelRoot};

use super::editor_lab::EditorLab;

/// Maximum local file size accepted by Studio's EditorLab open/drop actions (4 MiB).
pub(super) const MAX_OPEN_FILE_BYTES: u64 = 4 * 1024 * 1024;

pub(super) const SAMPLES: &[(&str, &str)] = &[
    (
        "main.rs",
        r#"// A small, searchable index of source documents.
#[derive(Debug)]
struct Document {
    title: String,
    lines: usize,
}

impl Document {
    fn summary(&self) -> String {
        format!("{} · {} lines", self.title, self.lines)
    }
}

fn main() {
    let doc = Document {
        title: "编辑器示例 🦀".into(),
        lines: 21,
    };
    println!("{}", doc.summary());
}

#[derive(Default)]
struct Index {
    entries: Vec<Document>,
}

impl Index {
    fn add(&mut self, document: Document) {
        self.entries.push(document);
    }

    fn total_lines(&self) -> usize {
        self.entries.iter().map(|doc| doc.lines).sum()
    }

    fn find(&self, query: &str) -> Vec<&Document> {
        let term = query.to_lowercase();

        self.entries
            .iter()
            .filter(|doc| doc.title.to_lowercase().contains(&term))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_title_without_case() {
        let mut index = Index::default();
        index.add(Document {
            title: "Editor notes".into(),
            lines: 12,
        });

        assert_eq!(index.find("EDITOR").len(), 1);
        assert_eq!(index.total_lines(), 12);
    }
}
"#,
    ),
    (
        "model.ts",
        r#"/* Each tab has an independent history.
   Try Alt + Up or Down to move a line. */
interface Document {
  title: string;
  lines: number;
}

export function titles(docs: Document[]): string[] {
  return docs.filter(doc => doc.lines > 0)
             .map(doc => doc.title);
}
"#,
    ),
    (
        "stats.py",
        r#"def word_counts(lines: list[str]) -> dict[str, int]:
    """Count words in a document.
    Whitespace is ignored.
    """
    counts = {}
    for line in lines:
        for word in line.split():
            counts[word] = counts.get(word, 0) + 1
    return counts

print(word_counts(["one two", "two three"]))
"#,
    ),
    (
        "theme.json",
        r#"{
  "name": "Slate",
  "enabled": true,
  "editor": {
    "tabSize": 2,
    "wrap": false,
    "font": "Cascadia Mono"
  }
}
"#,
    ),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct LoadedDocument {
    pub path: PathBuf,
    pub name: SharedString,
    pub content: String,
}

pub(super) fn read_text_file(path: &Path) -> Result<LoadedDocument, String> {
    let meta =
        fs::metadata(path).map_err(|err| format!("Cannot access {}: {err}", path.display()))?;
    if !meta.is_file() {
        return Err(format!("Skipped non-file path {}", path.display()));
    }
    if meta.len() > MAX_OPEN_FILE_BYTES {
        return Err(format!(
            "{} exceeds the 4 MiB editor preview limit",
            display_name(path)
        ));
    }
    let content = fs::read_to_string(path)
        .map_err(|err| format!("Cannot read {} as UTF-8: {err}", display_name(path)))?;
    Ok(LoadedDocument {
        path: path.to_path_buf(),
        name: display_name(path).into(),
        content,
    })
}

pub(super) fn write_text_file(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|err| format!("Cannot create directory {}: {err}", parent.display()))?;
    }
    fs::write(path, text.as_bytes())
        .map_err(|err| format!("Cannot save {}: {err}", display_name(path)))
}

pub(super) fn default_save_directory(current: Option<&Path>) -> PathBuf {
    current
        .and_then(Path::parent)
        .filter(|dir| !dir.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(std::env::temp_dir)
}

pub(super) fn display_name(path: &Path) -> String {
    path.file_name()
        .and_then(|s| s.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| "untitled.txt".to_owned())
}

impl EditorLab {
    pub(super) fn handle_save_requested(
        &mut self,
        index: usize,
        editor: &Entity<NorelCodeEditor>,
        snapshot: &CodeSnapshot,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(path) = self.buffers[index].path.clone() {
            match write_text_file(&path, &snapshot.to_string()) {
                Ok(()) => {
                    editor.update(cx, |e, cx| e.mark_saved(snapshot.clone(), cx));
                    NorelRoot::push_toast(
                        ToastLevel::Success,
                        "Saved file",
                        display_name(&path),
                        w,
                        cx,
                    );
                }
                Err(err) => {
                    NorelRoot::push_toast(ToastLevel::Error, "Save failed", err, w, cx);
                }
            }
        } else {
            editor.update(cx, |e, cx| e.mark_saved(snapshot.clone(), cx));
        }
    }

    pub(super) fn open_files_from_disk(
        &mut self,
        paths: &[PathBuf],
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut opened_any = false;
        for path in paths {
            match read_text_file(path) {
                Ok(doc) => {
                    if let Some(existing) = self
                        .buffers
                        .iter()
                        .position(|buf| buf.path.as_deref() == Some(doc.path.as_path()))
                    {
                        let lang = CodeLanguage::detect(doc.name.as_ref());
                        self.buffers[existing]
                            .editor
                            .update(cx, |e, cx| e.load(doc.content, lang, w, cx));
                        self.buffers[existing].modified = false;
                        self.switch(existing, w, cx);
                    } else {
                        let buffer = self.make_buffer(
                            doc.name.clone(),
                            Some(doc.path),
                            doc.content.into(),
                            "Local file",
                            w,
                            cx,
                        );
                        self.buffers.push(buffer);
                        self.switch(self.buffers.len() - 1, w, cx);
                    }
                    NorelRoot::push_toast(ToastLevel::Success, "Opened file", doc.name, w, cx);
                    opened_any = true;
                }
                Err(err) => {
                    NorelRoot::push_toast(ToastLevel::Warning, "Cannot open file", err, w, cx);
                }
            }
        }
        if opened_any {
            cx.notify();
        }
    }

    pub(super) fn prompt_open_file(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let task = NorelFileDialog::open_file(Some("Open source file"), cx);
        cx.spawn_in(w, async move |this, cx| match task.await {
            Ok(Some(path)) => {
                let _ = this.update_in(cx, |lab, w, cx| lab.open_files_from_disk(&[path], w, cx));
            }
            Ok(None) => {}
            Err(err) => {
                let _ = this.update_in(cx, |_, w, cx| {
                    NorelRoot::push_toast(
                        ToastLevel::Error,
                        "Open dialog failed",
                        err.to_string(),
                        w,
                        cx,
                    );
                });
            }
        })
        .detach();
    }

    pub(super) fn prompt_save_as(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let active_buf = &self.buffers[self.active];
        let editor = active_buf.editor.clone();
        let editor_id = editor.entity_id();
        let snapshot = editor.read(cx).snapshot(cx);
        let dir = default_save_directory(active_buf.path.as_deref());
        let suggested = active_buf.name.clone();
        let task = NorelFileDialog::save_file(&dir, Some(suggested.as_ref()), cx);

        cx.spawn_in(w, async move |this, cx| match task.await {
            Ok(Some(path)) => {
                let _ = this.update_in(cx, |lab, w, cx| {
                    lab.complete_save_as(editor_id, &editor, snapshot, path, w, cx);
                });
            }
            Ok(None) => {}
            Err(err) => {
                let _ = this.update_in(cx, |_, w, cx| {
                    NorelRoot::push_toast(
                        ToastLevel::Error,
                        "Save dialog failed",
                        err.to_string(),
                        w,
                        cx,
                    );
                });
            }
        })
        .detach();
    }

    fn complete_save_as(
        &mut self,
        editor_id: EntityId,
        editor: &Entity<NorelCodeEditor>,
        snapshot: CodeSnapshot,
        path: PathBuf,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match write_text_file(&path, &snapshot.to_string()) {
            Ok(()) => {
                editor.update(cx, |e, cx| e.mark_saved(snapshot, cx));
                let name = display_name(&path);
                if let Some(buf) = self
                    .buffers
                    .iter_mut()
                    .find(|b| b.editor.entity_id() == editor_id)
                {
                    buf.path = Some(path);
                    buf.name = name.clone().into();
                    buf.modified = editor.read(cx).modified();
                }
                NorelRoot::push_toast(ToastLevel::Success, "Saved file", name, w, cx);
                cx.notify();
            }
            Err(err) => {
                NorelRoot::push_toast(ToastLevel::Error, "Save failed", err, w, cx);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_and_write_text_file_roundtrip_and_reject_invalid_inputs() {
        let unique = format!(
            "norel-editor-io-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        );
        let dir = std::env::temp_dir().join(unique);
        let text_path = dir.join("sample.rs");
        let bin_path = dir.join("binary.dat");

        assert!(write_text_file(&text_path, "fn main() {}\n").is_ok());
        let loaded = read_text_file(&text_path);
        assert!(loaded.is_ok());
        if let Ok(doc) = loaded {
            assert_eq!(doc.name.as_ref(), "sample.rs");
            assert_eq!(doc.content, "fn main() {}\n");
        }

        assert!(fs::write(&bin_path, [0xff_u8, 0xfe_u8, 0x00_u8]).is_ok());
        assert!(read_text_file(&bin_path).is_err());
        assert!(read_text_file(&dir).is_err());

        let _ = fs::remove_dir_all(&dir);
    }
}
