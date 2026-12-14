#![forbid(unsafe_code)]

//! Example C: Professional Multi-Panel Workbench.
//!
//! Validates side navigation (`NorelNavRail`), dockable multi-tab panels (`NorelWorkspace` +
//! `NorelPanel` + `NorelDockSkin`), multi-document `NorelCodeEditor`, typed `FormState` property
//! inspector and settings page, `CommandHub` + scoped shortcuts + live conflict inspection +
//! `NorelCommandPalette`, native file dialogs & drag-drop, workspace layout persistence/restore,
//! live locale/preset switching, and unified unsaved window-close protection.

#[path = "pro_workbench/dock.rs"]
mod dock;
#[path = "pro_workbench/panels.rs"]
mod panels;
#[path = "pro_workbench/state.rs"]
mod state;

use std::path::Path;

use dock::setup_workbench_dock;
use norel_ui::gpui_kit::component::{IconName, h_flex, v_flex};
use norel_ui::gpui_kit::{
    AppContext as _, Context, Entity, FocusHandle, Focusable, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, Subscription, Window, div, px,
};
use norel_ui::norel_design::keymap::{CommandId, CommandRegistry};
use norel_ui::norel_design::pane::ToastLevel;
use norel_ui::norel_design::preset::PresetId;
use norel_ui::norel_design::spec::ThemeMode;
use norel_ui::upstream::{DockArea, DockPlacement};
use norel_ui::{
    CodeEditorEvent, CodeLanguage, CommandHub, FormState, NorelApp, NorelBadge, NorelBadgeSize,
    NorelBadgeVariant, NorelButton, NorelCodeEditor, NorelDockFrame, NorelDockHandle,
    NorelFileDialog, NorelLocaleStrings, NorelNavItem, NorelNavRail, NorelRoot, NorelStatusBar,
    NorelTitlebar, NorelWorkspace, OpenCommandPalette, SystemThemePolicy, active_design_preset,
    bind_standard_norel_keys, confirm_window_close_if_dirty, force_close_window,
    install_window_close_guard, set_ui_locale, switch_design_preset, ui_locale,
};
use panels::{
    build_inspector_form, build_settings_form, render_settings_page, render_shortcuts_page,
};
use state::{
    DocMeta, WorkbenchLayoutStore, WorkbenchSection, WorkbenchSettings, sample_documents,
    workbench_command_descriptors,
};

pub(crate) struct OpenDocument {
    pub(crate) meta: DocMeta,
    pub(crate) editor: Entity<NorelCodeEditor>,
}

pub(crate) struct ProWorkbenchApp {
    focus: FocusHandle,
    section: WorkbenchSection,
    dock_area: Entity<DockArea>,
    _dock_handle: NorelDockHandle,
    workspace: Option<NorelWorkspace>,
    layout_store: WorkbenchLayoutStore,
    pub(crate) docs: Vec<OpenDocument>,
    pub(crate) active_doc: usize,
    pub(crate) inspector_form: Entity<FormState<DocMeta>>,
    pub(crate) settings_form: Entity<FormState<WorkbenchSettings>>,
    pub(crate) command_hub: CommandHub,
    pub(crate) activity_log: Vec<String>,
    _subs: Vec<Subscription>,
}

impl Focusable for ProWorkbenchApp {
    fn focus_handle(&self, _: &norel_ui::gpui_kit::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl ProWorkbenchApp {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(w, cx);

        let mut subs = Vec::new();
        let mut docs = Vec::new();
        for (meta, body) in sample_documents() {
            let (lang, wrap, nums, zoom) = (
                meta.language,
                meta.soft_wrap,
                meta.line_numbers,
                meta.zoom_percent as u16,
            );
            let label = meta.path_hint.clone();
            let editor = cx.new(|cx| {
                let mut ed = NorelCodeEditor::new(body, lang, w, cx)
                    .framed(false)
                    .status_label(label);
                ed.set_soft_wrap(wrap, w, cx);
                ed.set_line_numbers(nums, w, cx);
                ed.set_zoom_percent(zoom, cx);
                ed
            });
            subs.push(
                cx.subscribe_in(&editor, w, |this, _, ev: &CodeEditorEvent, w, cx| {
                    if matches!(ev, CodeEditorEvent::SaveRequested(_)) {
                        this.save_active_doc(w, cx);
                    }
                    cx.notify();
                }),
            );
            docs.push(OpenDocument { meta, editor });
        }

        let inspector_form = build_inspector_form(docs[0].meta.clone(), w, cx);
        let settings_form = build_settings_form(WorkbenchSettings::default(), w, cx);
        subs.push(cx.observe(&inspector_form, |_, _, cx| cx.notify()));
        subs.push(cx.observe(&settings_form, |_, _, cx| cx.notify()));

        let (dock_area, dock_handle, workspace) = setup_workbench_dock(&docs, w, cx);
        let layout_store = WorkbenchLayoutStore::default_app_store();
        let mut activity_log =
            vec!["Workbench initialized with 3 buffers and 4 dock panels.".into()];
        if let (Some(ws), Ok(Some(saved))) = (&workspace, layout_store.load())
            && ws.restore(&saved, w, cx).is_ok()
        {
            activity_log.push("Restored persisted workspace dock snapshot.".into());
        }

        let mut command_hub = CommandHub::new();
        for desc in workbench_command_descriptors() {
            let id = desc.id.clone();
            let weak = cx.weak_entity();
            command_hub.register(desc, move |w, cx| {
                let _ = weak.update(cx, |app, cx| app.execute_command_action(&id, w, cx));
            });
        }

        let weak_close = cx.weak_entity();
        install_window_close_guard(w, cx, move |w, cx| {
            let dirty = weak_close
                .read_with(cx, |a, cx| a.has_any_unsaved(cx))
                .unwrap_or(false);
            let mut opts = NorelLocaleStrings::current().unsaved_dialog_options();
            opts.save_label = "Save All & Close".into();
            let weak_save = weak_close.clone();
            confirm_window_close_if_dirty(
                dirty,
                opts,
                move |w, cx| {
                    let _ = weak_save.update(cx, |a, cx| a.save_all_and_close(w, cx));
                },
                |_, _| {},
                w,
                cx,
            )
        });

        Self {
            focus,
            section: WorkbenchSection::Workspace,
            dock_area,
            _dock_handle: dock_handle,
            workspace,
            layout_store,
            docs,
            active_doc: 0,
            inspector_form,
            settings_form,
            command_hub,
            activity_log,
            _subs: subs,
        }
    }

    pub(crate) fn has_any_unsaved(&self, cx: &norel_ui::gpui_kit::App) -> bool {
        self.docs.iter().any(|d| d.editor.read(cx).modified())
            || self.inspector_form.read(cx).is_dirty()
            || self.settings_form.read(cx).is_dirty()
    }

    fn log(&mut self, msg: impl Into<String>) {
        self.activity_log.push(msg.into());
        if self.activity_log.len() > 120 {
            let _ = self.activity_log.remove(0);
        }
    }

    pub(crate) fn select_doc(&mut self, ix: usize, w: &mut Window, cx: &mut Context<Self>) {
        if ix >= self.docs.len() {
            return;
        }
        self.active_doc = ix;
        let meta = self.docs[ix].meta.clone();
        if let Some(ws) = &self.workspace {
            let _ = ws.show(&meta.key, DockPlacement::Center, w, cx);
        }
        self.inspector_form
            .update(cx, |f, cx| f.reset_to(meta.clone(), w, cx));
        self.log(format!("Activated document {}", meta.title));
        cx.notify();
    }

    pub(crate) fn apply_inspector(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(doc) = self.docs.get_mut(self.active_doc) else {
            return;
        };
        if !self.inspector_form.read(cx).is_valid() {
            NorelRoot::push_toast(
                ToastLevel::Warning,
                "Invalid metadata",
                "Check required fields.",
                w,
                cx,
            );
            return;
        }
        let meta = self.inspector_form.read(cx).draft().clone();
        doc.meta = meta.clone();
        doc.editor.update(cx, |ed, cx| {
            ed.set_language(meta.language, cx);
            ed.set_soft_wrap(meta.soft_wrap, w, cx);
            ed.set_line_numbers(meta.line_numbers, w, cx);
            ed.set_zoom_percent(meta.zoom_percent as u16, cx);
        });
        self.inspector_form
            .update(cx, |f, cx| f.reset_to(meta.clone(), w, cx));
        self.log(format!("Updated metadata for {}", meta.title));
        cx.notify();
    }

    pub(crate) fn apply_settings(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let s = self.settings_form.read(cx).draft().clone();
        let mode = if s.dark_mode {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        switch_design_preset(s.preset, mode, Some(w), cx);
        set_ui_locale(&s.locale);
        for doc in &self.docs {
            doc.editor.update(cx, |ed, cx| {
                ed.set_zoom_percent(s.default_zoom_pct as u16, cx);
            });
        }
        self.settings_form.update(cx, |f, cx| f.reset_to(s, w, cx));
        self.log("Applied workbench settings.");
        NorelRoot::push_toast(
            ToastLevel::Success,
            "Settings applied",
            "Theme and locale updated.",
            w,
            cx,
        );
        cx.notify();
    }

    pub(crate) fn save_active_doc(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(doc) = self.docs.get(self.active_doc) else {
            return;
        };
        let title = doc.meta.title.clone();
        let snap = doc.editor.read(cx).snapshot(cx);
        doc.editor.update(cx, |ed, cx| ed.mark_saved(snap, cx));
        self.log(format!("Saved buffer {title}"));
        NorelRoot::push_toast(ToastLevel::Success, "Buffer saved", title, w, cx);
        cx.notify();
    }

    fn save_all_and_close(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        for doc in &self.docs {
            let snap = doc.editor.read(cx).snapshot(cx);
            doc.editor.update(cx, |ed, cx| ed.mark_saved(snap, cx));
        }
        let meta = self.inspector_form.read(cx).draft().clone();
        self.inspector_form
            .update(cx, |f, cx| f.reset_to(meta, w, cx));
        let set = self.settings_form.read(cx).draft().clone();
        self.settings_form
            .update(cx, |f, cx| f.reset_to(set, w, cx));
        if let Some(ws) = &self.workspace {
            let _ = self.layout_store.save(&ws.snapshot(cx));
        }
        force_close_window(w, cx);
    }

    pub(crate) fn open_file_dialog(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let rx = NorelFileDialog::open_file_filtered(
            Some("Open Source File"),
            ["rs", "json", "md", "toml", "txt", "py", "ts", "js"],
            cx,
        );
        cx.spawn_in(w, async move |this, cx| {
            if let Ok(Some(path)) = rx.await {
                let _ = this.update_in(cx, |app, w, cx| app.load_file_path(&path, w, cx));
            }
        })
        .detach();
    }

    pub(crate) fn load_file_path(&mut self, path: &Path, w: &mut Window, cx: &mut Context<Self>) {
        let Ok(text) = std::fs::read_to_string(path) else {
            NorelRoot::push_toast(
                ToastLevel::Error,
                "Open failed",
                path.display().to_string(),
                w,
                cx,
            );
            return;
        };
        let lang = CodeLanguage::detect(&path.to_string_lossy());
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "untitled".into());
        if let Some(doc) = self.docs.get_mut(self.active_doc) {
            doc.meta.title = name.clone();
            doc.meta.path_hint = path.display().to_string();
            doc.meta.language = lang;
            doc.editor.update(cx, |ed, cx| ed.load(text, lang, w, cx));
            let meta = doc.meta.clone();
            self.inspector_form
                .update(cx, |f, cx| f.reset_to(meta, w, cx));
            self.log(format!("Loaded local file {}", path.display()));
            NorelRoot::push_toast(ToastLevel::Success, "File loaded", name, w, cx);
            cx.notify();
        }
    }

    pub(crate) fn open_command_palette(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let weak = cx.weak_entity();
        self.command_hub.open_palette(
            NorelLocaleStrings::current().palette_placeholder,
            move |cmd_id, w, cx| {
                let id = cmd_id.clone();
                let _ = weak.update(cx, |a, cx| a.run_command(&id, w, cx));
            },
            w,
            cx,
        );
    }

    pub(crate) fn run_command(&mut self, id: &CommandId, w: &mut Window, cx: &mut Context<Self>) {
        let _ = self.command_hub.execute(id, w, cx);
    }

    fn execute_command_action(&mut self, id: &CommandId, w: &mut Window, cx: &mut Context<Self>) {
        match id.as_str() {
            "wb.palette" => self.open_command_palette(w, cx),
            "wb.save_active" => self.save_active_doc(w, cx),
            "wb.open_file" => self.open_file_dialog(w, cx),
            "wb.save_layout" => {
                if let Some(ws) = &self.workspace {
                    let ok = self.layout_store.save(&ws.snapshot(cx)).is_ok();
                    self.log(if ok {
                        "Saved layout snapshot."
                    } else {
                        "Layout save failed."
                    });
                    NorelRoot::push_toast(
                        ToastLevel::Success,
                        "Layout saved",
                        "Dock state persisted.",
                        w,
                        cx,
                    );
                }
            }
            "wb.restore_layout" => {
                if let (Some(ws), Ok(Some(snap))) = (&self.workspace, self.layout_store.load())
                    && ws.restore(&snap, w, cx).is_ok()
                {
                    self.log("Restored saved workspace layout.");
                }
            }
            "wb.reset_layout" => {
                if let Some(ws) = &self.workspace {
                    let _ = ws.reset(w, cx);
                    self.log("Reset workspace layout to defaults.");
                }
            }
            "wb.toggle_theme" => {
                let cur = active_design_preset(cx);
                let next = if cur.style.mode.is_dark() {
                    ThemeMode::Light
                } else {
                    ThemeMode::Dark
                };
                switch_design_preset(cur.id, next, Some(w), cx);
                self.log(format!("Switched color mode to {next:?}."));
            }
            "wb.cycle_preset" => {
                let cur = active_design_preset(cx);
                let idx = PresetId::ALL.iter().position(|p| *p == cur.id).unwrap_or(0);
                let next = PresetId::ALL[(idx + 1) % PresetId::ALL.len()];
                switch_design_preset(next, cur.style.mode, Some(w), cx);
                self.log(format!("Switched preset to {}.", next.label()));
            }
            "wb.toggle_locale" => {
                let next = if ui_locale().starts_with("zh") {
                    "en"
                } else {
                    "zh-CN"
                };
                set_ui_locale(next);
                self.log(format!("Switched UI locale to {next}."));
            }
            _ => {}
        }
        cx.notify();
    }
}

impl Render for ProWorkbenchApp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dirty = self.has_any_unsaved(cx);
        let nav = NorelNavRail::new(
            "wb-nav",
            vec![
                NorelNavItem::new("workspace", "Workspace", IconName::LayoutDashboard),
                NorelNavItem::new("settings", "Settings", IconName::Settings),
                NorelNavItem::new("shortcuts", "Shortcuts", IconName::SquareTerminal),
            ],
            self.section.id(),
        )
        .on_select(cx.listener(|a, id: &SharedString, _, cx| {
            a.section = WorkbenchSection::from_id(id.as_ref());
            cx.notify();
        }));

        let body = match self.section {
            WorkbenchSection::Workspace => NorelDockFrame::new(&self.dock_area).into_any_element(),
            WorkbenchSection::Settings => render_settings_page(self, cx).into_any_element(),
            WorkbenchSection::Shortcuts => render_shortcuts_page(self, cx).into_any_element(),
        };

        let trailing = h_flex()
            .items_center()
            .gap(px(6.0))
            .child(if dirty {
                NorelBadge::new("Unsaved")
                    .size(NorelBadgeSize::Small)
                    .variant(NorelBadgeVariant::Warning)
            } else {
                NorelBadge::new("Clean")
                    .size(NorelBadgeSize::Small)
                    .variant(NorelBadgeVariant::Success)
            })
            .child(
                NorelButton::new("wb-cmd-palette-hdr")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Search)
                    .label("Commands (Ctrl+K)")
                    .on_click(cx.listener(|a, _, w, cx| a.open_command_palette(w, cx))),
            );

        let preset_name = active_design_preset(cx).display_name().to_string();
        let status = NorelStatusBar::new()
            .leading(format!(
                "{} · {} · locale: {}",
                preset_name,
                self.docs[self.active_doc].meta.title,
                ui_locale()
            ))
            .trailing(format!("{} conflicts", self.command_hub.conflicts().len()));

        v_flex()
            .key_context("Workbench")
            .track_focus(&self.focus)
            .on_action(cx.listener(|a, _: &OpenCommandPalette, w, cx| {
                a.open_command_palette(w, cx);
            }))
            .size_full()
            .child(NorelTitlebar::new("Norel Pro Workbench").trailing(trailing))
            .child(
                h_flex()
                    .flex_1()
                    .min_h(px(0.0))
                    .child(nav)
                    .child(div().flex_1().min_w(px(0.0)).h_full().child(body)),
            )
            .child(status)
    }
}

fn main() {
    NorelApp::new("Norel Pro Workbench")
        .preset(PresetId::Precision)
        .persist_window_state("NorelProWorkbenchExample")
        .follow_system_theme(SystemThemePolicy::Manual)
        .on_setup(|cx| {
            let _ = bind_standard_norel_keys(&CommandRegistry::with_standard_commands(), cx);
        })
        .run(ProWorkbenchApp::new);
}
