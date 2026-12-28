use std::collections::BTreeSet;

use aether_core::{
    AppErrorKind, Settings, Store, language_plugins,
    menu_plugins::{MenuRegistry, bundled_package},
    plugins::{
        CodePluginRegistry, OfficialPluginCatalog, OfficialPluginChange, PluginKey, PluginKind,
        PluginSource,
    },
};
use serde_json::json;

fn local_language() -> Settings {
    let mut settings = Settings::default();
    let mut language = language_plugins::bundled_packages()[0].clone();
    language.id = bundled_package().id;
    language_plugins::install(&mut settings, &language, false).unwrap();
    settings
}

fn with_menu(mut settings: Settings, bundled: bool) -> Settings {
    let mut registry = MenuRegistry::default();
    registry.install(bundled_package(), bundled).unwrap();
    settings.set("menuPlugins", json!(registry)).unwrap();
    settings
}

fn catalog() -> OfficialPluginCatalog {
    OfficialPluginCatalog {
        menus: vec![bundled_package()],
        ..Default::default()
    }
}

#[test]
fn bare_id_rejects_ambiguous_installed_plugins() {
    let store = Store::open_memory().unwrap();
    let settings = store
        .save_settings(&with_menu(local_language(), true), 0)
        .unwrap();
    let selected = BTreeSet::from([bundled_package().id]);
    let review = OfficialPluginChange::review_selection(
        &CodePluginRegistry::default(),
        &settings,
        false,
        &selected,
    );
    assert!(
        matches!(review, Err(error) if error.kind == AppErrorKind::Conflict),
        "one checked ID must not disable both a menu and a language"
    );
    assert_eq!(store.load_settings().unwrap().values, settings.values);
}

#[test]
fn bare_id_rejects_ambiguous_catalog_and_installed_plugins() {
    let mut settings = local_language();
    let id = bundled_package().id;
    language_plugins::set_enabled(&mut settings, &id, false).unwrap();
    let review = OfficialPluginChange::review_catalog_selection(
        &CodePluginRegistry::default(),
        &settings,
        &catalog(),
        &BTreeSet::from([id]),
    );
    assert!(
        matches!(review, Err(error) if error.kind == AppErrorKind::Conflict),
        "selecting an official menu must not re-enable a local language"
    );
}

#[test]
fn typed_selection_changes_only_the_requested_registry_and_source() {
    let store = Store::open_memory().unwrap();
    let code = store.load_code_plugins().unwrap();
    let settings = store
        .save_settings(&with_menu(local_language(), true), 0)
        .unwrap();
    let id = bundled_package().id;
    let menu = PluginKey::official(PluginKind::Menu, &id);
    let language = PluginKey::new(PluginKind::Language, PluginSource::Local, &id);
    for key in [
        PluginKey::official(PluginKind::Language, &id),
        PluginKey::official(PluginKind::Code, &id),
    ] {
        assert!(OfficialPluginChange::review_keys(&code, &settings, false, &[key].into()).is_err());
    }
    let disable =
        OfficialPluginChange::review_keys(&code, &settings, false, &[menu.clone()].into()).unwrap();
    assert_eq!(disable.impacts().len(), 1);
    assert_eq!(disable.impacts()[0].key, menu);
    let (_, saved) = store.apply_official_plugin_change(&disable).unwrap();
    assert!(!MenuRegistry::from_settings(&saved).packages[0].enabled);
    assert_eq!(
        language_plugins::options(&saved),
        language_plugins::options(&settings)
    );

    let local =
        OfficialPluginChange::review_keys(&code, &settings, false, &[language.clone()].into())
            .unwrap();
    assert_eq!(
        store.apply_official_plugin_change(&local).unwrap_err().kind,
        AppErrorKind::Conflict
    );
    let local = OfficialPluginChange::review_keys(&code, &saved, false, &[language.clone()].into())
        .unwrap();
    assert_eq!(local.impacts().len(), 1);
    assert_eq!(local.impacts()[0].key, language);
    let (_, disabled) = store.apply_official_plugin_change(&local).unwrap();
    assert_eq!(disabled.values["menuPlugins"], saved.values["menuPlugins"]);
    assert_eq!(language_plugins::options(&disabled)[0]["enabled"], false);

    let all = OfficialPluginChange::review(&code, &disabled, true).unwrap();
    assert_eq!(all.impacts().len(), 1);
    assert_eq!(all.impacts()[0].key, menu);
}

#[test]
fn catalog_install_marks_only_the_new_kind_as_missing() {
    let store = Store::open_memory().unwrap();
    let code = store.load_code_plugins().unwrap();
    let settings = store.save_settings(&local_language(), 0).unwrap();
    let id = bundled_package().id;
    let menu = PluginKey::official(PluginKind::Menu, &id);
    let language = PluginKey::new(PluginKind::Language, PluginSource::Local, &id);
    let plan = OfficialPluginChange::review_catalog_keys(
        &code,
        &settings,
        &catalog(),
        &[language.clone(), menu.clone()].into(),
    )
    .unwrap();
    assert_eq!(plan.impacts().len(), 2);
    assert!(
        plan.impacts()
            .iter()
            .any(|impact| impact.key == menu && impact.before.is_none() && impact.after)
    );
    assert!(
        plan.impacts()
            .iter()
            .any(|impact| impact.key == language && impact.before == Some(true) && impact.after)
    );
    let (_, saved) = store.apply_official_plugin_change(&plan).unwrap();
    assert!(MenuRegistry::from_settings(&saved).packages[0].enabled);
    assert_eq!(
        language_plugins::options(&saved),
        language_plugins::options(&settings)
    );
}

#[test]
fn official_catalog_does_not_claim_a_local_same_kind_package() {
    let settings = with_menu(Settings::default(), false);
    let code = CodePluginRegistry::default();
    let id = bundled_package().id;
    let official = PluginKey::official(PluginKind::Menu, &id);
    let local = PluginKey::new(PluginKind::Menu, PluginSource::Local, &id);
    let review =
        OfficialPluginChange::review_catalog_keys(&code, &settings, &catalog(), &[official].into());
    assert!(matches!(review, Err(error) if error.kind == AppErrorKind::Conflict));
    assert!(
        OfficialPluginChange::review_catalog_selection(&code, &settings, &catalog(), &[id].into())
            .is_err()
    );
    let review = OfficialPluginChange::review_catalog_keys(
        &code,
        &settings,
        &catalog(),
        &[local.clone()].into(),
    )
    .unwrap();
    assert_eq!(review.impacts().len(), 1);
    assert_eq!(review.impacts()[0].key, local);
    assert!(review.declarative_installs().is_empty());
}
