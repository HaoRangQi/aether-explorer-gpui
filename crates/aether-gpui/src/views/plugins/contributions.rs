use aether_core::plugins::CodePluginRegistry;
use aether_plugin_protocol::{ContributionKind, ContributionRef};

pub(super) struct ContributionEntry {
    pub reference: ContributionRef,
    pub title: String,
    pub provider: String,
    pub replaced: bool,
}

pub(super) fn contribution_entries(
    registry: &CodePluginRegistry,
    extension: Option<&str>,
) -> Vec<ContributionEntry> {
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
                replacements.insert(actual.contribution);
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

    #[::core::prelude::v1::test]
    fn entries_preserve_exact_identity_even_when_handlers_are_shared() {
        let manifest = aether_plugin_protocol::PluginManifest::parse_json(include_bytes!(
            "../../../../../examples/plugin-data-preview/aether-plugin.json"
        ))
        .unwrap();
        let mut registry = CodePluginRegistry::default();
        registry
            .install(
                manifest.clone(),
                "a".repeat(64),
                aether_core::plugins::PluginSource::Local,
            )
            .unwrap();
        registry
            .grant(&manifest.id, manifest.capabilities.clone())
            .unwrap();
        registry.set_enabled(&manifest.id, true).unwrap();
        let entries = contribution_entries(&registry, Some("csv"));
        assert!(
            entries
                .iter()
                .any(|entry| entry.reference.kind == ContributionKind::Command)
        );
        assert!(
            entries
                .iter()
                .any(|entry| entry.reference.kind == ContributionKind::Preview)
        );
        assert!(
            entries
                .iter()
                .all(|entry| entry.reference.plugin_id == manifest.id)
        );
    }
}
