use aether_core::{Settings, Store, settings::shortcuts::SHORTCUTS};
use serde_json::json;

#[test]
fn legacy_refresh_override_remains_loadable_without_a_plugin_binding() {
    for key in ["cmd-alt-p", "ctrl-alt-p"] {
        let overrides = json!({"refresh": [key]});
        let (settings, warnings) =
            Settings::from_legacy(&json!({"shortcutOverrides": overrides})).unwrap();
        assert!(warnings.is_empty());
        assert_eq!(settings.values["shortcutOverrides"], overrides);
        assert!(SHORTCUTS.iter().all(|command| {
            command.id == "refresh" || !command.keys(&settings).iter().any(|other| other == key)
        }));

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.db");
        let store = Store::open(&path).unwrap();
        store.save_settings(&settings, 0).unwrap();
        drop(store);
        assert_eq!(
            Store::open(&path).unwrap().load_settings().unwrap().values["shortcutOverrides"],
            overrides
        );
    }
}

#[test]
fn plugin_workbench_is_registered_without_default_shortcuts() {
    let command = SHORTCUTS
        .iter()
        .find(|command| command.id == "pluginWorkbench")
        .expect("plugin workbench must use the configurable shortcut registry");
    assert_eq!(command.action, "aether::ShowPluginWorkbench");
    assert_eq!(command.context, "Explorer");
    assert!(command.defaults.is_empty());
    assert!(command.keys(&Settings::default()).is_empty());
}

#[test]
fn plugin_workbench_binding_round_trips_and_can_be_cleared() {
    let mut settings = Settings::default();
    let overrides = json!({"pluginWorkbench": ["cmd-alt-p", "ctrl-alt-p"]});
    settings
        .set("shortcutOverrides", overrides.clone())
        .unwrap();
    let command = SHORTCUTS
        .iter()
        .find(|command| command.id == "pluginWorkbench")
        .unwrap();
    assert_eq!(command.keys(&settings), ["cmd-alt-p", "ctrl-alt-p"]);

    let store = Store::open_memory().unwrap();
    store.save_settings(&settings, 0).unwrap();
    assert_eq!(
        command.keys(&store.load_settings().unwrap()),
        ["cmd-alt-p", "ctrl-alt-p"]
    );
    let exported = store.export_public().unwrap();
    let (imported, warnings) = Settings::from_legacy(&exported["settings"]).unwrap();
    assert!(
        !warnings
            .iter()
            .any(|warning| warning.contains("shortcutOverrides"))
    );
    assert_eq!(imported.values["shortcutOverrides"], overrides);

    settings
        .set("shortcutOverrides", json!({"pluginWorkbench": []}))
        .unwrap();
    assert!(command.keys(&settings).is_empty());
    settings.set("shortcutOverrides", json!({})).unwrap();
    assert!(command.keys(&settings).is_empty());
}

#[test]
fn plugin_workbench_conflicts_preserve_the_existing_shortcut_settings() {
    let mut settings = Settings::default();
    let overrides = json!({"refresh": ["cmd-alt-p"]});
    settings
        .set("shortcutOverrides", overrides.clone())
        .unwrap();
    let error = settings
        .set(
            "shortcutOverrides",
            json!({"refresh": ["cmd-alt-p"], "pluginWorkbench": ["alt-cmd-p"]}),
        )
        .unwrap_err();
    assert!(
        error.to_string().contains("conflicts with refresh"),
        "unexpected validation error: {error}"
    );
    assert_eq!(settings.values["shortcutOverrides"], overrides);
}
