use aether_core::transfer::TransferManager;
mod bundled_skins;
pub(crate) mod directory;
mod plugin_execution;
mod settings_visits;
mod task_execution;
use std::sync::Arc;
use tokio::{
    runtime::Runtime,
    sync::{Semaphore, broadcast},
};
/// Process-wide execution resources; facts and task transitions remain owned by core.
pub struct AppServices {
    pub runtime: Runtime,
    pub directory_slots: Arc<Semaphore>,
    pub quick_size_slots: Arc<Semaphore>,
    pub thumbnail_slots: Arc<Semaphore>,
    pub operation_slots: Arc<Semaphore>,
    pub tasks: Arc<TransferManager>,
    pub task_events: broadcast::Sender<()>,
    pub tray_events: broadcast::Sender<()>,
    pub plugin_events: broadcast::Sender<()>,
    pub store: Arc<aether_core::Store>,
    pub plugins: Arc<aether_plugin_runtime::installation::PluginService>,
    pub remote: Arc<aether_core::remote::RemoteService>,
    pub ai: Arc<aether_core::ai::AiService>,
    pub startup_settings: aether_core::Settings,
    pub(crate) bundled_skins: Vec<aether_core::skin_plugins::SkinPackage>,
    pub(crate) settings_visits: settings_visits::SettingsVisits,
    pub recovered_operations: usize,
    pub thumbnails: aether_platform::thumbnails::ThumbnailService,
    pub watcher: aether_platform::watcher::WatchService,
}
impl AppServices {
    pub fn new(paths: &aether_platform::AppPaths) -> anyhow::Result<Arc<Self>> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .enable_all()
            .build()?;
        let paths = paths.clone();
        let plugin_root = paths.data.join("plugins");
        // Complete startup on a worker before opening a window.
        let (store, watcher, thumbnails, startup_settings, recovered_operations, settings_visits) =
            runtime.block_on(runtime.spawn_blocking(move || -> anyhow::Result<_> {
                #[cfg(target_os = "macos")]
                paths.ensure_profile()?;
                #[cfg(not(target_os = "macos"))]
                paths.ensure()?;
                let store = Arc::new(aether_core::Store::open(&paths.database)?);
                let (settings, skins) = bundled_skins::load(&store, &std::env::current_exe()?)?;
                let recovered = store.recover_interrupted_operations()?.len();
                store.purge_history(
                    settings.number("aiOpsHistoryRetentionDays") as u32,
                    settings.number("maxHistorySessions") as usize,
                )?;
                Ok((
                    store,
                    aether_platform::watcher::WatchService::new()?,
                    aether_platform::thumbnails::ThumbnailService::new(
                        paths.cache.join("thumbnails"),
                    )?,
                    (settings, skins),
                    recovered,
                    settings_visits::SettingsVisits::load(paths.cache),
                ))
            }))??;
        let (startup_settings, bundled_skins) = startup_settings;
        let secrets = Arc::new(aether_platform::NativeSecretStore);
        let (task_events, _) = broadcast::channel(32);
        let (tray_events, _) = broadcast::channel(16);
        let (plugin_events, _) = broadcast::channel(16);
        let plugins = Arc::new(aether_plugin_runtime::installation::PluginService::new(
            store.clone(),
            plugin_root,
            aether_plugin_runtime::invocation::helper_next_to(&std::env::current_exe()?),
        ));
        let remote = Arc::new(
            aether_core::remote::RemoteService::new(store.clone(), secrets.clone())
                .with_visibility(plugins.clone()),
        );
        let ai = Arc::new(aether_core::ai::AiService::with_codec(
            store.clone(),
            secrets,
            plugins.clone(),
        ));
        Ok(Arc::new(Self {
            settings_visits,
            runtime,
            startup_settings,
            bundled_skins,
            recovered_operations,
            thumbnails,
            store,
            plugins,
            remote,
            ai,
            watcher,
            directory_slots: Arc::new(Semaphore::new(4)),
            quick_size_slots: Arc::new(Semaphore::new(1)),
            thumbnail_slots: Arc::new(Semaphore::new(4)),
            operation_slots: Arc::new(Semaphore::new(2)),
            tasks: Arc::new(TransferManager::new()),
            task_events,
            tray_events,
            plugin_events,
        }))
    }
}

thread_local! {
    static CLIPBOARD:std::rc::Rc<std::cell::RefCell<aether_platform::clipboard::FileClipboard>>=std::rc::Rc::new(std::cell::RefCell::new({
        #[cfg(feature = "visual-test")]
        if std::env::args_os().any(|arg| arg == "--ui-smoke") {
            aether_platform::clipboard::FileClipboard::named(format!("com.aether.explorer.gpui.smoke.{}", std::process::id()))
        } else { aether_platform::clipboard::FileClipboard::new() }
        #[cfg(not(feature = "visual-test"))]
        aether_platform::clipboard::FileClipboard::new()
    }));
}
pub fn clipboard() -> std::rc::Rc<std::cell::RefCell<aether_platform::clipboard::FileClipboard>> {
    CLIPBOARD.with(Clone::clone)
}

pub struct SharedServices(pub Arc<AppServices>);
impl gpui_kit::Global for SharedServices {}

#[cfg(test)]
mod tests {
    use super::AppServices;
    use aether_core::{
        finder_plugins::FinderServiceRegistry,
        icon_plugins::IconRegistry,
        language_plugins,
        material_plugins::{MaterialPackage, MaterialRegistry, OFFICIAL_TOOLBAR_GLASS_ID},
        menu_plugins::MenuRegistry,
        plugins::PluginRegistry,
        theme_plugins::ThemeRegistry,
    };
    use aether_platform::AppPaths;

    #[test]
    fn fresh_profile_starts_without_plugins_and_preserves_explicit_choices() -> anyhow::Result<()> {
        let home = tempfile::tempdir()?;
        let paths = AppPaths::from_home(home.path());
        let mut services = AppServices::new(&paths)?;
        let settings = &services.startup_settings;
        assert_eq!(settings.revision, 0);
        assert!(PluginRegistry::from_settings(settings).packages.is_empty());
        assert!(ThemeRegistry::from_settings(settings).packages.is_empty());
        assert!(
            MaterialRegistry::from_settings(settings)
                .packages
                .is_empty()
        );
        assert!(MenuRegistry::from_settings(settings).packages.is_empty());
        assert!(IconRegistry::from_settings(settings).packages.is_empty());
        assert!(
            FinderServiceRegistry::from_settings(settings)
                .packages
                .is_empty()
        );
        assert!(language_plugins::options(settings).is_empty());
        assert!(services.store.load_code_plugins()?.installed.is_empty());

        let mut materials = MaterialRegistry::default();
        materials.install(
            MaterialPackage::parse(include_bytes!(
                "../../../../plugins/materials/toolbar-glass.json"
            ))?,
            true,
        )?;
        for enabled in [true, false] {
            materials.set_enabled(OFFICIAL_TOOLBAR_GLASS_ID, enabled)?;
            let mut settings = services.store.load_settings()?;
            settings.set("materialPlugins", serde_json::to_value(&materials)?)?;
            let saved = services.store.save_settings(&settings, settings.revision)?;
            drop(services);
            services = AppServices::new(&paths)?;
            assert_eq!(services.startup_settings.revision, saved.revision);
            assert_eq!(
                MaterialRegistry::from_settings(&services.startup_settings),
                materials
            );
        }
        Ok(())
    }
}
