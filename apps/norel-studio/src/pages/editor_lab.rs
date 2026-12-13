//! Independent retained documents in a single responsive editor frame.
use gpui_kit::component::{IconName, h_flex, v_flex};
use gpui_kit::{
    AnyElement, AnyView, AppContext as _, Context, Entity, Focusable as _, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement as _, Render, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use norel_ui::{
    CodeEditorEvent, CodeLanguage, NorelButton, NorelButtonSize, NorelCodeEditor,
    NorelDropdownMenu, NorelMenuItem, NorelTabItem, NorelTabs, NorelTooltip, TabStyle,
    active_design_preset, rgba_to_hsla as hs,
};

const SAMPLES: &[(&str, &str)] = &[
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

struct Buffer {
    editor: Entity<NorelCodeEditor>,
    tools: AnyView,
    modified: bool,
    _events: Subscription,
}

pub(super) struct EditorLab {
    active: usize,
    buffers: Vec<Buffer>,
    compact: bool,
}

impl EditorLab {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let buffers = SAMPLES
            .iter()
            .enumerate()
            .map(|(i, &(file, source))| {
                let editor = cx.new(|cx| {
                    NorelCodeEditor::new(source, CodeLanguage::detect(file), w, cx)
                        .framed(false)
                        .status_label("In memory")
                });
                let tools = NorelCodeEditor::toolbar(&editor, cx);
                let events = cx.subscribe(&editor, move |this: &mut Self, editor, event, cx| {
                    match event {
                        CodeEditorEvent::SaveRequested(snapshot) => {
                            editor.update(cx, |e, cx| e.mark_saved(snapshot.clone(), cx));
                        }
                        CodeEditorEvent::Changed => {}
                        _ => return,
                    }
                    let modified = editor.read(cx).modified();
                    if this.buffers[i].modified != modified {
                        this.buffers[i].modified = modified;
                        cx.notify();
                    }
                });
                Buffer {
                    editor,
                    tools,
                    modified: false,
                    _events: events,
                }
            })
            .collect();
        Self {
            active: 0,
            buffers,
            compact: false,
        }
    }

    pub(super) fn active_editor(&self) -> Entity<NorelCodeEditor> {
        self.buffers[self.active].editor.clone()
    }

    fn switch(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.active = index;
        w.focus(&self.buffers[index].editor.focus_handle(cx), cx);
        cx.notify();
    }

    fn tabs(&self, cx: &Context<Self>) -> AnyElement {
        let file = SAMPLES[self.active].0;
        let glyph = |i: usize| {
            if self.buffers[i].modified {
                IconName::Asterisk
            } else {
                IconName::FileText
            }
        };
        if self.compact {
            let items = SAMPLES.iter().enumerate().map(|(i, &(name, _))| {
                let weak = cx.weak_entity();
                NorelMenuItem::action(name)
                    .icon(glyph(i))
                    .checked(self.active == i)
                    .on_click(move |w, cx| {
                        let _ = weak.update(cx, |this, cx| this.switch(i, w, cx));
                    })
            });
            return NorelDropdownMenu::new("editor-files")
                .trigger(
                    NorelButton::new("current-file")
                        .small()
                        .ghost()
                        .label(file)
                        .icon(glyph(self.active))
                        .trailing_icon(IconName::ChevronDown),
                )
                .items(items)
                .into_any_element();
        }
        let tabs = SAMPLES
            .iter()
            .enumerate()
            .map(|(i, &(name, _))| NorelTabItem::new(name, name).icon(glyph(i)))
            .collect();
        NorelTabs::new("editor-buffers", tabs, file)
            .tab_style(TabStyle::Underline)
            .size(NorelButtonSize::Medium)
            .flex_nowrap()
            .border_b_0()
            .on_select(cx.listener(|this, key: &SharedString, w, cx| {
                if let Some(index) = SAMPLES.iter().position(|(s, _)| *s == key.as_str()) {
                    this.switch(index, w, cx);
                }
            }))
            .into_any_element()
    }

    fn lock(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let locked = self.buffers[self.active].editor.read(cx).read_only(cx);
        let label = if locked {
            "Enable editing"
        } else {
            "Read only"
        };
        div()
            .id("lock-tip")
            .tooltip(move |w, cx| NorelTooltip::new(label).build(w, cx))
            .child(
                NorelButton::new("editor-lock")
                    .ghost()
                    .xsmall()
                    .icon(if locked {
                        IconName::EyeOff
                    } else {
                        IconName::Eye
                    })
                    .selected(locked)
                    .aria_label(label)
                    .on_click(cx.listener(move |this, _, w, cx| {
                        let buffer = &this.buffers[this.active];
                        buffer
                            .editor
                            .update(cx, |e, cx| e.set_read_only(!locked, cx));
                        w.focus(&buffer.editor.focus_handle(cx), cx);
                        cx.notify();
                    })),
            )
    }

    fn cycle(&mut self, ev: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let k = &ev.keystroke;
        let m = k.modifiers;
        let active = self.buffers[self.active].editor.read(cx);
        if !(m.control || m.platform)
            || m.alt
            || m.shift
            || !active.focus_handle(cx).is_focused(w)
            || active.state().read(cx).is_composing()
        {
            return;
        }
        let n = self.buffers.len();
        let next = match k.key.as_str() {
            "pageup" => (self.active + n - 1) % n,
            "pagedown" => (self.active + 1) % n,
            _ => return,
        };
        self.switch(next, w, cx);
        cx.stop_propagation();
    }
}

impl Render for EditorLab {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let st = active_design_preset(cx).style;
        let c = &st.colors;
        let buffer = &self.buffers[self.active];
        let current = self.compact;
        let threshold = (st.typography.body_px * 53.).max(680.);
        let weak = cx.weak_entity();
        // Observe the actual pane, not the window. Do no work while the breakpoint is stable.
        let measure = canvas(
            move |bounds, w, cx| {
                let compact = bounds.size.width < px(threshold);
                if compact != current {
                    w.defer(cx, move |_, cx| {
                        let _ = weak.update(cx, |this, cx| {
                            if this.compact != compact {
                                this.compact = compact;
                                cx.notify();
                            }
                        });
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();

        let border_style = st.border_style;
        let bold = border_style == norel_design::spec::BorderStyle::BoldInk;
        let border_w = match border_style {
            norel_design::spec::BorderStyle::None => 0.,
            norel_design::spec::BorderStyle::BoldInk => 2.,
            _ => 1.,
        };
        let inner_r = (st.radius.sm - border_w).max(0.);
        let rule_color = hs(match border_style {
            norel_design::spec::BorderStyle::BoldInk
            | norel_design::spec::BorderStyle::BeveledChassis => c.outline,
            _ => c.outline_variant,
        });
        let bar = h_flex()
            .relative()
            .w_full()
            .flex_none()
            .min_w(px(0.))
            .h(px(36.))
            .gap(px(st.spacing.xs))
            .pr(px(st.spacing.sm))
            .bg(hs(c.surfaces.surface_container_low))
            .when(inner_r > 0., |el| el.rounded_t(px(inner_r)))
            .when(bold, |el| el.border_b_2().border_color(rule_color))
            .when(
                !bold && border_style != norel_design::spec::BorderStyle::None,
                |el| el.border_b_1().border_color(rule_color),
            )
            .child(measure)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .child(self.tabs(cx)),
            )
            .child(self.lock(cx))
            .child(buffer.tools.clone());
        let frame = v_flex()
            .size_full()
            .min_w(px(0.))
            .min_h(px(0.))
            .bg(hs(c.surfaces.surface_container_lowest))
            .rounded(px(st.radius.sm))
            .when(bold, |el| el.border_2().border_color(rule_color))
            .when(
                !bold && border_style != norel_design::spec::BorderStyle::None,
                |el| el.border_1().border_color(rule_color),
            )
            .on_key_down(cx.listener(Self::cycle))
            .child(
                v_flex()
                    .size_full()
                    .min_h(px(0.))
                    .min_w(px(0.))
                    .overflow_hidden()
                    .child(bar)
                    .child(
                        div()
                            .w_full()
                            .flex_1()
                            .min_h(px(0.))
                            .child(buffer.editor.clone()),
                    ),
            );
        div().size_full().p(px(st.spacing.sm)).child(frame)
    }
}
