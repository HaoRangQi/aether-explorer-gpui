//! 批量安装仍持有审阅过的包字节；预检完成后只有一次双 CAS 提交。
use super::*;
use aether_core::plugins::{OfficialPluginCatalog, PluginKey};
use std::collections::BTreeSet;

pub struct PreparedOfficialPlugins {
    plan: OfficialPluginChange,
    packages: Vec<Vec<u8>>,
    collection: Option<String>,
}

impl PreparedOfficialPlugins {
    pub(super) fn existing(plan: OfficialPluginChange) -> Self {
        Self {
            plan,
            packages: Vec::new(),
            collection: None,
        }
    }

    pub fn plan(&self) -> &OfficialPluginChange {
        &self.plan
    }

    pub fn collection_name(&self) -> Option<&str> {
        self.collection.as_deref()
    }
}

impl PluginService {
    /// 所有外部组合均按本地来源审阅。只保留已验证的代码包，声明式数据已在计划中。
    pub fn review_collection(&self, bytes: &[u8]) -> Result<PreparedOfficialPlugins> {
        use aether_plugin_protocol::collection::{Collection, Kind};
        let collection = Collection::parse(bytes)
            .map_err(|e| AppError::from(e).with_code("plugins.collection_invalid"))?;
        let plan = OfficialPluginChange::review_collection(
            &self.store.load_code_plugins()?,
            &self.store.load_settings()?,
            &collection,
        )?;
        let packages = collection
            .members
            .into_iter()
            .filter_map(|(kind, bytes)| (kind == Kind::Code).then_some(bytes))
            .collect();
        Ok(PreparedOfficialPlugins {
            plan,
            packages,
            collection: Some(collection.name),
        })
    }
    pub fn review_official_installations(
        &self,
        catalog: &OfficialPluginCatalog,
        packages: &[Vec<u8>],
    ) -> Result<PreparedOfficialPlugins> {
        self.review_installations_filtered(catalog, packages, OfficialPluginChange::review_catalog)
    }

    pub fn review_selected_installations(
        &self,
        catalog: &OfficialPluginCatalog,
        packages: &[Vec<u8>],
        selected: &BTreeSet<String>,
    ) -> Result<PreparedOfficialPlugins> {
        self.review_installations_filtered(catalog, packages, |code, settings, catalog| {
            OfficialPluginChange::review_catalog_selection(code, settings, catalog, selected)
        })
    }

    pub fn review_installation_keys(
        &self,
        catalog: &OfficialPluginCatalog,
        packages: &[Vec<u8>],
        selected: &BTreeSet<PluginKey>,
    ) -> Result<PreparedOfficialPlugins> {
        self.review_installations_filtered(catalog, packages, |code, settings, catalog| {
            OfficialPluginChange::review_catalog_keys(code, settings, catalog, selected)
        })
    }

    pub fn review_plugin_keys(
        &self,
        enabled: bool,
        selected: &BTreeSet<PluginKey>,
    ) -> Result<PreparedOfficialPlugins> {
        OfficialPluginChange::review_keys(
            &self.store.load_code_plugins()?,
            &self.store.load_settings()?,
            enabled,
            selected,
        )
        .map(PreparedOfficialPlugins::existing)
    }

    pub fn review_selected_plugins(
        &self,
        enabled: bool,
        selected: &BTreeSet<String>,
    ) -> Result<PreparedOfficialPlugins> {
        OfficialPluginChange::review_selection(
            &self.store.load_code_plugins()?,
            &self.store.load_settings()?,
            enabled,
            selected,
        )
        .map(PreparedOfficialPlugins::existing)
    }

    fn review_installations_filtered(
        &self,
        catalog: &OfficialPluginCatalog,
        packages: &[Vec<u8>],
        review: impl FnOnce(
            &CodePluginRegistry,
            &Settings,
            &OfficialPluginCatalog,
        ) -> Result<OfficialPluginChange>,
    ) -> Result<PreparedOfficialPlugins> {
        let current = self.store.load_code_plugins()?;
        let mut catalog = OfficialPluginCatalog {
            sidebar: catalog.sidebar.clone(),
            themes: catalog.themes.clone(),
            materials: catalog.materials.clone(),
            menus: catalog.menus.clone(),
            languages: catalog.languages.clone(),
            icons: catalog.icons.clone(),
            code: Vec::new(),
        };
        for bytes in packages {
            let bundle = PluginBundle::parse(bytes)
                .map_err(|error| AppError::new(AppErrorKind::InvalidPath, error.to_string()))?;
            catalog.code.push((bundle.manifest, bundle.sha256));
        }
        let plan = review(&current, &self.store.load_settings()?, &catalog)?;
        // 只保留计划实际要求安装的组件；同名声明式包不能触发 helper。
        let mut missing = Vec::new();
        for action in plan.code_plan().actions() {
            if let PluginChange::Install {
                manifest,
                package_hash,
                ..
            } = action
            {
                let index = catalog
                    .code
                    .iter()
                    .position(|(entry, hash)| entry == manifest && hash == package_hash)
                    .ok_or_else(|| AppError::internal("Missing reviewed plugin package"))?;
                missing.push(packages[index].clone());
            }
        }
        Ok(PreparedOfficialPlugins {
            plan,
            packages: missing,
            collection: None,
        })
    }

    pub fn apply_official_installations(
        &self,
        prepared: &PreparedOfficialPlugins,
    ) -> Result<(CodePluginRegistry, Settings)> {
        let _update = self
            .updates
            .lock()
            .map_err(|_| AppError::internal("Plugin update lock poisoned"))?;
        // 在启动 helper 前先检查代码快照，最终事务还会检查两个 revision。
        self.store
            .load_code_plugins()?
            .apply_change_plan(prepared.plan.code_plan())?;
        let result = (|| {
            for bytes in &prepared.packages {
                self.stage_and_check(bytes)?;
            }
            self.store.apply_official_plugin_change(&prepared.plan)
        })();
        match result {
            Ok(saved) => {
                self.stop_disabled(&saved.0);
                self.collect_unused(&saved.0);
                Ok(saved)
            }
            Err(error) => {
                if let Ok(registry) = self.store.load_code_plugins() {
                    self.collect_unused(&registry);
                }
                Err(error)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_core::{
        Store, menu_plugins,
        plugins::{PluginKey, PluginKind},
    };
    use std::{
        io::{Cursor, Write},
        sync::Arc,
    };

    #[test]
    fn only_reviewed_code_installations_can_reach_the_helper() {
        let root = tempfile::tempdir().unwrap();
        let service = PluginService::new(
            Arc::new(Store::open_memory().unwrap()),
            root.path().join("plugins"),
            root.path().join("missing-helper"),
        );
        let mut menu = menu_plugins::bundled_package();
        menu.id = "example.checksum".into();
        let key = PluginKey::official(PluginKind::Menu, &menu.id);
        let code = PluginKey::official(PluginKind::Code, &menu.id);
        let catalog = OfficialPluginCatalog {
            menus: vec![menu],
            ..Default::default()
        };
        let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
        archive
            .start_file(
                "aether-plugin.json",
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
        archive
            .write_all(include_bytes!(
                "../../../../examples/plugin-checksum/aether-plugin.json"
            ))
            .unwrap();
        archive
            .start_file("plugin.wasm", zip::write::SimpleFileOptions::default())
            .unwrap();
        archive.write_all(b"\0asm\x0d\0\x01\0").unwrap();
        let packages = [archive.finish().unwrap().into_inner()];
        assert!(
            service
                .review_selected_installations(&catalog, &packages, &[key.id.clone()].into())
                .is_err()
        );
        let reviewed = service
            .review_installation_keys(&catalog, &packages, &[key.clone()].into())
            .unwrap();
        assert!(reviewed.packages.is_empty());
        let (registry, settings) = service.apply_official_plugins(&reviewed).unwrap();
        assert!(registry.installed.is_empty());
        assert!(menu_plugins::MenuRegistry::from_settings(&settings).uses_system_menu());
        let reviewed = service
            .review_installation_keys(&catalog, &packages, &[code.clone()].into())
            .unwrap();
        assert_eq!(reviewed.packages, packages);
        assert_eq!(reviewed.plan().impacts().len(), 1);
        assert_eq!(reviewed.plan().impacts()[0].key, code);
        assert!(service.review_plugin_keys(false, &[code].into()).is_err());
        let disable = service.review_plugin_keys(false, &[key].into()).unwrap();
        let (_, settings) = service.apply_official_plugins(&disable).unwrap();
        assert!(!menu_plugins::MenuRegistry::from_settings(&settings).uses_system_menu());
    }
}
