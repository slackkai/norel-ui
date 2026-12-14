#![forbid(unsafe_code)]

//! CI compile verification for the canonical recipes published in `docs/agent/norel-ui-skill.md`
//! and `AGENTS.md`, preventing documentation API drift.

use std::time::Duration;

use norel_ui::gpui_kit::component::v_flex;
use norel_ui::gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Window, px,
};
use norel_ui::norel_design::keymap::{CommandDescriptor, KeyChord};
use norel_ui::norel_design::{DesignContract, SurfaceLevel};
use norel_ui::{
    CommandHub, FieldErrors, FormControl, FormState, FormValidate, NorelApp, NorelDirtyBar,
    NorelLocaleStrings, NorelSurface, NorelTitlebar, NorelWindowSpec, PageSlice,
    PagedResourceState, RecordCoordinator, ResourceState, TextFieldOpts, ValidationMode,
    active_surface_bg, confirm_window_close_if_dirty, detect_host_capabilities,
    install_window_close_guard, require_non_empty, rgba_to_hsla,
};

#[derive(Clone, Debug, PartialEq)]
struct RecipeRecord {
    id: u64,
    name: String,
    enabled: bool,
}

impl FormValidate for RecipeRecord {
    fn validate(&self) -> FieldErrors {
        let mut errs = FieldErrors::new();
        require_non_empty(&mut errs, "name", &self.name, "Name is required");
        errs
    }
}

#[allow(dead_code)]
fn compile_check_minimal_app_boot(toml_src: &str) -> Result<(), Box<dyn std::error::Error>> {
    struct AppView;
    impl Render for AppView {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let bg = rgba_to_hsla(active_surface_bg(SurfaceLevel::Canvas, cx));
            v_flex()
                .size_full()
                .bg(bg)
                .child(NorelTitlebar::new("Atelier Notes"))
                .child(NorelSurface::panel().m(px(16.0)).p(px(16.0)).child("Ready"))
        }
    }
    let contract = DesignContract::from_toml(toml_src)?;
    let caps = detect_host_capabilities();
    let report = contract.validate(caps);
    if !report.passed() {
        return Err(format!("norel.toml failed: {}", report.badge()).into());
    }
    let _launcher = NorelApp::new(contract.project.name.clone())
        .custom_preset(contract.to_preset(caps))
        .persist_window_state(contract.project.name.clone());
    Ok(())
}

#[allow(dead_code)]
fn compile_check_form_and_workflow(window: &mut Window, cx: &mut App) {
    let (mut _coord, init) = RecordCoordinator::new(
        vec![RecipeRecord {
            id: 1,
            name: "Alpha".into(),
            enabled: true,
        }],
        |r| r.id,
        || RecipeRecord {
            id: 0,
            name: String::new(),
            enabled: false,
        },
    );
    let form: Entity<FormState<RecipeRecord>> = cx.new(|cx| {
        FormState::new(init)
            .with_form_validate()
            .with_validation_mode(ValidationMode::OnChange)
            .bind_text_with(
                "name",
                TextFieldOpts::new().cleanable(true),
                |r| &r.name,
                |r, v| r.name = v,
                window,
                cx,
            )
    });
    let _field = form.read(cx).text_field_with("name", "Name", true, None);
    let _sw = FormControl::switch(
        &form,
        "enabled",
        "Enabled",
        |r| r.enabled,
        |r, on| r.enabled = on,
        cx,
    );
    let _bar = NorelDirtyBar::from_form("recipe-bar", &form, |_, _, _| {}, cx)
        .with_locale(&NorelLocaleStrings::current());
}

#[allow(dead_code)]
fn compile_check_async_resources_and_desktop(window: &mut Window, cx: &mut App) {
    let res: Entity<ResourceState<Vec<String>, String>> = cx.new(|_| ResourceState::new());
    res.update(cx, |r, cx| {
        r.fetch_debounced(Duration::from_millis(120), true, cx, || async {
            Ok(vec!["ok".into()])
        });
    });
    let paged: Entity<PagedResourceState<String, usize, String>> =
        cx.new(|_| PagedResourceState::new());
    paged.update(cx, |p, cx| {
        p.reload(false, cx, async {
            Ok(PageSlice::new(vec!["row".into()], Some(1)))
        });
    });

    let mut hub = CommandHub::new();
    hub.register(
        CommandDescriptor::new("app.save", "Save", "File")
            .with_shortcut(KeyChord::primary('s'))
            .with_when("Editor"),
        |_, _| {},
    );
    let _conflicts = hub.conflicts();
    let _spec = NorelWindowSpec::new("Secondary").window_size(px(640.0), px(480.0));
    install_window_close_guard(window, cx, |w, cx| {
        confirm_window_close_if_dirty(
            false,
            NorelLocaleStrings::current().unsaved_dialog_options(),
            |_, _| {},
            |_, _| {},
            w,
            cx,
        )
    });
}

#[test]
fn doc_skill_recipes_compile_and_reference_contract_validates() {
    let raw = include_str!("../../../docs/examples/norel.toml");
    assert!(compile_check_minimal_app_boot(raw).is_ok());
}
