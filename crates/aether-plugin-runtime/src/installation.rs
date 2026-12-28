//! 包内容按摘要不可变存放；安装记录与授权仍只写入 Core Store。
use crate::{
    authorization::{ExecutionAuthorization, RunningTask},
    invocation::{CommandOutput, Invocation},
};
use aether_core::{
    AppError, AppErrorKind, Result, Store,
    plugins::{CodePluginRegistry, PluginSource},
};
use aether_plugin_protocol::{
    Capability, ContributionKind, ContributionRef, package::PluginBundle,
};
use aether_plugin_protocol::{
    directory::DirectorySource, file_view::FileView, selection::CommandRules,
};
use std::{
    collections::{HashMap, HashSet},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

pub type CommandCatalog = HashMap<String, Arc<CommandRules>>;

#[derive(Default)]
pub struct BrowserCatalog {
    pub commands: CommandCatalog,
    pub views: HashMap<String, Arc<FileView>>,
}

#[derive(Clone)]
struct VerifiedAssets {
    selection: Arc<CommandRules>,
    view: Option<Arc<FileView>>,
}

pub struct PluginService {
    assets: Mutex<HashMap<String, VerifiedAssets>>,
    pub store: Arc<Store>,
    root: PathBuf,
    pub(crate) helper: PathBuf,
    pub(crate) running: Mutex<HashMap<String, RunningTask>>,
    pub(crate) updates: Mutex<()>,
    pub(crate) sessions: Mutex<Vec<std::sync::Weak<crate::session::Session>>>,
}

impl PluginService {
    pub fn new(store: Arc<Store>, root: PathBuf, helper: PathBuf) -> Self {
        Self {
            assets: Mutex::default(),
            store,
            root,
            helper,
            running: Mutex::new(HashMap::new()),
            updates: Mutex::new(()),
            sessions: Mutex::default(),
        }
    }

    pub fn helper_available(&self) -> bool {
        self.helper.is_file()
    }

    pub fn install(&self, bytes: &[u8], source: PluginSource) -> Result<CodePluginRegistry> {
        self.install_reviewed(&self.review_install(bytes, source)?)
    }

    pub(crate) fn install_prepared_locked(
        &self,
        bytes: &[u8],
        registry: CodePluginRegistry,
        revision: u64,
    ) -> Result<CodePluginRegistry> {
        let result = self
            .stage_and_check(bytes)
            .and_then(|()| self.store.save_code_plugins(&registry, revision));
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

    /// 调用方持有更新锁；包全部预检成功后才能提交 Registry。
    pub(crate) fn stage_and_check(&self, bytes: &[u8]) -> Result<()> {
        let bundle = PluginBundle::parse(bytes)
            .map_err(|error| AppError::new(AppErrorKind::InvalidPath, error.to_string()))?;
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
        self.verify(&bundle.sha256, &bundle.manifest)?;
        let mut process = crate::PluginProcess::spawn_api(
            &self.helper,
            &destination.join("plugin.wasm"),
            &bundle.manifest.id,
            &uuid::Uuid::new_v4().to_string(),
            1,
            Duration::from_secs(30),
            &bundle.manifest.api_version,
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
        Ok(())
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

    pub(crate) fn stop_disabled(&self, registry: &CodePluginRegistry) {
        self.revoke_sessions(registry);
        if let Ok(running) = self.running.lock() {
            for task in running.values() {
                if !task.authorization.valid(registry) {
                    task.cancel.cancel();
                }
            }
        }
    }

    pub fn component(&self, hash: &str) -> PathBuf {
        self.root.join(hash).join("plugin.wasm")
    }

    pub(crate) fn verify(
        &self,
        hash: &str,
        manifest: &aether_plugin_protocol::PluginManifest,
    ) -> Result<()> {
        self.verify_with_source(hash, manifest).map(|_| ())
    }

    fn verify_with_source(
        &self,
        hash: &str,
        manifest: &aether_plugin_protocol::PluginManifest,
    ) -> Result<Option<DirectorySource>> {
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
        if !manifest.contributes.commands.is_empty() {
            self.assets
                .lock()
                .map_err(|_| AppError::internal("Asset cache lock poisoned"))?
                .insert(
                    hash.to_owned(),
                    VerifiedAssets {
                        selection: Arc::new(bundle.selection),
                        view: bundle.file_view.map(Arc::new),
                    },
                );
        }
        Ok(bundle.directory)
    }

    fn verified_assets(
        &self,
        package: &aether_core::plugins::InstalledCodePlugin,
    ) -> Result<VerifiedAssets> {
        let cached = || self.assets.lock().ok()?.get(&package.package_hash).cloned();
        if let Some(rules) = cached() {
            return Ok(rules);
        }
        self.verify(&package.package_hash, &package.manifest)?;
        cached().ok_or_else(|| AppError::internal("Verified package assets unavailable"))
    }

    /// 仅后台加载校验过的包。坏包不影响其余命令；快照不提供授权。
    pub fn command_catalog(
        &self,
        registry: &CodePluginRegistry,
    ) -> (CommandCatalog, Vec<AppError>) {
        let (catalog, errors) = self.browser_catalog(registry);
        (catalog.commands, errors)
    }

    /// 以相同的已验证包快照提供命令和视图，禁止凭名称跨包复用规则。
    pub fn browser_catalog(
        &self,
        registry: &CodePluginRegistry,
    ) -> (BrowserCatalog, Vec<AppError>) {
        let mut catalog = BrowserCatalog::default();
        let mut errors = Vec::new();
        for package in registry
            .installed
            .iter()
            .filter(|p| p.enabled && !p.manifest.contributes.commands.is_empty())
        {
            match self.verified_assets(package) {
                Ok(assets) => {
                    catalog
                        .commands
                        .insert(package.package_hash.clone(), assets.selection);
                    if let Some(view) = assets.view {
                        catalog.views.insert(package.package_hash.clone(), view);
                    }
                }
                Err(error) => errors.push(error),
            }
        }
        (catalog, errors)
    }

    fn check_selection(
        &self,
        registry: &CodePluginRegistry,
        authorization: &ExecutionAuthorization,
        grants: &[crate::invocation::FileGrant],
    ) -> Result<()> {
        if authorization.requested.kind != ContributionKind::Command {
            return Ok(());
        }
        let files = aether_plugin_protocol::selection::FileSelection::from_paths(
            grants.iter().map(|file| file.path()),
        );
        // 替代仅能收窄入口适用范围；请求和运行前都按真实文件复核。
        for (hash, id) in [
            (&authorization.requested_hash, &authorization.requested),
            (
                &authorization.effective.package_hash,
                &authorization.effective.contribution,
            ),
        ] {
            let package = registry
                .installed
                .iter()
                .find(|p| &p.package_hash == hash && p.manifest.id == id.plugin_id)
                .ok_or_else(|| {
                    AppError::new(AppErrorKind::SourceChanged, "Command package changed")
                })?;
            if package.manifest.api_version == aether_plugin_protocol::RENAME_API_VERSION
                && grants.iter().any(|g| !g.can_rename)
            {
                return Err(AppError::new(
                    AppErrorKind::Unsupported,
                    "Selected files require editable, exact UTF-8 names",
                ));
            }
            if !self
                .verified_assets(package)?
                .selection
                .accepts(&id.contribution_id, &files)
            {
                return Err(AppError::new(
                    AppErrorKind::Unsupported,
                    "Command does not accept this file selection",
                ));
            }
            if authorization.requested == authorization.effective.contribution {
                break;
            }
        }
        Ok(())
    }

    pub(crate) fn collect_unused(&self, registry: &CodePluginRegistry) {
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
        if let Ok(mut assets) = self.assets.lock() {
            assets.retain(|hash, _| referenced.contains(hash.as_str()));
        }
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
        let (kind, id) = package
            .manifest
            .contributes
            .commands
            .iter()
            .find(|c| c.handler == handler)
            .map(|c| (ContributionKind::Command, c.id.clone()))
            .or_else(|| {
                package
                    .manifest
                    .contributes
                    .previews
                    .iter()
                    .find(|c| c.handler == handler)
                    .map(|c| (ContributionKind::Preview, c.id.clone()))
            })
            .ok_or_else(|| AppError::new(AppErrorKind::InvalidPath, "Unknown plugin handler"))?;
        self.invocation_contribution(
            &ContributionRef {
                kind,
                plugin_id: plugin_id.into(),
                contribution_id: id,
            },
            files,
            pane_id,
            generation,
        )
    }

    pub fn invocation_contribution(
        &self,
        requested: &ContributionRef,
        files: Vec<crate::invocation::FileGrant>,
        pane_id: String,
        generation: u64,
    ) -> Result<Invocation> {
        if requested.kind == ContributionKind::ArchiveEncoder {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Archive encoders require an archive task",
            ));
        }
        let registry = self.store.load_code_plugins()?;
        let authorization = ExecutionAuthorization::capture(&registry, requested.clone())?;
        self.check_selection(&registry, &authorization, &files)?;
        let actual = registry.effective_contribution(requested)?;
        let package = actual.plugin;
        if !self.helper_available() {
            return Err(AppError::new(
                AppErrorKind::NotFound,
                "Plugin helper is missing. Reinstall the complete application package",
            ));
        }
        Ok(Invocation {
            helper: self.helper.clone(),
            component: self.component(&package.package_hash),
            plugin_id: package.manifest.id.clone(),
            api_version: package.manifest.api_version.clone(),
            handler: actual.handler.into(),
            pane_id,
            generation,
            files,
            read_allowed: package.granted.contains(&Capability::SelectedFilesRead),
            rename: if package.manifest.api_version == aether_plugin_protocol::RENAME_API_VERSION {
                Some((
                    aether_core::history::PluginProvenance {
                        plugin_id: package.manifest.id.clone(),
                        version: package.manifest.version.clone(),
                        contribution_id: actual.contribution.contribution_id,
                        package_hash: package.package_hash.clone(),
                        slot: "rename.propose".into(),
                    },
                    self.store.workbench_revision()?,
                ))
            } else {
                None
            },
            registry_revision: registry.revision,
            authorization,
        })
    }

    pub fn run(
        &self,
        invocation: Invocation,
        context: &aether_core::OperationContext,
    ) -> Result<aether_plugin_protocol::ipc::TableUpdate> {
        self.run_command(invocation, context)?.into_table()
    }

    pub fn run_command(
        &self,
        invocation: Invocation,
        context: &aether_core::OperationContext,
    ) -> Result<CommandOutput> {
        self.run_for_browser(invocation, context)
            .map(|(output, _)| output)
    }

    /// 使用实际执行包同一次校验出的规则，绝不按入口名称、结果标题或当前选区匹配。
    pub fn run_for_browser(
        &self,
        invocation: Invocation,
        context: &aether_core::OperationContext,
    ) -> Result<(CommandOutput, Option<aether_core::DirectoryResult>)> {
        let id = invocation.plugin_id.clone();
        let authorization = invocation.authorization.clone();
        let hash_directory = invocation
            .component
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_owned();
        let source;
        {
            // 与撤销/更新/GC 使用同一把锁，旧排队请求不能跨授权版本复活。
            let _update = self
                .updates
                .lock()
                .map_err(|_| AppError::internal("Plugin update lock poisoned"))?;
            let registry = self.store.load_code_plugins()?;
            if invocation.rename.is_some() {
                invocation.require_workbench_revision(self.store.workbench_revision()?)?;
            }
            if registry.revision != invocation.registry_revision || !authorization.valid(&registry)
            {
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
            source = self
                .verify_with_source(&package.package_hash, &package.manifest)?
                .filter(|source| source.handler() == invocation.handler);
            self.check_selection(&registry, &authorization, &invocation.files)?;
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
            running.insert(
                id.clone(),
                RunningTask {
                    authorization: authorization.clone(),
                    cancel: context.cancel.clone(),
                },
            );
        }
        let _running = Running(self, id.clone());
        let title = match invocation.files.as_slice() {
            [file] if source.is_some() => Some(file.selected().display_name),
            _ => None,
        };
        let output = invocation.execute(context, || {
            let registry = self.store.load_code_plugins()?;
            Ok(authorization.valid(&registry))
        })?;
        if let CommandOutput::Rename(review) = &output {
            self.store.validate_rename_review(review)?;
        }
        let directory = match (&output, source) {
            (CommandOutput::Table(table), Some(source)) => {
                context.cancel.check()?;
                let snapshot = aether_core::SnapshotItem::build(
                    title.as_deref().unwrap_or(&table.title),
                    &source,
                    table,
                );
                context.cancel.check()?;
                if !authorization.valid(&self.store.load_code_plugins()?) {
                    return Err(AppError::new(
                        AppErrorKind::SourceChanged,
                        "Directory provider changed before delivery",
                    ));
                }
                Some(snapshot)
            }
            _ => None,
        };
        Ok((output, directory))
    }
}

pub(crate) struct Running<'a>(pub &'a PluginService, pub String);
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
