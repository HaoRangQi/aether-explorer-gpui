use aether_core::{
    Settings, Store,
    settings::toolbar::{ToolbarItem, ToolbarLayout},
    workbench::{WorkbenchProfile, WorkbenchProfiles},
};
use serde_json::json;

#[test]
fn toolbar_layout_uses_existing_store_and_public_import() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("toolbar.sqlite3");
    let store = Store::open(&path).unwrap();
    let mut settings = store.load_settings().unwrap();
    let layout = json!({"order":["refresh","plugins"],"hidden":["ai-assistant","share"]});
    settings.set("toolbarLayout", layout.clone()).unwrap();
    let saved = store.save_settings(&settings, settings.revision).unwrap();
    assert_eq!(saved.values["toolbarLayout"], layout);
    assert!(store.save_settings(&settings, settings.revision).is_err());
    let exported = store.export_public().unwrap();
    let (imported, warnings) = Settings::from_legacy(&exported["settings"]).unwrap();
    assert!(
        !warnings
            .iter()
            .any(|warning| warning.contains("toolbarLayout")),
        "{warnings:?}"
    );
    assert_eq!(imported.values["toolbarLayout"], layout);
    let backup = directory.path().join("toolbar-backup.json");
    std::fs::write(&backup, serde_json::to_vec(&exported).unwrap()).unwrap();
    let target = Store::open_memory().unwrap();
    let plan = aether_core::import::inspect_import(&target, &[backup]).unwrap();
    assert_eq!(plan.settings_preview().values["toolbarLayout"], layout);
    aether_core::import::commit_import(&target, plan.confirm()).unwrap();
    assert_eq!(
        target.load_settings().unwrap().values["toolbarLayout"],
        layout
    );
    drop(store);
    assert_eq!(
        Store::open(&path).unwrap().load_settings().unwrap().values["toolbarLayout"],
        layout
    );
}

#[test]
fn invalid_toolbar_layout_is_rejected_atomically() {
    for layout in [
        json!(null),
        json!([]),
        json!({"order":null}),
        json!({"order":["refresh","refresh"]}),
        json!({"hidden":["plugins","plugins"]}),
        json!({"order":["made-up"]}),
        json!({"hidden":["made-up"]}),
        json!({"hidden":[1]}),
        json!({"order":[],"unknown":true}),
    ] {
        let mut settings = Settings::default();
        let before = settings.values.clone();
        assert!(
            settings.set("toolbarLayout", layout.clone()).is_err(),
            "{layout}"
        );
        assert_eq!(settings.values, before);
        assert!(Settings::from_legacy(&json!({"toolbarLayout":layout})).is_err());
    }
}

#[test]
fn workbench_captures_toolbar_and_old_profile_restores_default() {
    let mut current = Settings::default();
    let layout = json!({"order":["refresh"],"hidden":["more"]});
    current.set("toolbarLayout", layout.clone()).unwrap();
    let profile =
        WorkbenchProfile::capture("toolbar".into(), "Toolbar".into(), &current, vec![]).unwrap();
    assert_eq!(profile.settings["toolbarLayout"], layout);
    let mut profiles = WorkbenchProfiles::default();
    profiles.upsert(profile).unwrap();
    profiles.activate(Some("toolbar")).unwrap();
    let applied = profiles.apply(&Settings::default()).unwrap();
    assert_eq!(applied.settings.values["toolbarLayout"], layout);
    let old = WorkbenchProfile::capture("old".into(), "Old".into(), &Settings::default(), vec![])
        .unwrap();
    let mut old = old;
    old.settings.remove("toolbarLayout");
    profiles.upsert(old).unwrap();
    profiles.activate(Some("old")).unwrap();
    let applied = profiles.apply(&current).unwrap();
    assert_eq!(
        applied.settings.values["toolbarLayout"],
        Settings::default().values["toolbarLayout"]
    );
}

#[test]
fn essentials_preserve_all_tools_and_existing_explicit_layouts() {
    let saved = Settings::from_legacy(&json!({"toolbarLayout":{"order":[], "hidden":[]}}))
        .unwrap()
        .0;
    assert_eq!(
        ToolbarLayout::from_settings(&saved).visible(),
        ToolbarItem::ALL
    );
    for settings in [
        Settings::default(),
        Settings::from_legacy(&json!({})).unwrap().0,
    ] {
        let layout = ToolbarLayout::from_settings(&settings);
        assert_eq!(layout, ToolbarLayout::essentials());
        assert_eq!(layout.visible().len(), 10);
        use ToolbarItem::*;
        assert_eq!(layout.overflow(), [Plugins, Tags, HiddenFiles, NewTab]);
        assert_eq!(layout.ordered(), ToolbarItem::ALL);
        for item in ToolbarItem::ALL {
            assert_eq!(serde_json::to_value(item).unwrap(), item.id());
        }
    }
}

#[test]
fn partial_order_appends_remaining_items_and_hiding_preserves_position() {
    let mut layout =
        ToolbarLayout::from_value(&json!({"order":["refresh","plugins"],"hidden":["plugins"]}))
            .unwrap();
    assert_eq!(layout.visible()[0], ToolbarItem::Refresh);
    assert_eq!(layout.visible()[1], ToolbarItem::QuickJump);
    assert_eq!(layout.visible().len(), 13);
    layout.hidden.clear();
    assert_eq!(layout.visible()[1], ToolbarItem::Plugins);
    assert_eq!(layout.visible().len(), 14);
    layout.hidden = ToolbarItem::ALL.to_vec();
    assert_eq!(layout.visible(), [ToolbarItem::More]);
    assert_eq!(layout.ordered().len(), 14);
    let overflow = layout.overflow();
    assert_eq!(overflow.len(), 13);
    assert_eq!(overflow[0], ToolbarItem::Refresh);
    assert_eq!(overflow[1], ToolbarItem::Plugins);
    assert!(!overflow.contains(&ToolbarItem::More));
}

#[test]
fn legacy_hidden_more_is_always_visible_without_rewriting_the_saved_layout() {
    let value = json!({"order":["more","refresh"],"hidden":["more","quick-jump"]});
    let mut settings = Settings::default();
    settings.set("toolbarLayout", value.clone()).unwrap();
    let layout = ToolbarLayout::from_settings(&settings);
    assert_eq!(layout.visible()[0], ToolbarItem::More);
    assert!(!layout.visible().contains(&ToolbarItem::QuickJump));
    assert_eq!(layout.overflow(), [ToolbarItem::QuickJump]);
    assert_eq!(settings.values["toolbarLayout"], value);
    let (imported, warnings) = Settings::from_legacy(&json!({"toolbarLayout":value})).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(
        ToolbarLayout::from_settings(&imported).visible(),
        layout.visible()
    );
}

#[test]
fn visible_and_overflow_partition_the_saved_order_and_reshowing_removes_the_overflow_item() {
    let mut layout = ToolbarLayout::from_value(&json!({
        "order":["sort","tasks","more","quick-jump"],
        "hidden":["tasks","quick-jump","more","refresh"]
    }))
    .unwrap();
    assert_eq!(
        layout.overflow(),
        [
            ToolbarItem::Tasks,
            ToolbarItem::QuickJump,
            ToolbarItem::Refresh
        ]
    );
    for item in ToolbarItem::ALL {
        assert_ne!(
            layout.visible().contains(&item),
            layout.overflow().contains(&item)
        );
    }
    layout.hidden.retain(|item| *item != ToolbarItem::Tasks);
    assert_eq!(layout.visible()[1], ToolbarItem::Tasks);
    assert_eq!(
        layout.overflow(),
        [ToolbarItem::QuickJump, ToolbarItem::Refresh]
    );
}
