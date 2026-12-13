use crate::business::SaveOutcome;

use super::{SettingId, SettingValue, SettingsCategory, SettingsModel};

#[test]
fn bilingual_cross_category_search_matches_english_and_chinese_terms() {
    let model = SettingsModel::new();
    let appearance_only = model.filtered_items(SettingsCategory::Appearance, "");
    assert_eq!(appearance_only.len(), 3);
    assert!(
        appearance_only
            .iter()
            .all(|d| d.category == SettingsCategory::Appearance)
    );

    let proxy_hits = model.filtered_items(SettingsCategory::Appearance, "proxy");
    assert_eq!(proxy_hits.len(), 1);
    assert_eq!(proxy_hits[0].id, SettingId::ProxyEndpoint);

    let zh_proxy = model.filtered_items(SettingsCategory::Appearance, "代理");
    assert_eq!(zh_proxy.len(), 1);
    assert_eq!(zh_proxy[0].id, SettingId::ProxyEndpoint);

    let zh_autosave = model.filtered_items(SettingsCategory::Network, "自动保存");
    assert_eq!(zh_autosave.len(), 1);
    assert_eq!(zh_autosave[0].id, SettingId::AutosaveDelayMs);

    let zh_shortcut = model.filtered_items(SettingsCategory::Appearance, "快捷键");
    assert!(zh_shortcut.iter().any(|d| d.id == SettingId::ChordPrefix));

    let mixed = model.filtered_items(SettingsCategory::Behavior, "network 超时");
    assert_eq!(mixed.len(), 1);
    assert_eq!(mixed[0].id, SettingId::TimeoutSecs);
}

#[test]
fn dirty_tracking_reset_and_apply_behave_deterministically() {
    let mut model = SettingsModel::new();
    assert_eq!(model.dirty_count(), 0);
    assert!(!model.is_dirty());

    model.set_bool(SettingId::HighContrast, true);
    model.set_choice(SettingId::ConfirmClose, 2);
    model.set_number(SettingId::UiScale, 115.0);
    model.set_text(SettingId::ProxyEndpoint, "https://edge.norel.dev:9443");
    assert_eq!(model.dirty_count(), 4);
    assert!(model.is_dirty());
    assert_eq!(model.dirty_count_in(SettingsCategory::Appearance), 2);

    model.reset();
    assert_eq!(model.dirty_count(), 0);
    assert!(!model.bool_value(SettingId::HighContrast));

    model.set_number(SettingId::TimeoutSecs, 45.0);
    assert_eq!(model.apply(), 1);
    assert_eq!(model.dirty_count(), 0);
    assert!((model.number_value(SettingId::TimeoutSecs) - 45.0).abs() < 0.01);
}

#[test]
fn with_values_initializes_clean_custom_baseline_and_resets_to_it() {
    let mut model = SettingsModel::with_values([
        (SettingId::UiScale, SettingValue::Number(120.0)),
        (SettingId::HighContrast, SettingValue::Bool(true)),
        (
            SettingId::ProxyEndpoint,
            SettingValue::Text("https://custom.internal:8080".to_string()),
        ),
        (SettingId::ConfirmClose, SettingValue::Choice(99)),
    ]);
    assert_eq!(model.dirty_count(), 0);
    assert!(!model.is_dirty());
    assert_eq!(
        model.value(SettingId::UiScale),
        &SettingValue::Number(120.0)
    );
    assert!(model.bool_value(SettingId::HighContrast));
    assert_eq!(
        model.text_value(SettingId::ProxyEndpoint),
        "https://custom.internal:8080"
    );
    assert_eq!(model.choice_value(SettingId::ConfirmClose), 2);

    model.set_bool(SettingId::HighContrast, false);
    assert_eq!(model.dirty_count(), 1);
    model.reset();
    assert_eq!(model.dirty_count(), 0);
    assert!(model.bool_value(SettingId::HighContrast));
    assert_eq!(
        SettingsCategory::from_id(SettingsCategory::Network.id()),
        SettingsCategory::Network
    );
}

#[test]
fn async_commit_preserves_edits_made_during_save_and_rejects_stale_ids() {
    let mut model = SettingsModel::new();
    assert!(model.begin_commit().is_none());

    model.set_bool(SettingId::HighContrast, true);
    let Some((id1, snap1)) = model.begin_commit() else {
        panic!("expected commit ticket");
    };
    assert!(model.is_saving());
    assert!(snap1.bool_value(SettingId::HighContrast));

    // User edits a second setting while save #1 is still in flight.
    model.set_number(SettingId::TimeoutSecs, 45.0);
    assert_eq!(
        model.confirm_commit(id1),
        SaveOutcome::CommittedWithPendingEdits
    );
    assert!(!model.is_saving());
    assert!(!model.is_item_dirty(SettingId::HighContrast));
    assert!(model.is_item_dirty(SettingId::TimeoutSecs));
    assert_eq!(model.dirty_count(), 1);

    // Stale confirmation is ignored safely.
    assert_eq!(model.confirm_commit(id1), SaveOutcome::IgnoredStale);

    // `commit_snapshot` also preserves concurrent edits without clobbering draft.
    let persisted_timeout = model.clone();
    model.set_text(SettingId::ProxyEndpoint, "https://next.local:8443");
    assert_eq!(
        model.commit_snapshot(&persisted_timeout),
        SaveOutcome::CommittedWithPendingEdits
    );
    assert!(!model.is_item_dirty(SettingId::TimeoutSecs));
    assert!(model.is_item_dirty(SettingId::ProxyEndpoint));
}
