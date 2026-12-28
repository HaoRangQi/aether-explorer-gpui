use crate::state::Pane;
use aether_core::{FileEntry, Location, plugins::CodePluginRegistry};
use aether_plugin_protocol::{ContributionKind, ContributionRef, selection::FileSelection};
use aether_plugin_runtime::invocation::{FileGrant, MAX_SELECTED_FILES};

/// 不创建调用或文件令牌。空选区保留禁用的命令入口；不合法的批次不能只执行一部分。
pub(super) enum ContributionContext {
    Empty,
    Unsupported,
    Files(FileSelection),
}

impl ContributionContext {
    pub fn for_pane(pane: &Pane) -> Self {
        let count = pane.selection.targets().len();
        if count == 0 {
            return Self::Empty;
        }
        if count > MAX_SELECTED_FILES {
            return Self::Unsupported;
        }
        let selected = pane.selection_info();
        if !selected.local || selected.indices.len() != count {
            return Self::Unsupported;
        }
        if let [index] = selected.indices.as_slice() {
            return Self::for_entry(&pane.entries[*index], &pane.location);
        }
        if selected
            .indices
            .iter()
            .any(|&index| FileGrant::check_entry(&pane.entries[index], &pane.location).is_err())
        {
            return Self::Unsupported;
        }
        Self::Files(FileSelection::from_paths(
            selected
                .indices
                .iter()
                .map(|&i| pane.entries[i].path.as_path()),
        ))
    }

    pub fn for_entry(entry: &FileEntry, location: &Location) -> Self {
        if !matches!(entry.key.0, Location::Local(_))
            || FileGrant::check_entry(entry, location).is_err()
        {
            return Self::Unsupported;
        }
        Self::Files(FileSelection::from_paths([entry.path.as_path()]))
    }

    pub fn can_run(&self) -> bool {
        matches!(self, Self::Files(_))
    }

    pub fn preview_extension(&self) -> Option<&str> {
        match self {
            Self::Files(files) => files.single_extension(),
            _ => None,
        }
    }

    pub fn preferred_preview(
        &self,
        registry: &CodePluginRegistry,
        profiles: &aether_core::workbench::WorkbenchProfiles,
    ) -> Option<ContributionEntry> {
        let extension = self.preview_extension()?;
        let preferred = match profiles
            .active_profile()
            .and_then(|profile| profile.preferences.previews.get(extension))
        {
            Some(choice) => choice.as_deref()?,
            None => registry.preferred_preview(extension)?,
        };
        contribution_entries(registry, self)
            .into_iter()
            .find(|entry| {
                entry.reference.kind == ContributionKind::Preview
                    && entry.qualified_id() == preferred
            })
    }
}

pub(super) struct ContributionEntry {
    pub reference: ContributionRef,
    pub title: String,
    pub provider: String,
    pub replaced: bool,
}

impl ContributionEntry {
    pub fn qualified_id(&self) -> String {
        format!(
            "{}:{}",
            self.reference.plugin_id, self.reference.contribution_id
        )
    }
}

pub(super) fn contribution_entries(
    registry: &CodePluginRegistry,
    context: &ContributionContext,
) -> Vec<ContributionEntry> {
    collect_entries(registry, context, None)
}

impl super::runtime::PluginWorkbench {
    pub(super) fn applicable_entries(
        &self,
        context: &ContributionContext,
    ) -> Vec<ContributionEntry> {
        collect_entries(&self.registry, context, Some(&self.command_catalog))
    }
}

fn collect_entries(
    registry: &CodePluginRegistry,
    context: &ContributionContext,
    catalog: Option<&aether_plugin_runtime::installation::CommandCatalog>,
) -> Vec<ContributionEntry> {
    if matches!(context, ContributionContext::Unsupported) {
        return Vec::new();
    }
    let extension = context.preview_extension();
    let mut entries = Vec::new();
    let mut replacements = std::collections::BTreeSet::new();
    for package in registry.installed.iter().filter(|package| package.enabled) {
        let contributions = package
            .manifest
            .contributes
            .commands
            .iter()
            .map(|item| (ContributionKind::Command, &item.id, &item.title))
            .chain(
                package
                    .manifest
                    .contributes
                    .previews
                    .iter()
                    .filter(|item| {
                        extension
                            .is_some_and(|ext| item.extensions.iter().any(|value| value == ext))
                    })
                    .map(|item| (ContributionKind::Preview, &item.id, &item.name)),
            );
        for (kind, id, title) in contributions {
            let reference = ContributionRef {
                kind,
                plugin_id: package.manifest.id.clone(),
                contribution_id: id.clone(),
            };
            let Ok(actual) = registry.effective_contribution(&reference) else {
                continue;
            };
            let replaced = actual.contribution != reference;
            if replaced {
                replacements.insert(actual.contribution.clone());
            }
            // 先记录已绑定的提供方，不能因为原入口不适用又把替代者当独立命令展示。
            if kind == ContributionKind::Command
                && let ContributionContext::Files(files) = context
                && let Some(catalog) = catalog
            {
                let accepts = |hash: &str, id: &str| {
                    catalog
                        .get(hash)
                        .is_some_and(|rules| rules.accepts(id, files))
                };
                if !accepts(&package.package_hash, id)
                    || (replaced
                        && !accepts(actual.package_hash, &actual.contribution.contribution_id))
                {
                    continue;
                }
            }
            entries.push(ContributionEntry {
                reference,
                title: title.clone(),
                provider: actual.plugin.manifest.name.clone(),
                replaced,
            });
        }
    }
    entries.retain(|entry| !replacements.contains(&entry.reference));
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_core::{CollectionId, plugins::PluginSource};
    use std::sync::Arc;

    fn registry() -> CodePluginRegistry {
        let mut registry = CodePluginRegistry::default();
        for (bytes, hash) in [
            (
                include_bytes!("../../../../../examples/plugin-data-preview/aether-plugin.json")
                    .as_slice(),
                "a",
            ),
            (
                include_bytes!(
                    "../../../../../examples/plugin-selection-report/aether-plugin.json"
                )
                .as_slice(),
                "b",
            ),
        ] {
            let manifest = aether_plugin_protocol::PluginManifest::parse_json(bytes).unwrap();
            registry
                .install(manifest.clone(), hash.repeat(64), PluginSource::Local)
                .unwrap();
            registry.grant(&manifest.id, manifest.capabilities).unwrap();
            registry.set_enabled(&manifest.id, true).unwrap();
        }
        registry
            .prefer_preview("csv", Some("example.data-preview:data-table"))
            .unwrap();
        registry
    }

    fn pane_with(location: Location, entries: Vec<FileEntry>) -> Pane {
        let mut pane = Pane::new(1, location);
        pane.selection
            .all(&entries.iter().map(|e| e.key.clone()).collect::<Vec<_>>());
        Arc::make_mut(&mut pane.entries).extend(entries);
        pane
    }

    #[::core::prelude::v1::test]
    fn extension_alone_cannot_make_an_ungrantable_selection_a_plugin_input() {
        let registry = registry();
        let temp = tempfile::tempdir().unwrap();
        let local = Location::Local(temp.path().into());
        let path = temp.path().join("numbers.CSV");
        std::fs::write(&path, "x,y").unwrap();
        let file = FileEntry::from_path(&path).unwrap();
        let mut missing_identity = file.clone();
        missing_identity.identity = None;
        let mut link = file.clone();
        link.is_symlink = true;
        let directory = temp.path().join("folder.csv");
        std::fs::create_dir(&directory).unwrap();
        for (location, entry) in [
            (local.clone(), FileEntry::from_path(&directory).unwrap()),
            (local.clone(), missing_identity),
            (local.clone(), link),
            (Location::Collection(CollectionId::Recent), file.clone()),
            (
                Location::Remote {
                    connection: aether_core::ConnectionId("test".into()),
                    path: "/".into(),
                },
                file,
            ),
        ] {
            assert!(FileGrant::from_entry(&entry, &location).is_err());
            assert!(FileGrant::check_entry(&entry, &location).is_err());
            assert!(!ContributionContext::for_entry(&entry, &location).can_run());
            let pane = pane_with(location, vec![entry]);
            let context = ContributionContext::for_pane(&pane);
            let entries = contribution_entries(&registry, &context);
            assert!(
                context
                    .preferred_preview(&registry, &Default::default())
                    .is_none()
            );
            assert!(
                entries.is_empty(),
                "ineligible input offered {} contributions",
                entries.len()
            );
        }
    }

    #[::core::prelude::v1::test]
    fn entries_preserve_exact_identity_even_when_handlers_are_shared() {
        let mut registry = registry();
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("sample.CSV");
        std::fs::write(&path, "x,y").unwrap();
        let mut file = FileEntry::from_path(&path).unwrap();
        file.size_bytes = None;
        let mut pane = pane_with(Location::Local(temp.path().into()), vec![file]);
        pane.selection.clear();
        pane.selection.point(pane.entries[0].key.clone());
        let context = ContributionContext::for_pane(&pane);
        let entries = contribution_entries(&registry, &context);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].reference.kind, ContributionKind::Command);
        assert_eq!(entries[0].reference.contribution_id, "preview-data");
        assert_eq!(entries[1].reference.kind, ContributionKind::Preview);
        assert_eq!(entries[1].reference.contribution_id, "data-table");
        assert_eq!(entries[2].reference.plugin_id, "example.selection-report");
        assert!(registry.installed[1].granted.is_empty());
        assert_eq!(
            context
                .preferred_preview(&registry, &Default::default())
                .unwrap()
                .reference,
            entries[1].reference
        );
        registry.set_enabled("example.data-preview", false).unwrap();
        assert!(
            context
                .preferred_preview(&registry, &Default::default())
                .is_none()
        );
        registry.set_enabled("example.data-preview", true).unwrap();
        registry.prefer_preview("csv", None).unwrap();
        assert!(
            context
                .preferred_preview(&registry, &Default::default())
                .is_none()
        );
    }

    #[::core::prelude::v1::test]
    fn commands_require_a_complete_selection_and_previews_exactly_one_file() {
        let registry = registry();
        let temp = tempfile::tempdir().unwrap();
        let files = ["a.csv", "b.csv"].map(|name| {
            let path = temp.path().join(name);
            std::fs::write(&path, "x,y").unwrap();
            FileEntry::from_path(&path).unwrap()
        });
        let mut pane = pane_with(Location::Local(temp.path().into()), files.to_vec());
        let context = ContributionContext::for_pane(&pane);
        assert!(context.can_run());
        let entries = contribution_entries(&registry, &context);
        assert_eq!(entries.len(), 2);
        assert!(
            entries
                .iter()
                .all(|entry| entry.reference.kind == ContributionKind::Command)
        );
        assert!(
            context
                .preferred_preview(&registry, &Default::default())
                .is_none()
        );
        Arc::make_mut(&mut pane.entries)
            .get_mut(1)
            .unwrap()
            .identity = None;
        assert!(!ContributionContext::for_pane(&pane).can_run());
        pane.selection.clear();
        let empty = ContributionContext::for_pane(&pane);
        assert!(!empty.can_run());
        assert_eq!(contribution_entries(&registry, &empty).len(), 2);
        pane.selection.all(&[
            files[0].key.clone(),
            FileEntry::from_path(temp.path()).unwrap().key,
        ]);
        assert!(!ContributionContext::for_pane(&pane).can_run());
        let many = (0..=aether_plugin_runtime::invocation::MAX_SELECTED_FILES)
            .map(|index| {
                let mut entry = files[0].clone();
                entry.key.0 = Location::Local(temp.path().join(index.to_string()));
                entry
            })
            .collect();
        let mut pane = pane_with(Location::Local(temp.path().into()), many);
        assert!(!ContributionContext::for_pane(&pane).can_run());
        pane.selection.selected_mut().remove(&pane.entries[0].key);
        assert!(ContributionContext::for_pane(&pane).can_run());
    }
}
