//! Live, controlled source and native Markdown preview.
use gpui_kit::component::{
    h_flex,
    input::{InputEvent, Textarea, TextareaState},
    v_flex,
};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Subscription, Window, div, prelude::FluentBuilder as _, px, relative,
};
use norel_ui::{
    MarkdownState, NorelMarkdown, NorelSegmentItem, NorelSegmentedControl, active_design_preset,
    rgba_to_hsla, update_markdown_task,
};

const SOURCE: &str = r#"# Rendering notes

Select **rich text**, copy a code block or toggle a task. The source stays editable.

- [x] Resolve the theme
- [ ] Preview changes
- [ ] Export the document

| Layer | Owner |
| --- | --- |
| Selection and layout | Norel |
| Content and actions | Host |

> Edit the source in Split mode to see live changes.

```rust
let view = NorelMarkdown::new("readme", source);
```

[Inspect a link target](norel://reference/markdown)
"#;

pub(super) struct MarkdownLab {
    input: Entity<TextareaState>,
    preview: Entity<MarkdownState>,
    mode: SharedString,
    link: SharedString,
    _changes: Subscription,
}
impl MarkdownLab {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            TextareaState::new(w, cx)
                .rows(16)
                .soft_wrap(true)
                .default_value(SOURCE)
        });
        let preview = cx.new(|cx| MarkdownState::markdown(SOURCE, cx));
        let changes = cx.subscribe_in(&input, w, |this, state, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                let text = state.read(cx).value().to_string();
                this.preview.update(cx, |doc, cx| doc.set_text(&text, cx));
                this.link = SharedString::default();
                cx.notify();
            }
        });
        Self {
            input,
            preview,
            mode: "preview".into(),
            link: SharedString::default(),
            _changes: changes,
        }
    }
    fn preview(&self, cx: &mut Context<Self>) -> NorelMarkdown {
        let link = cx.weak_entity();
        let check = link.clone();
        NorelMarkdown::from_state(&self.preview)
            .scrollable(true)
            .on_link(move |target, _, cx| {
                let _ = link.update(cx, |this, cx| {
                    this.link = target.clone();
                    cx.notify();
                });
            })
            .on_task_toggle(move |event, w, cx| {
                let _ = check.update(cx, |this, cx| {
                    let mut src = this.input.read(cx).value().to_string();
                    if update_markdown_task(&mut src, event.marker_range(), event.checked()) {
                        this.input
                            .update(cx, |input, cx| input.set_value(src.clone(), w, cx));
                        this.preview.update(cx, |doc, cx| doc.set_text(&src, cx));
                        cx.notify();
                    }
                });
            })
    }
}

impl Render for MarkdownLab {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let st = active_design_preset(cx).style;
        let switch = NorelSegmentedControl::new(
            "document-mode",
            vec![
                NorelSegmentItem::new("source", "Source"),
                NorelSegmentItem::new("split", "Split"),
                NorelSegmentItem::new("preview", "Preview"),
            ],
            self.mode.clone(),
        )
        .small()
        .full_width(false)
        .on_change(cx.listener(|this, value: &SharedString, _, cx| {
            this.mode = value.clone();
            cx.notify();
        }));
        let status = if self.link.is_empty() {
            SharedString::from(format!(
                "{} characters",
                self.input.read(cx).value().chars().count()
            ))
        } else {
            self.link.clone()
        };
        let cell = || {
            div()
                .flex_1()
                .h_full()
                .min_w(px(0.))
                .min_h(px(0.))
                .overflow_hidden()
        };
        v_flex()
            .size_full()
            .min_h(px(0.))
            .gap(px(st.spacing.md))
            .p(px(st.spacing.md))
            .child(
                h_flex()
                    .w_full()
                    .gap(px(st.spacing.sm))
                    .flex_wrap()
                    .justify_between()
                    .child(switch)
                    .child(
                        div()
                            .min_w(px(0.))
                            .truncate()
                            .text_size(px(st.typography.caption_px))
                            .text_color(rgba_to_hsla(st.colors.on_surface_muted))
                            .child(status),
                    ),
            )
            .child(
                h_flex()
                    .flex_1()
                    .w_full()
                    .min_h(px(0.))
                    .gap(px(st.spacing.md))
                    .when(self.mode != "preview", |row| {
                        row.child(cell().child(Textarea::new(&self.input).h(relative(1.))))
                    })
                    .when(self.mode != "source", |row| {
                        row.child(cell().child(self.preview(cx)))
                    }),
            )
    }
}
