use super::{
    CustomSettingDescriptor, CustomSettingsCategory, DynamicSettingsModel, SettingsSchema,
};
use crate::business::{FieldErrors, SaveOutcome};
use crate::patterns::SettingValue;

#[test]
fn dynamic_settings_supports_arbitrary_schema_search_and_concurrent_save() {
    let schema = SettingsSchema::new()
        .category(
            CustomSettingsCategory::new("robot", "Robot Link")
                .subtitle("Telemetry & motor limits")
                .keywords("机器人 遥测"),
        )
        .item(
            CustomSettingDescriptor::slider(
                "max_torque",
                "robot",
                "Max Torque",
                10.0..=100.0,
                5.0,
                " Nm",
                45.0,
            )
            .keywords("扭矩 motor"),
        )
        .item(CustomSettingDescriptor::text(
            "broker_url",
            "robot",
            "MQTT Broker",
            "https://...",
            "https://robot.local",
        ));

    let mut model = DynamicSettingsModel::new(schema);
    assert_eq!(model.filtered_items().len(), 2);

    model.set_query("机器人 扭矩");
    assert_eq!(model.filtered_items().len(), 1);
    assert_eq!(model.filtered_items()[0].key, "max_torque");

    assert!(model.set_value("max_torque", SettingValue::Number(62.0)));
    assert_eq!(model.value("max_torque"), Some(&SettingValue::Number(60.0)));
    assert_eq!(model.dirty_count(), 1);

    let (ticket, snap) = match model.begin_save_with(|_| FieldErrors::new()) {
        Ok(v) => v,
        Err(err) => panic!("unexpected save block: {err:?}"),
    };
    assert_eq!(snap[0], ("max_torque".into(), SettingValue::Number(60.0)));

    // Edit another field while async save is in flight.
    assert!(model.set_value(
        "broker_url",
        SettingValue::Text("https://prod.robot.local".into())
    ));
    assert_eq!(
        model.complete_save(ticket, Ok(())),
        SaveOutcome::CommittedWithPendingEdits
    );
    assert!(!model.is_item_dirty("max_torque"));
    assert!(model.is_item_dirty("broker_url"));
    assert_eq!(model.dirty_count(), 1);
}
