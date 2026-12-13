//! Optional retained controls. A host can place this strip next to its own tabs or omit it.
use super::{LineCommand, NorelCodeEditor as Editor};
use crate::{
    NorelButton, NorelDropdownMenu, NorelMenuItem, NorelTooltip, active_design_preset, rgba_to_hsla,
};
use gpui_kit::component::{IconName, h_flex};
use gpui_kit::{
    Anchor, AnyView, App, AppContext as _, Context, Entity, Focusable as _,
    InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, div, px,
};
use norel_design::spec::BorderStyle;

type Run = fn(&mut Editor, &mut Window, &mut Context<Editor>);

#[derive(PartialEq, Eq)]
struct Flags {
    locked: bool,
    modified: bool,
    comment: bool,
    fold: bool,
    wrap: bool,
    numbers: bool,
}

impl Flags {
    fn read(editor: &Entity<Editor>, cx: &App) -> Self {
        let e = editor.read(cx);
        Self {
            locked: e.read_only(cx),
            modified: e.modified,
            comment: e.language.line_comment().is_some(),
            fold: e.language != super::CodeLanguage::PlainText,
            wrap: e.wrap,
            numbers: e.numbers,
        }
    }
}

struct Tools {
    editor: Entity<Editor>,
    flags: Flags,
    _changes: Subscription,
}

impl Editor {
    /// Create once alongside the buffer. The host continues to handle SaveRequested.
    /// Reuse the returned view in the same window as the editor.
    pub fn toolbar(editor: &Entity<Self>, cx: &mut App) -> AnyView {
        cx.new(|cx| Tools {
            editor: editor.clone(),
            flags: Flags::read(editor, cx),
            _changes: cx.observe(editor, |this: &mut Tools, editor, cx| {
                let flags = Flags::read(&editor, cx);
                if this.flags != flags {
                    this.flags = flags;
                    cx.notify();
                }
            }),
        })
        .into()
    }
}

fn invoke(editor: &Entity<Editor>, run: Run, w: &mut Window, cx: &mut App) {
    w.focus(&editor.focus_handle(cx), cx);
    editor.update(cx, |e, cx| run(e, w, cx));
}

pub(super) fn shortcut(label: &'static str) -> gpui_kit::SharedString {
    if cfg!(target_os = "macos") {
        label
            .replace("Ctrl+Y", "Cmd+Shift+Z")
            .replace("Ctrl+", "Cmd+")
            .replace("Alt+", "Option+")
            .into()
    } else {
        label.into()
    }
}

impl Tools {
    fn icon(
        &self,
        id: &'static str,
        glyph: IconName,
        title: &'static str,
        disabled: bool,
        run: Run,
    ) -> impl IntoElement + use<> {
        let editor = self.editor.clone();
        div()
            .id(format!("{id}-hint"))
            .flex_none()
            .tooltip(move |w, cx| NorelTooltip::new(shortcut(title)).build(w, cx))
            .child(
                NorelButton::new(id)
                    .xsmall()
                    .ghost()
                    .icon(glyph)
                    .aria_label(shortcut(title))
                    .disabled(disabled)
                    .on_click(move |_, w, cx| invoke(&editor, run, w, cx)),
            )
    }

    fn menu(&self) -> NorelDropdownMenu {
        let f = &self.flags;
        let action = |name: &'static str, run: Run| {
            let editor = self.editor.clone();
            NorelMenuItem::action(name).on_click(move |w, cx| invoke(&editor, run, w, cx))
        };
        let lines = |name, keys, run| {
            action(name, run)
                .shortcut(shortcut(keys))
                .disabled(f.locked)
        };
        NorelDropdownMenu::new("editor-more")
            .anchor(Anchor::TopRight)
            .trigger(
                NorelButton::new("more")
                    .xsmall()
                    .ghost()
                    .icon(IconName::Ellipsis)
                    .aria_label("More editor actions"),
            )
            .items([
                action("Find and replace", |e, _, cx| e.find(true, cx))
                    .icon(IconName::Replace)
                    .shortcut(shortcut("Ctrl+H"))
                    .disabled(f.locked),
                NorelMenuItem::separator(),
                action("Toggle line comment", |e, w, cx| {
                    e.edit_lines(LineCommand::ToggleComment, w, cx);
                })
                .shortcut(shortcut("Ctrl+/"))
                .disabled(f.locked || !f.comment),
                lines("Duplicate lines", "Ctrl+D", |e, w, cx| {
                    e.edit_lines(LineCommand::Duplicate, w, cx);
                })
                .icon(IconName::Copy),
                lines("Delete lines", "Ctrl+Shift+K", |e, w, cx| {
                    e.edit_lines(LineCommand::Delete, w, cx);
                }),
                NorelMenuItem::separator(),
                action("Word wrap", |e, w, cx| e.set_soft_wrap(!e.wrap, w, cx))
                    .shortcut(shortcut("Alt+Z"))
                    .checked(f.wrap),
                action("Line numbers", |e, w, cx| {
                    e.set_line_numbers(!e.numbers, w, cx)
                })
                .checked(f.numbers),
                NorelMenuItem::separator(),
                action("Fold block", |e, _, cx| {
                    e.fold_at_cursor(true, cx);
                })
                .shortcut(shortcut("Ctrl+Shift+["))
                .disabled(!f.fold),
                action("Unfold block", |e, _, cx| {
                    e.fold_at_cursor(false, cx);
                })
                .shortcut(shortcut("Ctrl+Shift+]"))
                .disabled(!f.fold),
                action("Fold all", |e, _, cx| e.fold_all(cx)).disabled(!f.fold),
                action("Unfold all", |e, _, cx| e.unfold_all(cx)).disabled(!f.fold),
                NorelMenuItem::separator(),
                action("Zoom in", |e, _, cx| e.adjust_zoom(1, cx)).shortcut(shortcut("Ctrl++")),
                action("Zoom out", |e, _, cx| e.adjust_zoom(-1, cx)).shortcut(shortcut("Ctrl+-")),
                action("Actual size", |e, _, cx| e.set_zoom_percent(100, cx))
                    .shortcut(shortcut("Ctrl+0")),
            ])
    }
}

impl Render for Tools {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let st = active_design_preset(cx).style;
        let locked = self.flags.locked;
        let modified = self.flags.modified;
        let editor = self.editor.clone();
        let save = NorelButton::new("save")
            .xsmall()
            .stable_label(if modified { "Save" } else { "Saved" }, ["Save", "Saved"])
            .disabled(locked || !modified)
            .aria_label("Save document")
            .on_click(move |_, w, cx| invoke(&editor, |e, _, cx| e.request_save(cx), w, cx));
        h_flex()
            .flex_none()
            .gap(px(2.))
            .child(self.icon(
                "undo",
                IconName::Undo2,
                "Undo   Ctrl+Z",
                locked,
                |e, w, cx| e.undo(w, cx),
            ))
            .child(self.icon(
                "redo",
                IconName::Redo2,
                "Redo   Ctrl+Y",
                locked,
                |e, w, cx| e.redo(w, cx),
            ))
            .child(
                div()
                    .mx(px(st.spacing.xs))
                    .w(px(if st.border_style == BorderStyle::BoldInk {
                        2.
                    } else {
                        1.
                    }))
                    .h(px(14.))
                    .bg(rgba_to_hsla(if st.border_style == BorderStyle::BoldInk {
                        st.colors.outline
                    } else {
                        st.colors.outline_variant
                    })),
            )
            .child(self.icon(
                "find",
                IconName::Search,
                "Find   Ctrl+F",
                false,
                |e, _, cx| e.find(false, cx),
            ))
            .child(self.menu())
            .child(
                div()
                    .id("save-hint")
                    .ml(px(st.spacing.xs))
                    .tooltip(|w, cx| NorelTooltip::new(shortcut("Save   Ctrl+S")).build(w, cx))
                    .child(if modified {
                        save.primary()
                    } else {
                        save.ghost()
                    }),
            )
    }
}
