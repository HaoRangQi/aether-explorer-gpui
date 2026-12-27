use aether_core::{Settings, Store};
use serde_json::json;

#[cfg(unix)]
const CUSTOM_TERMINAL: &str = "/Applications/Custom.app";
#[cfg(windows)]
const CUSTOM_TERMINAL: &str = r"C:\Tools\Custom.exe";

#[test]
fn terminal_script_file_binding_requires_an_absolute_local_path() {
    for path in ["relative.sh", "https://example.com/script.sh", ""] {
        assert!(
            Settings::default()
                .set(
                    "terminalScripts",
                    json!([
                        {"script":"./script.sh", "scriptPath":path, "enabled":true}
                    ])
                )
                .is_err(),
            "accepted invalid script binding {path}"
        );
    }
    let mut settings = Settings::default();
    let directory = tempfile::tempdir().unwrap();
    let script = directory.path().join("script.sh");
    settings
        .set("terminalOptions", json!(["Terminal", "Otty"]))
        .unwrap();
    settings
        .set(
            "terminalScripts",
            json!([
                {"script":"./script.sh", "scriptPath":script, "enabled":true}
            ]),
        )
        .unwrap();
    let store = Store::open_memory().unwrap();
    store.save_settings(&settings, 0).unwrap();
    assert_eq!(
        store.load_settings().unwrap().values["terminalScripts"],
        settings.values["terminalScripts"]
    );
}

#[test]
fn terminal_script_rows_allow_blank_drafts_and_preserve_review_rules() {
    let mut settings = Settings::default();
    settings
        .set(
            "terminalScripts",
            json!([
                {"script":"", "enabled":true, "pendingReview":false},
                {"script":"  ", "enabled":false, "pendingReview":false},
                {"script":"pwd", "enabled":false, "pendingReview":true}
            ]),
        )
        .unwrap();
    let store = Store::open_memory().unwrap();
    store.save_settings(&settings, 0).unwrap();
    assert_eq!(
        store.load_settings().unwrap().values["terminalScripts"],
        settings.values["terminalScripts"]
    );
    assert!(
        settings
            .set(
                "terminalScripts",
                json!([
                    {"script":"pwd", "enabled":true, "pendingReview":true}
                ])
            )
            .is_err()
    );
}

#[test]
fn terminal_choices_and_shortcuts_round_trip_in_the_single_settings_document() {
    let mut settings = Settings::default();
    settings
        .set(
            "terminalOptions",
            json!(["Terminal", "iTerm", CUSTOM_TERMINAL]),
        )
        .unwrap();
    settings
        .set("shortcutOverrides", json!({"newTab": ["cmd-alt-y"]}))
        .unwrap();
    let store = Store::open_memory().unwrap();
    store.save_settings(&settings, 0).unwrap();
    let loaded = store.load_settings().unwrap();
    let exported = store.export_public().unwrap();
    assert_eq!(
        exported["settings"]["terminalOptions"],
        loaded.values["terminalOptions"]
    );
    assert_eq!(
        exported["settings"]["shortcutOverrides"],
        loaded.values["shortcutOverrides"]
    );
    let (imported, warnings) = Settings::from_legacy(&exported["settings"]).unwrap();
    assert_eq!(
        imported.values["terminalOptions"],
        loaded.values["terminalOptions"]
    );
    assert_eq!(
        imported.values["shortcutOverrides"],
        loaded.values["shortcutOverrides"]
    );
    assert!(!warnings.iter().any(
        |warning| warning.contains("terminalOptions") || warning.contains("shortcutOverrides")
    ));
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("settings.json");
    std::fs::write(&path, serde_json::to_vec(&exported).unwrap()).unwrap();
    let restored = Store::open_memory().unwrap();
    let plan = aether_core::import::inspect_import(&restored, &[path]).unwrap();
    aether_core::import::commit_import(&restored, plan.confirm()).unwrap();
    let restored = restored.load_settings().unwrap();
    assert_eq!(
        restored.values["terminalOptions"],
        loaded.values["terminalOptions"]
    );
    assert_eq!(
        restored.values["shortcutOverrides"],
        loaded.values["shortcutOverrides"]
    );
}

#[test]
fn shortcut_overrides_reject_conflicts_unknown_commands_and_unsafe_input() {
    #[cfg(unix)]
    let close_tab = "cmd-w";
    #[cfg(windows)]
    let close_tab = "ctrl-w";
    for value in [
        json!({"newTab": [close_tab]}),
        json!({"newTab": ["escape"]}),
        json!({"newTab": ["cmd-cmd-y"]}),
        json!({"newTab": ["cmd-y\ncmd-q"]}),
        json!({"newTab": ["y"]}),
        json!({"notAnAction": ["cmd-y"]}),
    ] {
        assert!(
            Settings::default()
                .set("shortcutOverrides", value.clone())
                .is_err(),
            "accepted {value}"
        );
    }
}

#[test]
fn terminal_choices_always_keep_the_system_terminal_and_reject_duplicates() {
    for value in [
        json!(["iTerm"]),
        json!(["Terminal", "Terminal"]),
        json!(["Terminal", "relative.app"]),
    ] {
        assert!(
            Settings::default()
                .set("terminalOptions", value.clone())
                .is_err(),
            "accepted {value}"
        );
    }
}

#[test]
fn terminal_history_survives_switches_and_removes_selected_options_safely() {
    let mut settings = Settings::default();
    let installed = ["Terminal".into(), "iTerm".into()];
    settings
        .remember_terminal(CUSTOM_TERMINAL, &installed)
        .unwrap();
    settings.remember_terminal("Terminal", &installed).unwrap();
    assert_eq!(
        settings.terminal_options(&installed),
        ["Terminal", "iTerm", CUSTOM_TERMINAL]
    );
    settings
        .remember_terminal(CUSTOM_TERMINAL, &installed)
        .unwrap();
    assert_eq!(settings.terminal_options(&installed).len(), 3);
    settings
        .remove_terminal(CUSTOM_TERMINAL, &installed)
        .unwrap();
    assert_eq!(settings.string("terminalApp"), "Terminal");
    settings.remove_terminal("iTerm", &installed).unwrap();
    assert_eq!(settings.terminal_options(&installed), ["Terminal"]);
    let before = settings.values.clone();
    assert!(settings.remove_terminal("Terminal", &installed).is_err());
    #[cfg(unix)]
    assert!(
        settings
            .remove_terminal("/System/Applications/Utilities/Terminal.app", &installed)
            .is_err()
    );
    assert_eq!(settings.values, before);
}

#[test]
fn legacy_startup_follows_only_its_selected_terminal_across_saves_and_removal() {
    let store = Store::open_memory().unwrap();
    let mut legacy = Settings::default();
    legacy.values.remove("terminalProfiles");
    legacy.values.insert("terminalApp".into(), json!("Otty"));
    legacy.set("customTerminalCommand", json!("pwd")).unwrap();
    legacy.set("terminalArgs", json!("ls")).unwrap();
    legacy
        .set(
            "terminalScripts",
            json!([{"script":"echo otty", "enabled":true}]),
        )
        .unwrap();
    legacy.set("terminalCommandsEnabled", false.into()).unwrap();
    store.save_settings(&legacy, 0).unwrap();
    let mut settings = store.load_settings().unwrap();
    assert!(settings.has_terminal_startup("Otty"));
    settings.remember_terminal("Terminal", &[]).unwrap();
    assert!(settings.has_terminal_startup("Otty"));
    assert!(!settings.has_terminal_startup("Terminal"));
    assert_eq!(settings.string("terminalArgs"), "");
    assert_eq!(settings.string("customTerminalCommand"), "");
    assert_eq!(settings.values["terminalScripts"], json!([]));
    assert!(settings.bool("terminalCommandsEnabled"));
    settings.set("terminalArgs", json!("echo system")).unwrap();
    store.save_settings(&settings, 1).unwrap();
    let mut settings = store.load_settings().unwrap();
    settings.set("terminalApp", json!("Otty")).unwrap();
    settings.remember_terminal("Otty", &[]).unwrap();
    for key in [
        "customTerminalCommand",
        "terminalArgs",
        "terminalScripts",
        "terminalCommandsEnabled",
    ] {
        assert_eq!(settings.values[key], legacy.values[key]);
    }
    settings.remove_terminal("Otty", &[]).unwrap();
    assert!(!settings.has_terminal_startup("Otty"));
    assert_eq!(settings.string("terminalArgs"), "echo system");
    assert!(settings.bool("terminalCommandsEnabled"));
    settings.remember_terminal("Otty", &[]).unwrap();
    assert_eq!(settings.values["terminalScripts"], json!([]));
}

#[test]
#[cfg(unix)]
fn explicit_system_path_keeps_its_display_value_and_shares_the_system_profile() {
    let mut settings = Settings::default();
    let path = "/System/Applications/Utilities/Terminal.app";
    settings.set("terminalArgs", json!("pwd")).unwrap();
    settings.set("terminalApp", json!(path)).unwrap();
    assert_eq!(settings.string("terminalApp"), path);
    assert_eq!(settings.string("terminalArgs"), "pwd");
    settings.remember_terminal("iTerm", &[]).unwrap();
    settings.remember_terminal(path, &[]).unwrap();
    assert_eq!(settings.string("terminalApp"), "Terminal");
    assert_eq!(settings.string("terminalArgs"), "pwd");
}

#[test]
fn exported_inactive_scripts_and_commands_require_review_after_import() {
    let source = Store::open_memory().unwrap();
    let mut settings = Settings::default();
    settings.set("terminalArgs", json!("pwd")).unwrap();
    settings
        .set(
            "terminalScripts",
            json!([{"script":"echo hello", "enabled":true}]),
        )
        .unwrap();
    settings.remember_terminal("iTerm", &[]).unwrap();
    settings.set("customTerminalCommand", json!("ls")).unwrap();
    source.save_settings(&settings, 0).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let paths = ["settings", "theme", "toggle"].map(|name| dir.path().join(name));
    for (path, doc) in paths.iter().zip([
        source.export_public().unwrap(),
        json!({"theme":{"mode":"dark"}}),
        json!({"theme":{"terminalCommandsEnabled":true}}),
    ]) {
        std::fs::write(path, serde_json::to_vec(&doc).unwrap()).unwrap();
    }
    let target = Store::open_memory().unwrap();
    let plan = aether_core::import::inspect_import(&target, &paths).unwrap();
    let mut settings = plan.settings_preview().clone();
    assert_eq!(settings.string("terminalApp"), "iTerm");
    assert_eq!(settings.string("customTerminalCommand"), "ls");
    assert!(!settings.bool("terminalCommandsEnabled"));
    settings.remember_terminal("Terminal", &[]).unwrap();
    assert_eq!(settings.string("terminalArgs"), "pwd");
    assert!(!settings.bool("terminalCommandsEnabled"));
    assert_eq!(
        settings.values["terminalScripts"][0],
        json!({"script":"echo hello","enabled":false,"pendingReview":true})
    );
}

#[test]
fn partial_import_switches_before_applying_only_the_supplied_commands() {
    let store = Store::open_memory().unwrap();
    let mut local = Settings::default();
    local.set("terminalArgs", json!("echo local")).unwrap();
    store.save_settings(&local, 0).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    std::fs::write(
        &path,
        json!({"theme":{"terminalApp":"Otty", "customTerminalCommand":"pwd"}}).to_string(),
    )
    .unwrap();
    let plan = aether_core::import::inspect_import(&store, &[path]).unwrap();
    let mut settings = plan.settings_preview().clone();
    assert_eq!(settings.string("terminalArgs"), "");
    assert!(!settings.bool("terminalCommandsEnabled"));
    settings.remember_terminal("Terminal", &[]).unwrap();
    assert_eq!(settings.string("terminalArgs"), "echo local");
    assert!(settings.bool("terminalCommandsEnabled"));
}

#[test]
fn invalid_inactive_startup_cannot_be_activated_or_overwrite_existing_settings() {
    let mut settings = Settings::default();
    settings.set("terminalArgs", json!("pwd")).unwrap();
    settings.remember_terminal("Otty", &[]).unwrap();
    let before = settings.values.clone();
    let profile = &before["terminalProfiles"]["Terminal"];
    for invalid in [
        json!({"Otty":profile}),
        json!({"iTerm":false}),
        json!({"Terminal":{"terminalScripts":[]}}),
    ] {
        assert!(settings.set("terminalProfiles", invalid).is_err());
    }
    let mut invalid = before["terminalProfiles"].clone();
    invalid["Terminal"]["terminalScripts"] =
        json!([{"script":"pwd", "enabled":true, "pendingReview":true}]);
    assert!(settings.set("terminalProfiles", invalid).is_err());
    assert_eq!(settings.values, before);
}

#[test]
fn default_shortcut_catalog_normalizes_and_restores_without_touching_other_settings() {
    use aether_core::settings::shortcuts::{SHORTCUTS, normalize};
    assert_eq!(normalize("shift-cmd-y").unwrap(), "cmd-shift-y");
    let mut settings = Settings::default();
    settings.set("mode", json!("dark")).unwrap();
    settings
        .set("shortcutOverrides", json!({"newTab": ["cmd-alt-y"]}))
        .unwrap();
    let command = SHORTCUTS
        .iter()
        .find(|command| command.id == "newTab")
        .unwrap();
    assert_eq!(command.keys(&settings), ["cmd-alt-y"]);
    settings.set("shortcutOverrides", json!({})).unwrap();
    #[cfg(unix)]
    assert_eq!(command.keys(&settings), ["cmd-t"]);
    #[cfg(windows)]
    assert_eq!(command.keys(&settings), ["ctrl-t"]);
    assert_eq!(settings.string("mode"), "dark");
    for command in SHORTCUTS {
        for key in command.defaults {
            normalize(key).unwrap();
        }
    }
}
