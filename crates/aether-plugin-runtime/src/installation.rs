//! 包内容按摘要不可变存放；安装记录与授权仍只写入 Core Store。
use crate::invocation::Invocation;
use aether_core::{
    AppError, AppErrorKind, CancelToken, Result, Store,
    plugins::{CodePluginRegistry, PluginSource},
};
use aether_plugin_protocol::{Capability, package::PluginBundle};
use std::{
    collections::{HashMap, HashSet},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

pub struct PluginService {
    pub store: Arc<Store>,
    root: PathBuf,
    helper: PathBuf,
    running: Mutex<HashMap<String, CancelToken>>,
    updates: Mutex<()>,
}

impl PluginService {
    pub fn new(store: Arc<Store>, root: PathBuf, helper: PathBuf) -> Self {
        Self {
            store,
            root,
            helper,
            running: Mutex::new(HashMap::new()),
            updates: Mutex::new(()),
        }
    }

    pub fn helper_available(&self) -> bool {
        self.helper.is_file()
    }

    pub fn install(&self, bytes: &[u8], source: PluginSource) -> Result<CodePluginRegistry> {
        let _update = self
            .updates
            .lock()
            .map_err(|_| AppError::internal("Plugin update lock poisoned"))?;
        let bundle = PluginBundle::parse(bytes)
            .map_err(|error| AppError::new(AppErrorKind::InvalidPath, error.to_string()))?;
        let mut registry = self.store.load_code_plugins()?;
        let revision = registry.revision;
        registry.install(bundle.manifest.clone(), bundle.sha256.clone(), source)?;
        std::fs::create_dir_all(&self.root)
            .map_err(|error| AppError::from_io(&error, &self.root))?;
        let destination = self.root.join(&bundle.sha256);
        if !destination.exists() {
            let stage = self.root.join(format!(".install-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir(&stage).map_err(|error| AppError::from_io(&error, &stage))?;
            let result = (|| {
                write_new(&stage.join("plugin.wasm"), &bundle.component)?;
                write_new(&stage.join("package.aether-plugin"), bytes)?;
                std::fs::rename(&stage, &destination)
                    .map_err(|error| AppError::from_io(&error, &destination))
            })();
            if result.is_err() {
                let _ = std::fs::remove_dir_all(&stage);
            }
            result?;
        }
        let result = (|| {
            self.verify(&bundle.sha256, &bundle.manifest)?;
            let mut process = crate::PluginProcess::spawn(
                &self.helper,
                &destination.join("plugin.wasm"),
                &bundle.manifest.id,
                &uuid::Uuid::new_v4().to_string(),
                1,
                Duration::from_secs(30),
            )
            .map_err(|error| {
                AppError::new(
                    AppErrorKind::InvalidPath,
                    format!("Plugin activation check failed: {error}"),
                )
            })?;
            process
                .shutdown(Duration::from_secs(2))
                .map_err(|error| AppError::internal(error.to_string()))?;
            self.store.save_code_plugins(&registry, revision)
        })();
        let saved = match result {
            Ok(saved) => saved,
            Err(error) => {
                if let Ok(registry) = self.store.load_code_plugins() {
                    self.collect_unused(&registry);
                }
                return Err(error);
            }
        };
        self.stop_disabled(&saved);
        self.collect_unused(&saved);
        Ok(saved)
    }

    pub fn change(
        &self,
        change: impl FnOnce(&mut CodePluginRegistry) -> Result<()>,
    ) -> Result<CodePluginRegistry> {
        let _update = self
            .updates
            .lock()
            .map_err(|_| AppError::internal("Plugin update lock poisoned"))?;
        let mut registry = self.store.load_code_plugins()?;
        let revision = registry.revision;
        change(&mut registry)?;
        let registry = self.store.save_code_plugins(&registry, revision)?;
        self.stop_disabled(&registry);
        self.collect_unused(&registry);
        Ok(registry)
    }

    fn stop_disabled(&self, registry: &CodePluginRegistry) {
        if let Ok(running) = self.running.lock() {
            for (id, cancel) in running.iter() {
                if !registry
                    .installed
                    .iter()
                    .any(|p| p.manifest.id == *id && p.enabled)
                {
                    cancel.cancel();
                }
            }
        }
    }

    pub fn component(&self, hash: &str) -> PathBuf {
        self.root.join(hash).join("plugin.wasm")
    }

    fn verify(&self, hash: &str, manifest: &aether_plugin_protocol::PluginManifest) -> Result<()> {
        let directory = self.root.join(hash);
        let read = |path: &Path| -> Result<Vec<u8>> {
            let metadata =
                std::fs::symlink_metadata(path).map_err(|error| AppError::from_io(&error, path))?;
            if !metadata.is_file() || metadata.file_type().is_symlink() {
                return Err(AppError::new(
                    AppErrorKind::InvalidPath,
                    "Plugin content must be a regular file",
                ));
            }
            let mut bytes = Vec::new();
            std::fs::File::open(path)
                .and_then(|file| {
                    file.take((aether_plugin_protocol::package::MAX_PACKAGE_BYTES + 1) as u64)
                        .read_to_end(&mut bytes)
                })
                .map_err(|error| AppError::from_io(&error, path))?;
            Ok(bytes)
        };
        let meta = std::fs::symlink_metadata(&directory)
            .map_err(|error| AppError::from_io(&error, &directory))?;
        if !meta.is_dir() || meta.file_type().is_symlink() {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Plugin directory must not be a link",
            ));
        }
        let bytes = read(&directory.join("package.aether-plugin"))?;
        let bundle = PluginBundle::parse(&bytes)
            .map_err(|error| AppError::new(AppErrorKind::InvalidPath, error.to_string()))?;
        if bundle.sha256 != hash
            || &bundle.manifest != manifest
            || read(&directory.join("plugin.wasm"))? != bundle.component
        {
            return Err(AppError::new(
                AppErrorKind::SourceChanged,
                "Installed plugin content changed. Reinstall the reviewed package before running it",
            ));
        }
        Ok(())
    }

    fn collect_unused(&self, registry: &CodePluginRegistry) {
        if self.running.lock().is_ok_and(|running| !running.is_empty()) {
            return;
        }
        let referenced = registry
            .installed
            .iter()
            .flat_map(|p| {
                std::iter::once(p.package_hash.as_str())
                    .chain(p.previous.iter().map(|p| p.package_hash.as_str()))
            })
            .collect::<HashSet<_>>();
        if let Ok(entries) = std::fs::read_dir(&self.root) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                let Some(name) = name.to_str() else {
                    continue;
                };
                if name.len() == 64
                    && name.bytes().all(|b| b.is_ascii_hexdigit())
                    && !referenced.contains(name)
                    && entry.file_type().is_ok_and(|kind| kind.is_dir())
                {
                    let _ = std::fs::remove_dir_all(entry.path());
                }
            }
        }
    }

    pub fn invocation(
        &self,
        plugin_id: &str,
        handler: &str,
        files: Vec<crate::invocation::FileGrant>,
        pane_id: String,
        generation: u64,
    ) -> Result<Invocation> {
        let registry = self.store.load_code_plugins()?;
        let package = registry
            .installed
            .iter()
            .find(|p| p.manifest.id == plugin_id && p.enabled)
            .ok_or_else(|| {
                AppError::new(AppErrorKind::PermissionDenied, "Plugin is not enabled")
            })?;
        if !package
            .manifest
            .contributes
            .commands
            .iter()
            .any(|c| c.handler == handler)
            && !package
                .manifest
                .contributes
                .previews
                .iter()
                .any(|c| c.handler == handler)
        {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Unknown plugin handler",
            ));
        }
        if !self.helper_available() {
            return Err(AppError::new(
                AppErrorKind::NotFound,
                "Plugin helper is missing. Reinstall the complete application package",
            ));
        }
        Ok(Invocation {
            helper: self.helper.clone(),
            component: self.component(&package.package_hash),
            plugin_id: plugin_id.into(),
            handler: handler.into(),
            pane_id,
            generation,
            files,
            read_allowed: package.granted.contains(&Capability::SelectedFilesRead),
            registry_revision: registry.revision,
        })
    }

    pub fn run(
        &self,
        invocation: Invocation,
        context: &aether_core::OperationContext,
    ) -> Result<aether_plugin_protocol::ipc::TableUpdate> {
        let id = invocation.plugin_id.clone();
        let hash_directory = invocation
            .component
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_owned();
        {
            // 与撤销/更新/GC 使用同一把锁，旧排队请求不能跨授权版本复活。
            let _update = self
                .updates
                .lock()
                .map_err(|_| AppError::internal("Plugin update lock poisoned"))?;
            let registry = self.store.load_code_plugins()?;
            if registry.revision != invocation.registry_revision {
                return Err(AppError::new(
                    AppErrorKind::SourceChanged,
                    "Plugin authorization changed before its task started",
                ));
            }
            let package = registry
                .installed
                .iter()
                .find(|p| p.manifest.id == id && p.package_hash == hash_directory && p.enabled)
                .ok_or_else(|| {
                    AppError::new(
                        AppErrorKind::SourceChanged,
                        "Plugin changed before its task started",
                    )
                })?;
            self.verify(&package.package_hash, &package.manifest)?;
            let mut running = self
                .running
                .lock()
                .map_err(|_| AppError::internal("Plugin running registry poisoned"))?;
            if running.contains_key(&id) {
                return Err(AppError::new(
                    AppErrorKind::Busy,
                    "This plugin is already running a task",
                ));
            }
            running.insert(id.clone(), context.cancel.clone());
        }
        struct Running<'a>(&'a PluginService, String);
        impl Drop for Running<'_> {
            fn drop(&mut self) {
                // 回收前串行读取最新 Store，避免与新安装互相删除包内容。
                let update = self.0.updates.lock();
                if let Ok(mut running) = self.0.running.lock() {
                    running.remove(&self.1);
                }
                if update.is_ok()
                    && let Ok(registry) = self.0.store.load_code_plugins()
                {
                    self.0.collect_unused(&registry);
                }
            }
        }
        let _running = Running(self, id.clone());
        invocation.run(context, || {
            let registry = self.store.load_code_plugins()?;
            Ok(registry.installed.iter().any(|package| {
                package.manifest.id == id
                    && package.package_hash == hash_directory
                    && package.enabled
                    && package
                        .manifest
                        .capabilities
                        .iter()
                        .all(|capability| package.granted.contains(capability))
            }))
        })
    }
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| AppError::from_io(&error, path))?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|error| AppError::from_io(&error, path))
}
