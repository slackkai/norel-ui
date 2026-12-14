use norel_ui::gpui_kit::component::{Icon, IconName, Sizable as _, h_flex, v_flex};
use norel_ui::gpui_kit::{
    App, AppContext as _, Context, Entity, FontWeight, IntoElement, ParentElement as _,
    SharedString, Styled as _, Window, div, px,
};
use norel_ui::norel_design::preset::PresetId;
use norel_ui::{
    CodeLanguage, FormControl, FormSelectOption, FormState, NorelBadge, NorelBadgeSize,
    NorelBadgeVariant, NorelButton, NorelCallout, NorelCalloutTone, NorelDirtyBar,
    NorelFileDropZone, NorelKbd, NorelListRow, NorelSmoothScroll, NorelSurface, ValidationMode,
    active_design_preset, norel_mono_font, rgba_to_hsla,
};

use super::ProWorkbenchApp;
use super::state::{DocMeta, WorkbenchSettings};

pub(super) fn build_inspector_form(
    initial: DocMeta,
    w: &mut Window,
    cx: &mut Context<ProWorkbenchApp>,
) -> Entity<FormState<DocMeta>> {
    cx.new(|cx| {
        let langs = vec![
            FormSelectOption::new(CodeLanguage::Rust, "Rust"),
            FormSelectOption::new(CodeLanguage::Json, "JSON"),
            FormSelectOption::new(CodeLanguage::Python, "Python"),
            FormSelectOption::new(CodeLanguage::TypeScript, "TypeScript"),
            FormSelectOption::new(CodeLanguage::PlainText, "Plain Text"),
        ];
        FormState::new(initial)
            .with_form_validate()
            .with_validation_mode(ValidationMode::OnChange)
            .bind_text("title", |m| &m.title, |m, v| m.title = v, w, cx)
            .bind_text("author", |m| &m.author, |m, v| m.author = v, w, cx)
            .bind_select(
                "language",
                langs,
                |m| m.language,
                |m, v| m.language = v,
                w,
                cx,
            )
            .bind_slider(
                "zoom_percent",
                (75.0..=200.0, 5.0),
                |m| m.zoom_percent,
                |m, v| m.zoom_percent = v,
                w,
                cx,
            )
    })
}

pub(super) fn build_settings_form(
    initial: WorkbenchSettings,
    w: &mut Window,
    cx: &mut Context<ProWorkbenchApp>,
) -> Entity<FormState<WorkbenchSettings>> {
    cx.new(|cx| {
        let presets: Vec<_> = PresetId::ALL
            .into_iter()
            .map(|p| FormSelectOption::new(p, p.label()))
            .collect();
        let locales = vec![
            FormSelectOption::new("en".to_string(), "English (en)"),
            FormSelectOption::new("zh-CN".to_string(), "简体中文 (zh-CN)"),
        ];
        FormState::new(initial)
            .with_form_validate()
            .with_validation_mode(ValidationMode::OnChange)
            .bind_select("preset", presets, |s| s.preset, |s, v| s.preset = v, w, cx)
            .bind_select(
                "locale",
                locales,
                |s| s.locale.clone(),
                |s, v| s.locale = v,
                w,
                cx,
            )
            .bind_slider(
                "default_zoom_pct",
                (75.0..=200.0, 5.0),
                |s| s.default_zoom_pct,
                |s, v| s.default_zoom_pct = v,
                w,
                cx,
            )
    })
}

pub(super) fn render_explorer_panel(
    app: &Entity<ProWorkbenchApp>,
    cx: &App,
) -> impl IntoElement + use<> {
    let state = app.read(cx);
    let active_ix = state.active_doc;
    let weak_sel = app.downgrade();
    let weak_open = app.downgrade();
    let weak_drop = app.downgrade();

    let rows: Vec<_> = state
        .docs
        .iter()
        .enumerate()
        .map(|(ix, doc)| {
            let dirty = doc.editor.read(cx).modified();
            let weak_row = weak_sel.clone();
            let mut row = NorelListRow::new(
                ("wb-doc", ix),
                SharedString::from(if dirty {
                    format!("● {}", doc.meta.title)
                } else {
                    doc.meta.title.clone()
                }),
            )
            .subtitle(doc.meta.path_hint.clone())
            .active(ix == active_ix)
            .on_click(move |_, w, cx| {
                let _ = weak_row.update(cx, |a, cx| a.select_doc(ix, w, cx));
            });
            if dirty {
                row = row.trailing(
                    NorelBadge::new("Modified")
                        .size(NorelBadgeSize::Small)
                        .variant(NorelBadgeVariant::Warning),
                );
            }
            row
        })
        .collect();

    let drop_zone = NorelFileDropZone::new("wb-file-drop")
        .extensions(["rs", "json", "md", "toml", "txt", "py", "ts", "js"])
        .on_drop_paths(move |paths, w, cx| {
            if let Some(first) = paths.first().cloned() {
                let _ = weak_drop.update(cx, |a, cx| a.load_file_path(&first, w, cx));
            }
        })
        .child(
            NorelSurface::panel()
                .w_full()
                .p(px(10.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child("Drop source files here"),
                )
                .child(
                    NorelButton::new("wb-open-file-btn")
                        .outline()
                        .xsmall()
                        .icon(IconName::FolderOpen)
                        .label("Open File...")
                        .on_click(move |_, w, cx| {
                            let _ = weak_open.update(cx, |a, cx| a.open_file_dialog(w, cx));
                        }),
                ),
        );

    v_flex()
        .size_full()
        .gap(px(8.0))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child("Open Documents"),
        )
        .child(v_flex().flex_1().min_h(px(0.0)).gap(px(4.0)).children(rows))
        .child(drop_zone)
}

pub(super) fn render_inspector_panel(
    app: &Entity<ProWorkbenchApp>,
    cx: &App,
) -> impl IntoElement + use<> {
    let state = app.read(cx);
    let form = state.inspector_form.read(cx);
    let zoom_txt = SharedString::from(format!("{:.0}%", form.draft().zoom_percent));
    let weak_save = app.downgrade();
    let dirty_bar = NorelDirtyBar::from_form(
        "wb-inspector-dirty",
        &state.inspector_form,
        move |_, w, cx| {
            let _ = weak_save.update(cx, |a, cx| a.apply_inspector(w, cx));
        },
        cx,
    )
    .save_label("Apply");

    v_flex()
        .size_full()
        .child(
            NorelSmoothScroll::new("wb-inspector-scroll")
                .flex_1()
                .min_h(px(0.0))
                .child(
                    v_flex()
                        .w_full()
                        .gap(px(10.0))
                        .p(px(4.0))
                        .child(form.text_field_with("title", "Document Title", true, None))
                        .child(form.text_field_with("author", "Owner / Author", true, None))
                        .child(form.select_field::<CodeLanguage>(
                            "language",
                            "Syntax Mode",
                            "Select language",
                            false,
                            true,
                        ))
                        .child(form.slider_field("zoom_percent", "Editor Zoom", Some(zoom_txt), cx))
                        .child(FormControl::switch(
                            &state.inspector_form,
                            "soft_wrap",
                            "Soft Word Wrap",
                            |m| m.soft_wrap,
                            |m, on| m.soft_wrap = on,
                            cx,
                        ))
                        .child(FormControl::switch(
                            &state.inspector_form,
                            "line_numbers",
                            "Show Line Numbers",
                            |m| m.line_numbers,
                            |m, on| m.line_numbers = on,
                            cx,
                        )),
                ),
        )
        .child(dirty_bar)
}

pub(super) fn render_output_panel(
    app: &Entity<ProWorkbenchApp>,
    cx: &App,
) -> impl IntoElement + use<> {
    let state = app.read(cx);
    let mono = norel_mono_font(cx);
    let st = active_design_preset(cx).style;
    let rows = state.activity_log.iter().rev().take(24).map(|line| {
        div()
            .font_family(mono.clone())
            .text_size(px(st.typography.caption_px))
            .text_color(rgba_to_hsla(st.colors.on_surface_muted))
            .child(line.clone())
    });
    NorelSmoothScroll::new("wb-output-scroll")
        .size_full()
        .child(v_flex().w_full().gap(px(4.0)).children(rows))
}

pub(super) fn render_settings_page(
    app: &ProWorkbenchApp,
    cx: &Context<ProWorkbenchApp>,
) -> impl IntoElement + use<> {
    let form = app.settings_form.read(cx);
    let zoom_txt = SharedString::from(format!("{:.0}%", form.draft().default_zoom_pct));
    let dirty_bar = NorelDirtyBar::from_form(
        "wb-settings-dirty",
        &app.settings_form,
        cx.listener(|a, _, w, cx| a.apply_settings(w, cx)),
        cx,
    )
    .save_label("Apply Settings");

    v_flex()
        .size_full()
        .child(
            NorelSmoothScroll::new("wb-settings-scroll")
                .flex_1()
                .min_h(px(0.0))
                .child(
                    div().w_full().max_w(px(620.0)).mx_auto().p(px(20.0)).child(
                        NorelSurface::panel()
                            .w_full()
                            .p(px(18.0))
                            .flex()
                            .flex_col()
                            .gap(px(14.0))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Workbench Preferences"),
                            )
                            .child(form.select_field::<PresetId>(
                                "preset",
                                "Design Language Preset",
                                "Choose preset",
                                false,
                                true,
                            ))
                            .child(form.select_field::<String>(
                                "locale",
                                "Interface Language",
                                "Choose language",
                                false,
                                true,
                            ))
                            .child(FormControl::switch(
                                &app.settings_form,
                                "dark_mode",
                                "Dark Color Scheme",
                                |s| s.dark_mode,
                                |s, on| s.dark_mode = on,
                                cx,
                            ))
                            .child(FormControl::switch(
                                &app.settings_form,
                                "auto_restore_layout",
                                "Restore Saved Workspace Layout on Startup",
                                |s| s.auto_restore_layout,
                                |s, on| s.auto_restore_layout = on,
                                cx,
                            ))
                            .child(form.slider_field(
                                "default_zoom_pct",
                                "Default Editor Zoom",
                                Some(zoom_txt),
                                cx,
                            )),
                    ),
                ),
        )
        .child(dirty_bar)
}

pub(super) fn render_shortcuts_page(
    app: &ProWorkbenchApp,
    cx: &Context<ProWorkbenchApp>,
) -> impl IntoElement + use<> {
    let st = active_design_preset(cx).style;
    let conflicts = app.command_hub.conflicts();
    let conflict_banner = if conflicts.is_empty() {
        NorelCallout::new(
            "Zero shortcut conflicts detected",
            "All registered scoped shortcuts in CommandHub resolve unambiguously.",
        )
        .tone(NorelCalloutTone::Success)
    } else {
        NorelCallout::new(
            format!("{} shortcut conflict(s) detected", conflicts.len()),
            "Inspect overlapping chords and scopes below.",
        )
        .tone(NorelCalloutTone::Warning)
    };

    let rows: Vec<_> = app
        .command_hub
        .registry()
        .all()
        .into_iter()
        .map(|cmd| {
            render_shortcut_row(
                cmd,
                st.typography.caption_px,
                rgba_to_hsla(st.colors.on_surface_muted),
                cx,
            )
        })
        .collect();

    NorelSmoothScroll::new("wb-shortcuts-scroll")
        .size_full()
        .child(
            v_flex()
                .w_full()
                .max_w(px(740.0))
                .mx_auto()
                .p(px(20.0))
                .gap(px(12.0))
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .child(
                            h_flex()
                                .items_center()
                                .gap(px(6.0))
                                .child(Icon::new(IconName::SquareTerminal).small())
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child("Commands, Scopes & Shortcuts"),
                                ),
                        )
                        .child(
                            NorelButton::new("wb-open-palette-btn")
                                .primary()
                                .small()
                                .label("Open Command Palette")
                                .on_click(cx.listener(|a, _, w: &mut Window, cx| {
                                    a.open_command_palette(w, cx);
                                })),
                        ),
                )
                .child(conflict_banner)
                .child(
                    NorelSurface::panel()
                        .w_full()
                        .p(px(14.0))
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .children(rows),
                ),
        )
}

fn render_shortcut_row(
    cmd: &norel_ui::norel_design::keymap::CommandDescriptor,
    caption_px: f32,
    muted: norel_ui::gpui_kit::Hsla,
    cx: &Context<ProWorkbenchApp>,
) -> impl IntoElement + use<> {
    let cmd_id = cmd.id.clone();
    let scope_txt = cmd.when.clone().unwrap_or_else(|| "Global".into());
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .py(px(6.0))
        .child(
            v_flex()
                .flex_1()
                .min_w(px(0.0))
                .gap(px(2.0))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(cmd.title.clone()),
                )
                .child(
                    div()
                        .text_size(px(caption_px))
                        .text_color(muted)
                        .child(format!("{} · scope: {}", cmd.description, scope_txt)),
                ),
        )
        .child(
            h_flex()
                .items_center()
                .gap(px(8.0))
                .child(cmd.shortcut.map_or_else(
                    || div().into_any_element(),
                    |ch| NorelKbd::chord(ch).compact(true).into_any_element(),
                ))
                .child(
                    NorelButton::new(SharedString::from(format!("run-{}", cmd.id.as_str())))
                        .ghost()
                        .xsmall()
                        .icon(IconName::Play)
                        .label("Run")
                        .on_click(cx.listener(move |a, _, w, cx| {
                            a.run_command(&cmd_id, w, cx);
                        })),
                ),
        )
}
