#[cfg(test)]
mod tests {
    use aether_core::{Settings, Store};
    use serde_json::json;

    const DEFAULT_SOURCE: &str = if cfg!(windows) { "wallpaper" } else { "native" };

    #[test]
    fn liquid_glass_defaults_keep_the_feature_disabled() {
        let settings = Settings::default();
        assert!(!settings.bool("enableLiquidGlass"));
        assert_eq!(settings.values["liquidGlassSource"], json!(DEFAULT_SOURCE));
        assert_eq!(settings.values["liquidGlassRange"], json!(60));
        assert_eq!(settings.liquid_glass_source(), DEFAULT_SOURCE);
        assert_eq!(settings.liquid_glass_range(), 60);
        assert_eq!(settings.number("transparency"), 100.);
        assert_eq!(settings.revision, 0);
        settings.validate().unwrap();
    }

    #[test]
    fn liquid_glass_previous_json_and_legacy_import_remain_valid() {
        let mut previous = Settings::default();
        previous.set("enableLiquidGlass", json!(true)).unwrap();
        previous.set("transparency", json!(43)).unwrap();
        previous.values.remove("liquidGlassSource");
        previous.values.remove("liquidGlassRange");
        previous.revision = 42;
        let previous: Settings =
            serde_json::from_str(&serde_json::to_string(&previous).unwrap()).unwrap();
        previous.validate().unwrap();
        assert_eq!(previous.revision, 42);
        assert_eq!(previous.liquid_glass_source(), DEFAULT_SOURCE);
        assert_eq!(previous.liquid_glass_range(), 60);

        let store = Store::open_memory().unwrap();
        store.save_settings(&previous, 0).unwrap();
        let loaded = store.load_settings().unwrap();
        assert_eq!(loaded.values["liquidGlassSource"], json!(DEFAULT_SOURCE));
        assert_eq!(loaded.values["liquidGlassRange"], json!(60));
        assert_eq!(loaded.revision, 1);
        assert!(loaded.bool("enableLiquidGlass"));
        assert_eq!(loaded.number("transparency"), 43.);

        let (legacy, warnings) = Settings::from_legacy(&json!({"showHiddenFiles": true})).unwrap();
        assert_eq!(legacy.values["liquidGlassSource"], json!(DEFAULT_SOURCE));
        assert_eq!(legacy.values["liquidGlassRange"], json!(60));
        assert!(legacy.bool("showHiddenFiles"));
        assert!(warnings.is_empty());
    }

    #[test]
    fn liquid_glass_range_accepts_integer_and_float_integer_values() {
        let mut settings = Settings::default();
        for (value, expected) in [
            (json!(0), 0.),
            (json!(0.0), 0.),
            (json!(60), 60.),
            (json!(60.0), 60.),
            (json!(100), 100.),
            (json!(100.0), 100.),
        ] {
            settings.set("liquidGlassRange", value).unwrap();
            assert_eq!(settings.number("liquidGlassRange"), expected);
            assert_eq!(settings.liquid_glass_range(), expected as u32);
        }
    }

    #[test]
    fn liquid_glass_source_default_only_applies_to_a_missing_field() {
        let mut settings = Settings::default();
        settings.values.remove("liquidGlassSource");
        assert_eq!(settings.liquid_glass_source(), DEFAULT_SOURCE);
        for value in [json!(false), json!(null), json!("desktop"), json!("")] {
            settings.values.insert("liquidGlassSource".into(), value);
            assert_ne!(settings.liquid_glass_source(), DEFAULT_SOURCE);
            assert!(settings.validate().is_err());
        }
    }

    #[test]
    fn liquid_glass_range_uses_the_default_when_the_field_is_missing() {
        let mut settings = Settings::default();
        settings.values.remove("liquidGlassRange");
        assert_eq!(settings.liquid_glass_range(), 60);
    }

    #[test]
    fn liquid_glass_invalid_settings_are_rejected_atomically() {
        let mut settings = Settings::default();
        for (key, value) in [
            ("liquidGlassSource", json!("desktop")),
            ("liquidGlassSource", json!("")),
            ("liquidGlassSource", json!(false)),
            ("liquidGlassSource", json!(null)),
            ("liquidGlassRange", json!(-1)),
            ("liquidGlassRange", json!(101)),
            ("liquidGlassRange", json!(0.5)),
            ("liquidGlassRange", json!("60")),
            ("liquidGlassRange", json!(null)),
            ("liquidGlassRange", json!(false)),
        ] {
            let before = serde_json::to_value(&settings).unwrap();
            assert!(settings.set(key, value).is_err(), "{key}");
            assert_eq!(serde_json::to_value(&settings).unwrap(), before);
        }
    }

    #[test]
    fn liquid_glass_settings_round_trip_through_existing_store_and_export() {
        let mut settings = Settings::default();
        settings.set("enableLiquidGlass", json!(true)).unwrap();
        settings
            .set("liquidGlassSource", json!("wallpaper"))
            .unwrap();
        settings.set("liquidGlassRange", json!(100.0)).unwrap();
        settings.set("transparency", json!(77)).unwrap();
        let store = Store::open_memory().unwrap();
        store.save_settings(&settings, 0).unwrap();
        let loaded = store.load_settings().unwrap();
        let exported = store.export_public().unwrap();
        let (imported, warnings) = Settings::from_legacy(&exported["settings"]).unwrap();
        for key in [
            "enableLiquidGlass",
            "liquidGlassSource",
            "liquidGlassRange",
            "transparency",
        ] {
            assert_eq!(loaded.values[key], settings.values[key]);
            assert_eq!(exported["settings"][key], settings.values[key]);
            assert_eq!(imported.values[key], settings.values[key]);
        }
        assert!(
            !warnings
                .iter()
                .any(|warning| warning.contains("liquidGlass"))
        );
        assert_eq!(loaded.revision, 1);
        assert!(store.save_settings(&settings, 0).is_err());
    }
}
