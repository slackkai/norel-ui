//! Independent retained documents in a single responsive editor frame with native file open/save
//! dialogs and external file drag-and-drop.

use std::path::PathBuf;

use gpui_kit::component::{IconName, h_flex, v_flex};
use gpui_kit::{
    AnyElement, AnyView, AppContext as _, Context, Entity, Focusable as _, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement as _, Render, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};
use norel_ui::{
    CodeEditorEvent, CodeLanguage, NorelButton, NorelButtonSize, NorelCodeEditor,
    NorelDropdownMenu, NorelFileDropZone, NorelMenuItem, NorelTabItem, NorelTabs, NorelTooltip,
    TabStyle, active_design_preset, rgba_to_hsla as hs,
};

use super::editor_lab_io::SAMPLES;

pub(super) struct Buffer {
    pub(super) id: SharedString,
    pub(super) name: SharedString,
    pub(super) path: Option<PathBuf>,
    pub(super) editor: Entity<NorelCodeEditor>,
    pub(super) tools: AnyView,
    pub(super) modified: bool,
    _events: Subscription,
}

pub(super) struct EditorLab {
    pub(super) active: usize,
    pub(super) buffers: Vec<Buffer>,
    compact: bool,
    next_id: usize,
}

impl EditorLab {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut lab = Self {
            active: 0,
            buffers: Vec::with_capacity(SAMPLES.len()),
            compact: false,
            next_id: 0,
        };
        for &(file, source) in SAMPLES {
            let buffer = lab.make_buffer(file.into(), None, source.into(), "In memory", w, cx);
            lab.buffers.push(buffer);
        }
        lab
    }

    pub(super) fn make_buffer(
        &mut self,
        name: SharedString,
        path: Option<PathBuf>,
        source: SharedString,
        status: impl Into<SharedString>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Buffer {
        let id: SharedString = format!("buf-{}", self.next_id).into();
        self.next_id += 1;
        let lang = CodeLanguage::detect(name.as_ref());
        let status = status.into();
        let editor = cx.new(|cx| {
            NorelCodeEditor::new(source, lang, w, cx)
                .framed(false)
                .status_label(status)
        });
        let tools = NorelCodeEditor::toolbar(&editor, cx);
        let editor_id = editor.entity_id();
        let events = cx.subscribe_in(&editor, w, move |this: &mut Self, editor, event, w, cx| {
            let Some(index) = this
                .buffers
                .iter()
                .position(|buf| buf.editor.entity_id() == editor_id)
            else {
                return;
            };
            match event {
                CodeEditorEvent::SaveRequested(snapshot) => {
                    this.handle_save_requested(index, editor, snapshot, w, cx);
                }
                CodeEditorEvent::Changed => {}
                _ => return,
            }
            let modified = editor.read(cx).modified();
            if this.buffers[index].modified != modified {
                this.buffers[index].modified = modified;
                cx.notify();
            }
        });
        Buffer {
            id,
            name,
            path,
            editor,
            tools,
            modified: false,
            _events: events,
        }
    }

    pub(super) fn active_editor(&self) -> Entity<NorelCodeEditor> {
        self.buffers[self.active].editor.clone()
    }

    pub(super) fn switch(&mut self, index: usize, w: &mut Window, cx: &mut Context<Self>) {
        self.active = index;
        w.focus(&self.buffers[index].editor.focus_handle(cx), cx);
        cx.notify();
    }

    fn tabs(&self, cx: &Context<Self>) -> AnyElement {
        let current = &self.buffers[self.active];
        let glyph = |i: usize| {
            if self.buffers[i].modified {
                IconName::Asterisk
            } else {
                IconName::FileText
            }
        };
        if self.compact {
            let items = self.buffers.iter().enumerate().map(|(i, buf)| {
                let weak = cx.weak_entity();
                NorelMenuItem::action(buf.name.clone())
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
                        .label(current.name.clone())
                        .icon(glyph(self.active))
                        .trailing_icon(IconName::ChevronDown),
                )
                .items(items)
                .into_any_element();
        }
        let tabs = self
            .buffers
            .iter()
            .enumerate()
            .map(|(i, buf)| NorelTabItem::new(buf.id.clone(), buf.name.clone()).icon(glyph(i)))
            .collect();
        NorelTabs::new("editor-buffers", tabs, current.id.clone())
            .tab_style(TabStyle::Underline)
            .size(NorelButtonSize::Medium)
            .flex_nowrap()
            .border_b_0()
            .on_select(cx.listener(|this, key: &SharedString, w, cx| {
                if let Some(index) = this.buffers.iter().position(|b| b.id == *key) {
                    this.switch(index, w, cx);
                }
            }))
            .into_any_element()
    }

    fn file_actions(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        h_flex()
            .items_center()
            .gap(px(2.))
            .child(
                div()
                    .id("editor-open-tip")
                    .tooltip(|w, cx| {
                        NorelTooltip::new("Open local file (or drop onto editor)").build(w, cx)
                    })
                    .child(
                        NorelButton::new("editor-open-file")
                            .ghost()
                            .xsmall()
                            .icon(IconName::FolderOpen)
                            .aria_label("Open file")
                            .on_click(cx.listener(|this, _, w, cx| this.prompt_open_file(w, cx))),
                    ),
            )
            .child(
                div()
                    .id("editor-save-tip")
                    .tooltip(|w, cx| NorelTooltip::new("Save file as...").build(w, cx))
                    .child(
                        NorelButton::new("editor-save-as")
                            .ghost()
                            .xsmall()
                            .icon(IconName::HardDrive)
                            .aria_label("Save file as")
                            .on_click(cx.listener(|this, _, w, cx| this.prompt_save_as(w, cx))),
                    ),
            )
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

    fn measure_breakpoint(&self, threshold: f32, cx: &Context<Self>) -> impl IntoElement + use<> {
        let current = self.compact;
        let weak = cx.weak_entity();
        canvas(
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
        .size_full()
    }
}

impl Render for EditorLab {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let st = active_design_preset(cx).style;
        let c = &st.colors;
        let buffer = &self.buffers[self.active];
        let threshold = (st.typography.body_px * 53.).max(680.);
        let drop_weak = cx.weak_entity();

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
            .child(self.measure_breakpoint(threshold, cx))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .overflow_hidden()
                    .child(self.tabs(cx)),
            )
            .child(self.file_actions(cx))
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
        div().size_full().p(px(st.spacing.sm)).child(
            NorelFileDropZone::new("editor-lab-drop")
                .size_full()
                .on_drop_paths(move |paths, w, cx| {
                    let _ = drop_weak.update(cx, |this, cx| {
                        this.open_files_from_disk(paths, w, cx);
                    });
                })
                .child(frame),
        )
    }
}
