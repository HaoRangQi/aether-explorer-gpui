use aether_core::{
    AppErrorKind, Settings, Store,
    plugins::{
        PluginPackage, PluginRegistry,
        sidebar::{Section, SidebarLayout},
    },
    workbench::{WorkbenchProfile, WorkbenchProfiles},
};
use serde_json::json;

fn profile() -> WorkbenchProfile {
    WorkbenchProfile {
        id: "writing".into(),
        name: "Writing".into(),
        settings: serde_json::from_value(
            json!({"mode":"dark", "fontSize":18,"showPreviewPanel":true}),
        )
        .unwrap(),
        theme: None,
        icons: None,
        sidebar: Some("example.layout".into()),
        sidebar_layout: None,
        command_order: vec!["example.checksum:check".into()],
        preferences: Default::default(),
    }
}

#[test]
fn legacy_profile_reader_rejects_inline_extensions() {
    let mut raw = serde_json::to_value(profile()).unwrap();
    raw["preferences"] = json!({"hiddenCommands":["example.checksum:check"]});
    let payload = json!({"profiles":[raw],"active":"writing"});
    assert!(serde_json::from_value::<WorkbenchProfiles>(payload).is_err());
}

#[test]
fn profile_preferences_survive_switch_restart_and_export_but_not_a_legacy_replacement() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("composition.sqlite3");
    let first = Store::open(&path).unwrap();
    let second = Store::open(&path).unwrap();
    let mut profiles = first.load_workbench_profiles().unwrap();
    let mut a = profile();
    a.preferences
        .hidden_commands
        .insert("example.checksum:check".into());
    a.preferences
        .previews
        .insert("csv".into(), Some("absent.data:table".into()));
    a.preferences.previews.insert("json".into(), None);
    let mut b = profile();
    b.id = "other".into();
    profiles.upsert(a.clone()).unwrap();
    profiles.upsert(b.clone()).unwrap();
    let stale = first.save_workbench_profiles(&profiles, 0).unwrap();
    assert_eq!(second.workbench_revision().unwrap(), stale.revision);
    let code = first.load_code_plugins().unwrap();
    let (active, applied) = second
        .apply_workbench_profile(Some("writing"), stale.revision, 0)
        .unwrap();
    assert_eq!(active.active_profile(), Some(&a));
    assert_eq!(
        first
            .save_workbench_profiles(&stale, stale.revision)
            .unwrap_err()
            .kind,
        AppErrorKind::Conflict
    );
    let (active, _) = first
        .apply_workbench_profile(Some("other"), active.revision, applied.settings.revision)
        .unwrap();
    assert_eq!(active.active_profile(), Some(&b));
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.load_workbench_profiles().unwrap(), active);
    assert_eq!(reopened.load_code_plugins().unwrap(), code);
    let db = rusqlite::Connection::open(&path).unwrap();
    let raw: String = db
        .query_row("SELECT payload_json FROM workbench_profiles", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert!(!raw.contains("preferences") && !raw.contains("hiddenCommands"));
    let legacy: WorkbenchProfiles = serde_json::from_str(&raw).unwrap();
    legacy.validate().unwrap();
    let mut copy = WorkbenchProfiles::default();
    for (id, version) in [("writing", 2), ("other", 1)] {
        let bytes = active.export(id).unwrap();
        let doc: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(doc["schemaVersion"], version);
        copy.import(&bytes).unwrap();
    }
    assert_eq!(copy.profiles, active.profiles);
    // 旧端切换不抹掉偏好，删除再写回相同 ID 也不复活先前的偏好。
    db.execute("UPDATE workbench_profiles SET revision=revision+1,payload_json=json_set(payload_json,'$.active','writing')",[]).unwrap();
    assert_eq!(
        first.load_workbench_profiles().unwrap().active_profile(),
        Some(&a)
    );
    db.execute("UPDATE workbench_profiles SET revision=revision+1,payload_json=json_remove(payload_json,'$.profiles[0]','$.active')",[]).unwrap();
    db.execute(
        "UPDATE workbench_profiles SET revision=revision+1,payload_json=?1",
        [raw],
    )
    .unwrap();
    assert_eq!(
        first.load_workbench_profiles().unwrap().profiles,
        legacy.profiles
    );
}

#[test]
fn preferences_are_bounded_typed_intent_and_cannot_smuggle_grants() {
    let mut profiles = WorkbenchProfiles::default();
    profiles.upsert(profile()).unwrap();
    let before = profiles.clone();
    for (version, prefs) in [
        (1, json!(null)),
        (1, json!({"previews":{"csv":null}})),
        (2, json!({"granted":["selected-files.read"]})),
        (2, json!({"hiddenCommands":["bare-id"]})),
        (2, json!({"previews":{"CSV":null}})),
        (2, json!({"previews":{"csv":"../arbitrary"}})),
        (
            2,
            json!({"previews":(0..129).map(|i|(i.to_string(),json!(null))).collect::<serde_json::Map<_,_>>()}),
        ),
    ] {
        let doc = json!({"schemaVersion":version,"profile":profile(),"preferences":prefs});
        assert!(
            profiles.import(&serde_json::to_vec(&doc).unwrap()).is_err(),
            "{doc}"
        );
        assert_eq!(profiles, before);
    }
}

#[test]
fn failed_preference_write_rolls_back_the_order_and_revision_together() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("atomic.sqlite3");
    let store = Store::open(&path).unwrap();
    let before = store.load_workbench_profiles().unwrap();
    let mut changed = before.clone();
    let mut p = profile();
    p.preferences.previews.insert("csv".into(), None);
    changed.upsert(p).unwrap();
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute_batch("CREATE TRIGGER fail_prefs BEFORE INSERT ON workbench_preferences BEGIN SELECT RAISE(ABORT,'injected failure'); END;").unwrap();
    assert!(store.save_workbench_profiles(&changed, 0).is_err());
    assert_eq!(store.load_workbench_profiles().unwrap(), before);
}

#[test]
fn vertical_tab_layout_round_trips_and_restores_through_workbench_profiles() {
    let mut current = Settings::default();
    current.set("verticalTabs", json!(true)).unwrap();
    current.set("verticalTabsCollapsed", json!(true)).unwrap();
    current.set("verticalTabsWidth", json!(148)).unwrap();
    current.set("enableMultiWindow", json!(false)).unwrap();
    let captured = WorkbenchProfile::capture(
        "vertical-tabs".into(),
        "Vertical tabs".into(),
        &current,
        vec![],
    )
    .unwrap();
    assert_eq!(captured.settings["verticalTabs"], json!(true));
    assert_eq!(captured.settings["verticalTabsCollapsed"], json!(true));
    assert_eq!(captured.settings["verticalTabsWidth"], json!(148));
    let mut profiles = WorkbenchProfiles::default();
    profiles.upsert(captured).unwrap();
    let exported = profiles.export("vertical-tabs").unwrap();
    let mut imported = WorkbenchProfiles::default();
    let id = imported.import(&exported).unwrap();
    imported.activate(Some(&id)).unwrap();
    let applied = imported.apply(&current).unwrap();
    assert!(applied.settings.bool("verticalTabs"));
    assert!(applied.settings.bool("verticalTabsCollapsed"));
    assert_eq!(applied.settings.number("verticalTabsWidth"), 148.);
    assert!(!applied.settings.bool("enableMultiWindow"));
    imported.activate(None).unwrap();
    let restored = imported.apply(&applied.settings).unwrap();
    assert!(!restored.settings.bool("verticalTabs"));
    assert!(!restored.settings.bool("verticalTabsCollapsed"));
    assert!(!restored.settings.bool("enableMultiWindow"));
}

fn sidebar_package() -> PluginPackage {
    let mut package = PluginPackage::parse(include_bytes!(
        "../../../plugins/sidebar-customizer/aether-plugin.json"
    ))
    .unwrap();
    package.id = "example.layout".into();
    package
}

fn set_sidebar_layout(settings: &mut Settings, layout: SidebarLayout) {
    let mut registry = PluginRegistry::from_settings(settings);
    if registry.packages.is_empty() {
        registry.install(sidebar_package()).unwrap();
    }
    registry.configure("example.layout", layout).unwrap();
    registry.activate(Some("example.layout")).unwrap();
    settings
        .set("plugins", serde_json::to_value(registry).unwrap())
        .unwrap();
}

fn layout_a() -> SidebarLayout {
    SidebarLayout {
        section_order: vec![Section::Devices, Section::Favorites],
        hidden_items: vec!["downloads".into()],
        ..Default::default()
    }
}

fn layout_b() -> SidebarLayout {
    SidebarLayout {
        section_order: vec![Section::Tags, Section::Favorites],
        hidden_items: vec!["desktop".into()],
        ..Default::default()
    }
}

#[test]
fn switching_saved_profiles_restores_each_sidebar_layout_in_the_store_transaction() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("sidebar-profiles.sqlite3");
    let store = Store::open(&path).unwrap();
    let mut settings = store.load_settings().unwrap();
    set_sidebar_layout(&mut settings, layout_a());
    let settings = store.save_settings(&settings, settings.revision).unwrap();
    let mut profiles = store.load_workbench_profiles().unwrap();
    profiles
        .upsert(
            WorkbenchProfile::capture("layout-a".into(), "Layout A".into(), &settings, vec![])
                .unwrap(),
        )
        .unwrap();
    let mut profiles = store
        .save_workbench_profiles(&profiles, profiles.revision)
        .unwrap();

    let mut settings = settings;
    set_sidebar_layout(&mut settings, layout_b());
    let settings = store.save_settings(&settings, settings.revision).unwrap();
    profiles
        .upsert(
            WorkbenchProfile::capture("layout-b".into(), "Layout B".into(), &settings, vec![])
                .unwrap(),
        )
        .unwrap();
    let profiles = store
        .save_workbench_profiles(&profiles, profiles.revision)
        .unwrap();
    let (profiles, applied) = store
        .apply_workbench_profile(Some("layout-a"), profiles.revision, settings.revision)
        .unwrap();
    assert_eq!(
        PluginRegistry::from_settings(&applied.settings).active_layout(),
        Some(&layout_a()),
        "applying A kept the latest shared configuration B"
    );
    assert_eq!(
        PluginRegistry::from_settings(&store.load_settings().unwrap()).active_layout(),
        Some(&layout_a())
    );
    let (_, applied) = store
        .apply_workbench_profile(
            Some("layout-b"),
            profiles.revision,
            applied.settings.revision,
        )
        .unwrap();
    assert_eq!(
        PluginRegistry::from_settings(&applied.settings).active_layout(),
        Some(&layout_b())
    );

    drop(store);
    let reopened = Store::open(&path).unwrap();
    let profiles = reopened.load_workbench_profiles().unwrap();
    let settings = reopened.load_settings().unwrap();
    let (_, applied) = reopened
        .apply_workbench_profile(Some("layout-a"), profiles.revision, settings.revision)
        .unwrap();
    assert_eq!(
        PluginRegistry::from_settings(&applied.settings).active_layout(),
        Some(&layout_a()),
        "reopening lost the saved sidebar snapshot"
    );
}

#[test]
fn exported_profile_restores_sidebar_overrides_in_an_independent_store() {
    let mut source_settings = Settings::default();
    set_sidebar_layout(&mut source_settings, layout_a());
    let mut source = WorkbenchProfiles::default();
    source
        .upsert(
            WorkbenchProfile::capture(
                "shared-layout".into(),
                "Shared layout".into(),
                &source_settings,
                vec![],
            )
            .unwrap(),
        )
        .unwrap();
    let exported = source.export("shared-layout").unwrap();

    let target = Store::open_memory().unwrap();
    let mut settings = target.load_settings().unwrap();
    set_sidebar_layout(&mut settings, layout_b());
    let mut target_registry = PluginRegistry::from_settings(&settings);
    target_registry.packages[0].version = "9.0.0".into();
    target_registry.packages[0].name = "Independently installed layout".into();
    settings
        .set("plugins", serde_json::to_value(target_registry).unwrap())
        .unwrap();
    let target_packages = PluginRegistry::from_settings(&settings).packages;
    let settings = target.save_settings(&settings, settings.revision).unwrap();
    let mut profiles = target.load_workbench_profiles().unwrap();
    let id = profiles.import(&exported).unwrap();
    let profiles = target
        .save_workbench_profiles(&profiles, profiles.revision)
        .unwrap();
    let (_, applied) = target
        .apply_workbench_profile(Some(&id), profiles.revision, settings.revision)
        .unwrap();
    let registry = PluginRegistry::from_settings(&applied.settings);
    assert_eq!(
        registry.active_layout(),
        Some(&layout_a()),
        "profile export omitted its sidebar overrides"
    );
    assert_eq!(
        registry.packages, target_packages,
        "profile replaced installed package data"
    );
    assert!(
        registry.bundled.is_empty(),
        "profile carried package provenance"
    );
    assert!(target.load_code_plugins().unwrap().installed.is_empty());
}

#[test]
fn legacy_profiles_without_layout_snapshots_keep_the_existing_configuration() {
    let mut profiles = WorkbenchProfiles::default();
    profiles.upsert(profile()).unwrap();
    let mut legacy: serde_json::Value =
        serde_json::from_slice(&profiles.export("writing").unwrap()).unwrap();
    legacy["profile"]
        .as_object_mut()
        .unwrap()
        .remove("sidebarLayout");
    let mut imported = WorkbenchProfiles::default();
    imported
        .import(&serde_json::to_vec(&legacy).unwrap())
        .unwrap();
    imported.activate(Some("writing")).unwrap();
    assert!(imported.profiles[0].sidebar_layout.is_none());
    let mut current = Settings::default();
    set_sidebar_layout(&mut current, layout_b());
    let applied = imported.apply(&current).unwrap();
    assert_eq!(
        PluginRegistry::from_settings(&applied.settings).active_layout(),
        Some(&layout_b())
    );
}

#[test]
fn sidebar_snapshots_validate_before_import_and_require_a_sidebar_id() {
    let mut profiles = WorkbenchProfiles::default();
    profiles.upsert(profile()).unwrap();
    let before = profiles.clone();
    for kind in 0..3 {
        let mut bad = profile();
        bad.sidebar_layout = Some(layout_a());
        match kind {
            0 => bad.sidebar = None,
            1 => bad
                .sidebar_layout
                .as_mut()
                .unwrap()
                .section_order
                .push(Section::Devices),
            _ => bad
                .sidebar_layout
                .as_mut()
                .unwrap()
                .hidden_items
                .push("downloads".into()),
        }
        let document = json!({"schemaVersion": 1, "profile": bad});
        assert!(
            profiles
                .import(&serde_json::to_vec(&document).unwrap())
                .is_err(),
            "accepted invalid sidebar snapshot {kind}"
        );
        assert_eq!(profiles, before, "failed import modified profile state");
    }
}

#[test]
fn missing_sidebar_retains_snapshot_until_install_and_default_stays_available() {
    let mut source = Settings::default();
    set_sidebar_layout(&mut source, layout_a());
    let mut profiles = WorkbenchProfiles::default();
    profiles
        .upsert(
            WorkbenchProfile::capture("portable".into(), "Portable".into(), &source, vec![])
                .unwrap(),
        )
        .unwrap();
    profiles.activate(Some("portable")).unwrap();
    let missing = profiles.apply(&Settings::default()).unwrap();
    let registry = PluginRegistry::from_settings(&missing.settings);
    assert_eq!(missing.missing_plugins, ["example.layout"]);
    assert!(registry.packages.is_empty() && registry.active.is_none());
    assert!(
        registry.configurations.is_empty(),
        "missing package created an orphan configuration"
    );
    assert_eq!(profiles.profiles[0].sidebar_layout, Some(layout_a()));

    let mut installed = missing.settings;
    set_sidebar_layout(&mut installed, layout_b());
    let restored = profiles.apply(&installed).unwrap();
    assert_eq!(
        PluginRegistry::from_settings(&restored.settings).active_layout(),
        Some(&layout_a())
    );
    profiles.activate(None).unwrap();
    assert!(
        PluginRegistry::from_settings(&profiles.apply(&restored.settings).unwrap().settings)
            .active
            .is_none()
    );
}

#[test]
fn captured_package_default_is_a_snapshot_even_without_an_existing_override() {
    let mut current = Settings::default();
    let mut registry = PluginRegistry::default();
    let package = sidebar_package();
    let expected = package.contributes.sidebar.clone();
    registry.install(package).unwrap();
    registry.activate(Some("example.layout")).unwrap();
    current
        .set("plugins", serde_json::to_value(registry).unwrap())
        .unwrap();
    let captured = WorkbenchProfile::capture(
        "default-layout".into(),
        "Default layout".into(),
        &current,
        vec![],
    )
    .unwrap();
    assert_eq!(captured.sidebar_layout, Some(expected.clone()));
    let mut profiles = WorkbenchProfiles::default();
    profiles.upsert(captured).unwrap();
    profiles.activate(Some("default-layout")).unwrap();
    set_sidebar_layout(&mut current, layout_b());
    assert_eq!(
        PluginRegistry::from_settings(&profiles.apply(&current).unwrap().settings).active_layout(),
        Some(&expected)
    );
}

#[test]
fn failed_profile_save_rolls_back_the_sidebar_snapshot_and_settings_together() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("atomic-sidebar.sqlite3");
    let store = Store::open(&path).unwrap();
    let mut settings = store.load_settings().unwrap();
    set_sidebar_layout(&mut settings, layout_a());
    let mut profiles = store.load_workbench_profiles().unwrap();
    profiles
        .upsert(
            WorkbenchProfile::capture(
                "atomic-layout".into(),
                "Atomic layout".into(),
                &settings,
                vec![],
            )
            .unwrap(),
        )
        .unwrap();
    let profiles = store
        .save_workbench_profiles(&profiles, profiles.revision)
        .unwrap();
    set_sidebar_layout(&mut settings, layout_b());
    let settings = store.save_settings(&settings, settings.revision).unwrap();
    let database = rusqlite::Connection::open(path).unwrap();
    database.execute_batch("CREATE TRIGGER fail_profile_save BEFORE UPDATE ON workbench_profiles BEGIN SELECT RAISE(ABORT,'injected failure'); END;").unwrap();
    assert!(
        store
            .apply_workbench_profile(Some("atomic-layout"), profiles.revision, settings.revision)
            .is_err()
    );
    assert_eq!(store.load_workbench_profiles().unwrap(), profiles);
    let unchanged = store.load_settings().unwrap();
    assert_eq!(unchanged.revision, settings.revision);
    assert_eq!(
        unchanged.values, settings.values,
        "failed profile save committed sidebar changes"
    );
    database
        .execute_batch("DROP TRIGGER fail_profile_save;")
        .unwrap();
    let (_, applied) = store
        .apply_workbench_profile(Some("atomic-layout"), profiles.revision, settings.revision)
        .unwrap();
    assert_eq!(
        PluginRegistry::from_settings(&applied.settings).active_layout(),
        Some(&layout_a())
    );
}

#[test]
fn switching_profiles_resets_previous_overrides_and_default_remains_available() {
    let mut settings = Settings::default();
    settings.set("fontSize", json!(20)).unwrap();
    settings.set("showHiddenFiles", json!(true)).unwrap();
    let mut layouts = PluginRegistry::default();
    let mut package = PluginPackage::parse(include_bytes!(
        "../../../plugins/sidebar-customizer/aether-plugin.json"
    ))
    .unwrap();
    package.id = "example.layout".into();
    layouts.install(package).unwrap();
    settings
        .set("plugins", serde_json::to_value(&layouts).unwrap())
        .unwrap();
    let mut profiles = WorkbenchProfiles::default();
    profiles.upsert(profile()).unwrap();
    profiles.activate(Some("writing")).unwrap();
    let applied = profiles.apply(&settings).unwrap();
    assert_eq!(applied.settings.string("mode"), "dark");
    assert_eq!(applied.settings.number("fontSize"), 18.);
    assert!(applied.settings.bool("showPreviewPanel"));
    assert!(
        applied.settings.bool("showHiddenFiles"),
        "non-profile preferences must stay unchanged"
    );
    assert_eq!(
        PluginRegistry::from_settings(&applied.settings)
            .active
            .as_deref(),
        Some("example.layout")
    );
    assert!(applied.missing_plugins.is_empty());
    assert_eq!(applied.command_order, profile().command_order);
    profiles.activate(None).unwrap();
    let restored = profiles.apply(&applied.settings).unwrap();
    assert_eq!(
        restored.settings.number("fontSize"),
        Settings::default().number("fontSize")
    );
    assert_eq!(
        restored.settings.string("mode"),
        Settings::default().string("mode")
    );
    assert!(!restored.settings.bool("showPreviewPanel"));
    assert!(restored.settings.bool("showHiddenFiles"));
    assert!(
        PluginRegistry::from_settings(&restored.settings)
            .active
            .is_none()
    );
    assert!(restored.command_order.is_empty());
}

#[test]
fn missing_layout_is_diagnostic_and_does_not_prevent_default_recovery() {
    let mut profiles = WorkbenchProfiles::default();
    profiles.upsert(profile()).unwrap();
    profiles.activate(Some("writing")).unwrap();
    let applied = profiles.apply(&Settings::default()).unwrap();
    assert_eq!(applied.missing_plugins, ["example.layout"]);
    assert_eq!(applied.settings.string("mode"), "dark");
    assert!(
        PluginRegistry::from_settings(&applied.settings)
            .active
            .is_none()
    );
    profiles.remove("writing").unwrap();
    assert!(profiles.active.is_none());
    assert!(
        profiles
            .apply(&applied.settings)
            .unwrap()
            .missing_plugins
            .is_empty()
    );
}

#[test]
fn profile_import_and_export_only_carry_validated_workbench_configuration() {
    let mut profiles = WorkbenchProfiles::default();
    profiles.upsert(profile()).unwrap();
    let exported = profiles.export("writing").unwrap();
    let mut imported = WorkbenchProfiles::default();
    assert_eq!(imported.import(&exported).unwrap(), "writing");
    assert_eq!(profiles, imported);
    for (field, value) in [
        ("plugins", json!({})),
        ("aiProviders", json!([])),
        ("defaultHomePath", json!("/tmp")),
        ("terminalScripts", json!([])),
        ("enabled", json!(true)),
        ("fontSize", json!(999)),
        ("sidebarWidth", json!(200)),
        ("showHiddenFiles", json!(true)),
    ] {
        let mut bad = profile();
        bad.settings.insert(field.into(), value);
        assert!(profiles.upsert(bad).is_err(), "accepted {field}");
    }
    let mut bad: serde_json::Value = serde_json::from_slice(&exported).unwrap();
    bad["profile"]["granted"] = json!(["selected-files.read"]);
    assert!(imported.import(&serde_json::to_vec(&bad).unwrap()).is_err());
    assert_eq!(profiles, imported);
    let mut future: serde_json::Value = serde_json::from_slice(&exported).unwrap();
    future["schemaVersion"] = json!(99);
    assert!(
        imported
            .import(&serde_json::to_vec(&future).unwrap())
            .is_err()
    );
}

#[test]
fn capture_reads_only_safe_preferences_and_not_navigation_or_installed_code() {
    let mut settings = Settings::default();
    settings.set("fontSize", json!(18)).unwrap();
    settings.set("defaultHomePath", json!("/tmp")).unwrap();
    let profile =
        WorkbenchProfile::capture("captured".into(), "Captured".into(), &settings, vec![]).unwrap();
    assert_eq!(profile.settings["fontSize"], 18);
    for key in [
        "plugins",
        "aiProviders",
        "terminalScripts",
        "defaultHomePath",
        "showHiddenFiles",
    ] {
        assert!(profile.settings.get(key).is_none(), "captured {key}");
    }
    profile.validate().unwrap();
}

#[test]
fn workbench_preserves_disabled_wallpaper_and_legacy_profiles_keep_wallpaper_enabled() {
    let mut settings = Settings::default();
    settings
        .set("wallpaperUrl", json!("/tmp/wallpaper.png"))
        .unwrap();
    settings.set("wallpaperBlur", json!(50)).unwrap();
    settings.set("wallpaperEnabled", json!(false)).unwrap();
    let mut profiles = WorkbenchProfiles::default();
    profiles
        .upsert(
            WorkbenchProfile::capture("wallpaper".into(), "Wallpaper".into(), &settings, vec![])
                .unwrap(),
        )
        .unwrap();
    let bytes = profiles.export("wallpaper").unwrap();
    let mut imported = WorkbenchProfiles::default();
    imported.import(&bytes).unwrap();
    imported.activate(Some("wallpaper")).unwrap();
    let restored = imported.apply(&Settings::default()).unwrap().settings;
    assert!(!restored.bool("wallpaperEnabled"));
    assert_eq!(restored.string("wallpaperUrl"), "/tmp/wallpaper.png");
    assert_eq!(restored.number("wallpaperBlur"), 50.);

    imported.profiles[0].settings.remove("wallpaperEnabled");
    let legacy = imported.apply(&restored).unwrap().settings;
    assert!(legacy.bool("wallpaperEnabled"));
    assert_eq!(legacy.string("wallpaperUrl"), "/tmp/wallpaper.png");
}

#[test]
fn profile_store_has_independent_cas_and_survives_reopen_without_grants_or_packages() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("workbench.sqlite3");
    let store = Store::open(&path).unwrap();
    let mut profiles = store.load_workbench_profiles().unwrap();
    profiles.upsert(profile()).unwrap();
    profiles.activate(Some("writing")).unwrap();
    let saved = store.save_workbench_profiles(&profiles, 0).unwrap();
    assert_eq!(saved.revision, 1);
    assert_eq!(
        store
            .save_workbench_profiles(&profiles, 0)
            .unwrap_err()
            .kind,
        AppErrorKind::Conflict
    );
    let mut invalid = saved.clone();
    invalid.profiles[0]
        .settings
        .insert("codePlugins".into(), json!([]));
    assert!(store.save_workbench_profiles(&invalid, 1).is_err());
    let settings = store.load_settings().unwrap();
    store.save_settings(&settings, settings.revision).unwrap();
    assert!(store.load_code_plugins().unwrap().installed.is_empty());
    drop(store);
    assert_eq!(
        Store::open(&path)
            .unwrap()
            .load_workbench_profiles()
            .unwrap(),
        saved
    );
}

#[test]
fn invalid_profile_identity_shortcuts_commands_and_counts_do_not_replace_valid_state() {
    let mut profiles = WorkbenchProfiles::default();
    profiles.upsert(profile()).unwrap();
    let before = profiles.clone();
    assert!(profiles.activate(Some("missing")).is_err());
    assert!(profiles.remove("missing").is_err());
    assert!(profiles.export("missing").is_err());
    for kind in 0..5 {
        let mut bad = profile();
        match kind {
            0 => bad.id = "../escape".into(),
            1 => bad.name.clear(),
            2 => bad.command_order.push(bad.command_order[0].clone()),
            3 => bad
                .settings
                .insert(
                    "shortcutOverrides".into(),
                    json!({"unknown-command":["cmd-j"]}),
                )
                .map(|_| ())
                .unwrap_or(()),
            _ => bad.command_order.push("../invalid".into()),
        }
        assert!(profiles.upsert(bad).is_err(), "accepted {kind}");
        assert_eq!(profiles, before);
    }
    for index in 1..16 {
        let mut next = profile();
        next.id = format!("workbench-{index}");
        profiles.upsert(next).unwrap();
    }
    let mut overflow = profile();
    overflow.id = "overflow".into();
    assert!(profiles.upsert(overflow).is_err());
}

#[test]
fn applying_workbench_is_one_transaction_with_both_settings_and_profile_cas() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("atomic.sqlite3");
    let store = Store::open(&path).unwrap();
    let mut profiles = store.load_workbench_profiles().unwrap();
    profiles.upsert(profile()).unwrap();
    let saved = store.save_workbench_profiles(&profiles, 0).unwrap();
    assert!(
        store
            .apply_workbench_profile(Some("writing"), 0, 0)
            .is_err()
    );
    assert_eq!(store.load_workbench_profiles().unwrap(), saved);
    assert_eq!(store.load_settings().unwrap().string("mode"), "auto");
    let (active, applied) = store
        .apply_workbench_profile(Some("writing"), 1, 0)
        .unwrap();
    assert_eq!(active.revision, 2);
    assert_eq!(active.active.as_deref(), Some("writing"));
    assert_eq!(applied.settings.revision, 1);
    assert_eq!(applied.settings.string("mode"), "dark");
    assert!(applied.missing_plugins.contains(&"example.layout".into()));
    assert_eq!(
        store.load_settings().unwrap().values,
        applied.settings.values
    );
    assert!(store.apply_workbench_profile(None, 2, 0).is_err());
    assert_eq!(store.load_workbench_profiles().unwrap(), active);
    assert_eq!(store.load_settings().unwrap().string("mode"), "dark");
    let database = rusqlite::Connection::open(path).unwrap();
    database.execute_batch("CREATE TRIGGER fail_sidebar_save BEFORE UPDATE ON plugin_registry BEGIN SELECT RAISE(ABORT,'injected failure'); END;").unwrap();
    assert!(store.apply_workbench_profile(None, 2, 1).is_err());
    assert_eq!(store.load_workbench_profiles().unwrap(), active);
    assert_eq!(store.load_settings().unwrap().string("mode"), "dark");
    database
        .execute_batch("DROP TRIGGER fail_sidebar_save;")
        .unwrap();
    let (default, restored) = store.apply_workbench_profile(None, 2, 1).unwrap();
    assert_eq!(default.revision, 3);
    assert!(default.active.is_none());
    assert_eq!(restored.settings.string("mode"), "auto");
    assert_eq!(restored.settings.revision, 2);
}

#[test]
fn store_application_reports_absent_command_packages_without_installing_or_granting_them() {
    let store = Store::open_memory().unwrap();
    let mut profiles = store.load_workbench_profiles().unwrap();
    let mut profile = profile();
    profile.sidebar = None;
    profiles.upsert(profile).unwrap();
    store.save_workbench_profiles(&profiles, 0).unwrap();
    let (_, applied) = store
        .apply_workbench_profile(Some("writing"), 1, 0)
        .unwrap();
    assert_eq!(applied.missing_plugins, ["example.checksum"]);
    assert!(store.load_code_plugins().unwrap().installed.is_empty());
}

#[test]
fn command_diagnostics_follow_saved_order_without_changing_permissions_or_profile_bytes() {
    use aether_core::{plugins::PluginSource, workbench::WorkbenchCommandStatus::*};
    use aether_plugin_protocol::PluginManifest;
    let store = Store::open_memory().unwrap();
    let mut registry = store.load_code_plugins().unwrap();
    let data = PluginManifest::parse_json(include_bytes!(
        "../../../examples/plugin-data-preview/aether-plugin.json"
    ))
    .unwrap();
    let checksum = PluginManifest::parse_json(include_bytes!(
        "../../../examples/plugin-checksum/aether-plugin.json"
    ))
    .unwrap();
    registry
        .install(data.clone(), "a".repeat(64), PluginSource::Local)
        .unwrap();
    registry.grant(&data.id, data.capabilities.clone()).unwrap();
    registry.set_enabled(&data.id, true).unwrap();
    registry
        .install(checksum.clone(), "b".repeat(64), PluginSource::Official)
        .unwrap();
    let registry = store.save_code_plugins(&registry, 0).unwrap();
    let mut profile = profile();
    profile.command_order = [
        "example.checksum:calculate",
        "example.absent:first",
        "example.data-preview:preview-data",
        "example.data-preview:data-table",
        "example.absent:second",
        "legacy-entry",
    ]
    .map(str::to_owned)
    .into();
    let order = profile.command_order.clone();
    let mut profiles = store.load_workbench_profiles().unwrap();
    profiles.upsert(profile).unwrap();
    let before = profiles.export("writing").unwrap();
    let saved = store.save_workbench_profiles(&profiles, 0).unwrap();
    let (active, applied) = store
        .apply_workbench_profile(Some("writing"), saved.revision, 0)
        .unwrap();
    assert_eq!(applied.command_order, order);
    assert_eq!(
        applied.missing_plugins,
        ["example.layout", "example.absent"]
    );
    assert_eq!(active.export("writing").unwrap(), before);
    assert_eq!(store.load_code_plugins().unwrap(), registry);
    assert_eq!(
        applied
            .command_diagnostics
            .iter()
            .map(|item| &item.command_id)
            .collect::<Vec<_>>(),
        order.iter().collect::<Vec<_>>()
    );
    assert_eq!(
        applied
            .command_diagnostics
            .iter()
            .map(|item| item.status.clone())
            .collect::<Vec<_>>(),
        [
            Disabled,
            MissingPlugin {
                plugin_id: "example.absent".into()
            },
            Ready {
                effective_id: "example.data-preview:preview-data".into()
            },
            MissingCommand,
            MissingPlugin {
                plugin_id: "example.absent".into()
            },
            MissingCommand,
        ]
    );

    let mut enabled = registry.clone();
    enabled.grant(&checksum.id, checksum.capabilities).unwrap();
    enabled.set_enabled(&checksum.id, true).unwrap();
    let enabled = store
        .save_code_plugins(&enabled, registry.revision)
        .unwrap();
    let (reapplied, next) = store
        .apply_workbench_profile(Some("writing"), active.revision, applied.settings.revision)
        .unwrap();
    assert_eq!(
        next.command_diagnostics[0].status,
        Ready {
            effective_id: order[0].clone()
        }
    );
    assert_eq!(next.command_order, order);
    assert_eq!(store.load_code_plugins().unwrap(), enabled);
    let (_, default) = store
        .apply_workbench_profile(None, reapplied.revision, next.settings.revision)
        .unwrap();
    assert!(default.command_diagnostics.is_empty());
}

#[test]
fn command_diagnostics_follow_approved_overrides_but_keep_the_requested_identity() {
    use aether_core::{
        plugins::{CodePluginRegistry, PluginSource},
        workbench::{WorkbenchCommandStatus::*, command_diagnostics},
    };
    use aether_plugin_protocol::{ContributionKind, ContributionRef, PluginManifest};
    let mut registry = CodePluginRegistry::default();
    let mut manifest = PluginManifest::parse_json(include_bytes!(
        "../../../examples/plugin-checksum/aether-plugin.json"
    ))
    .unwrap();
    let target = ContributionRef {
        kind: ContributionKind::Command,
        plugin_id: manifest.id.clone(),
        contribution_id: "calculate".into(),
    };
    let mut replacement = target.clone();
    replacement.plugin_id = "example.override".into();
    for hash in ["d", "e"] {
        registry
            .install(manifest.clone(), hash.repeat(64), PluginSource::Local)
            .unwrap();
        registry
            .grant(&manifest.id, manifest.capabilities.clone())
            .unwrap();
        registry.set_enabled(&manifest.id, true).unwrap();
        manifest.id = replacement.plugin_id.clone();
        manifest.manifest_version = 2;
        manifest.contributes.commands[0].replaces = vec![target.clone()];
    }
    registry.bind_override(&target, &replacement).unwrap();
    let order = ["example.checksum:calculate".to_owned()];
    let diagnostics = command_diagnostics(&order, &registry);
    assert_eq!(diagnostics[0].command_id, order[0]);
    assert_eq!(
        diagnostics[0].status,
        Ready {
            effective_id: "example.override:calculate".into()
        }
    );
    registry.set_enabled(&replacement.plugin_id, false).unwrap();
    assert_eq!(
        command_diagnostics(&order, &registry)[0].status,
        Ready {
            effective_id: order[0].clone()
        }
    );
    registry.set_enabled(&target.plugin_id, false).unwrap();
    assert_eq!(command_diagnostics(&order, &registry)[0].status, Disabled);
}
