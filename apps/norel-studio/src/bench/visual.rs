//! Stable snapshots of real Studio components, with no alternate paint path.
use crate::cli::{PatternsPage, StudioPage};
use gpui_kit::{Entity, Focusable as _, Window};
use norel_ui::{
    CanvasInput, CanvasPoint as P, CodeLanguage, GraphEdit, GraphLink, NorelCodeEditor,
    NorelNodeEditor,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Visual {
    Caret,
    Find,
    Selection,
    Node,
    Wire,
}

const SOURCE: &str = r#"// 精确查找 · Unicode 🦀
fn locate(needle: &str, text: &str) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }
    text.find(needle)
}

fn normalize(text: &str) -> String {
    text.trim().to_lowercase()
}

fn main() {
    let title = normalize("Norel 编辑器");
    let index = locate("编辑", &title);
    println!("{index:?}");
}"#;

impl Visual {
    pub fn parse(name: &str) -> Result<Self, String> {
        match name.to_ascii_uppercase().as_str() {
            "E0" => Ok(Self::Caret),
            "E1" => Ok(Self::Find),
            "E2" => Ok(Self::Selection),
            "G0" => Ok(Self::Node),
            "G-WIRE" => Ok(Self::Wire),
            _ => Err(format!("unknown --visual-state '{name}'")),
        }
    }
    pub fn page(self) -> StudioPage {
        StudioPage::Patterns(match self {
            Self::Node | Self::Wire => PatternsPage::Graph,
            _ => PatternsPage::Editor,
        })
    }

    pub fn editor(self, editor: Entity<NorelCodeEditor>, window: &Window) {
        window.on_next_frame(move |w, cx| {
            editor.update(cx, |e, cx| {
                e.load(SOURCE, CodeLanguage::Rust, w, cx);
                e.go_to(1, 16, w, cx);
                w.focus(&e.focus_handle(cx), cx);
            });
            if self == Self::Caret {
                return;
            }
            apply_editor_visual(self, editor, 4, w);
        });
    }

    pub fn graph(self, editor: Entity<NorelNodeEditor>, window: &Window) {
        // Fit after the canvas has reported its actual size to the view.
        window.on_next_frame(move |w, _| {
            w.on_next_frame(move |w, cx| {
                editor.update(cx, |e, cx| {
                    e.fit(cx);
                    let Some(origin) = e.display_position(3) else {
                        return;
                    };
                    let at = e.viewport().to_screen(origin + P::new(60., 18.));
                    e.handle_input(CanvasInput::Down { at, clicks: 1 }, w, cx);
                    e.handle_input(CanvasInput::Up(at), w, cx);
                    if self == Self::Wire {
                        let link = GraphLink::new(3, "View", 4, "View");
                        let Some((at, end)) = e.link_endpoints(&link) else {
                            return;
                        };
                        if let Ok(true) = e.edit(GraphEdit::Disconnect(link), cx) {
                            e.handle_input(CanvasInput::Down { at, clicks: 1 }, w, cx);
                            e.handle_input(CanvasInput::Drag(end - P::new(10., 18.)), w, cx);
                        }
                    }
                });
            })
        });
    }
}

fn apply_editor_visual(
    kind: Visual,
    editor: Entity<NorelCodeEditor>,
    retries: u8,
    window: &Window,
) {
    window.on_next_frame(move |w, cx| {
        let folded = editor.update(cx, |e, cx| e.set_folded(8, true, cx));
        if !folded && retries > 0 {
            apply_editor_visual(kind, editor, retries - 1, w);
            return;
        }
        editor.update(cx, |e, cx| {
            let Some(start) = SOURCE.find("needle") else {
                return;
            };
            e.select(start..start + "needle".len(), cx);
            if kind == Visual::Selection {
                w.focus(&e.focus_handle(cx), cx);
            }
            if kind == Visual::Find {
                e.find(true, cx);
                e.state().update(cx, |s, cx| {
                    if s.search_session().matcher.current() == Some(0) {
                        s.next_search_match(cx);
                    }
                    let matches = &s.search_session().matcher;
                    if let Some(range) = matches
                        .matched_ranges()
                        .get(matches.current_match_index())
                        .cloned()
                    {
                        s.set_selected_range(range.end..range.end, cx);
                    }
                });
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn anchors_stay_inside_the_fixture() {
        assert_eq!(SOURCE.matches("needle").count(), 3);
        assert!(
            SOURCE
                .lines()
                .nth(1)
                .is_some_and(|s| s.starts_with("fn locate(needle"))
        );
        assert!(
            SOURCE
                .lines()
                .nth(8)
                .is_some_and(|s| s.starts_with("fn normalize"))
        );
    }
}
