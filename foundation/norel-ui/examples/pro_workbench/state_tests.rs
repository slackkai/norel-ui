use norel_ui::norel_design::keymap::{CommandDescriptor, CommandId, KeyChord};
use norel_ui::{CodeLanguage, CommandHub, FormCore, ValidationMode, WorkspaceSnapshot};

use super::{
    WorkbenchLayoutStore, WorkbenchSettings, sample_documents, workbench_command_descriptors,
};

#[test]
fn workbench_commands_have_zero_conflicts_and_detect_duplicate_scoped_chords() {
    let mut hub = CommandHub::new();
    for desc in workbench_command_descriptors() {
        hub.register(desc, |_, _| {});
    }
    assert!(hub.conflicts().is_empty());

    // Same chord in a different scope does not conflict.
    hub.register(
        CommandDescriptor::new("term.save", "Export Terminal", "Terminal")
            .with_shortcut(KeyChord::primary('s'))
            .with_when("Terminal"),
        |_, _| {},
    );
    assert!(hub.conflicts().is_empty());

    // Duplicate chord in the same scope ("Editor") IS detected.
    hub.register(
        CommandDescriptor::new("editor.save_dup", "Duplicate Save", "Editor")
            .with_shortcut(KeyChord::primary('s'))
            .with_when("Editor"),
        |_, _| {},
    );
    assert_eq!(hub.conflicts().len(), 1);
    assert!(hub.unregister(&CommandId::new("editor.save_dup")));
    assert!(hub.conflicts().is_empty());
}

#[test]
fn inspector_and_settings_forms_validate_undo_and_revert_cleanly() {
    let docs = sample_documents();
    let mut meta_form = FormCore::new(docs[0].0.clone())
        .with_form_validate()
        .with_validation_mode(ValidationMode::OnChange);
    assert!(meta_form.is_valid());
    assert!(meta_form.edit_field("title", |m| m.title.clear()));
    assert!(!meta_form.is_valid());
    assert!(meta_form.undo());
    assert!(meta_form.is_valid());

    let mut settings = FormCore::new(WorkbenchSettings::default())
        .with_form_validate()
        .with_validation_mode(ValidationMode::OnChange);
    assert!(settings.edit_field("default_zoom_pct", |s| s.default_zoom_pct = 260.0));
    assert!(!settings.is_valid());
    assert!(settings.revert());
    assert!(settings.is_valid());
}

#[test]
fn language_detection_and_layout_store_handle_valid_and_corrupt_json() {
    assert_eq!(CodeLanguage::detect("src/lib.rs"), CodeLanguage::Rust);
    assert_eq!(CodeLanguage::detect("config.json"), CodeLanguage::Json);
    assert_eq!(CodeLanguage::detect("notes.md"), CodeLanguage::PlainText);

    let tmp_dir = std::env::temp_dir().join(format!(
        "norel-workbench-layout-test-{}",
        std::process::id()
    ));
    let store = WorkbenchLayoutStore::at_path(tmp_dir.join("workspace-layout.json"));
    assert_eq!(store.load(), Ok(None));

    // Corrupt JSON returns clean Err instead of panicking.
    let _ = std::fs::create_dir_all(&tmp_dir);
    let _ = std::fs::write(store.path(), "{not-valid-json");
    assert!(store.load().is_err());
    assert!(WorkspaceSnapshot::from_json("{}").is_err());

    let _ = std::fs::remove_file(store.path());
    let _ = std::fs::remove_dir(&tmp_dir);
}
