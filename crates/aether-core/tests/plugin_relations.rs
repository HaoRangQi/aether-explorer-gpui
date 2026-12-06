use aether_core::{
    AppErrorKind,
    plugins::{
        CodePluginRegistry, ContributionBinding, ContributionOverride, PluginChange, PluginSource,
    },
};
use aether_plugin_protocol::{Capability, ContributionKind, ContributionRef, PluginManifest};
use serde_json::{Value, json};

fn manifest(id: &str, conflicts: &[&str]) -> PluginManifest {
    PluginManifest::parse_json(
        &serde_json::to_vec(&json!({
            "manifestVersion":2, "id":id, "name":"Same title", "description":"Fixture",
            "version":"1.0.0", "apiVersion":"0.1.0", "capabilities":["selected-files.read"],
            "conflicts":conflicts,
            "contributes":{"commands":[{"id":"check", "title":"Same title", "handler":"shared"}]}
        }))
        .unwrap(),
    )
    .unwrap()
}

fn install(registry: &mut CodePluginRegistry, plugin: PluginManifest, hash: char) {
    registry
        .install(
            plugin.clone(),
            hash.to_string().repeat(64),
            PluginSource::Local,
        )
        .unwrap();
    registry.grant(&plugin.id, plugin.capabilities).unwrap();
}

#[test]
fn declared_package_conflicts_are_symmetric_and_failed_enable_is_atomic() {
    for first in ["example.first", "example.second"] {
        let mut registry = CodePluginRegistry::default();
        install(
            &mut registry,
            manifest("example.first", &["example.second"]),
            'a',
        );
        install(&mut registry, manifest("example.second", &[]), 'b');
        let second = if first == "example.first" {
            "example.second"
        } else {
            "example.first"
        };
        registry.set_enabled(first, true).unwrap();
        let before = registry.clone();
        assert_eq!(
            registry.set_enabled(second, true).unwrap_err().kind,
            AppErrorKind::Conflict
        );
        assert_eq!(registry, before);
        let mut invalid = before;
        for plugin in &mut invalid.installed {
            plugin.enabled = true;
        }
        assert!(invalid.validate().is_err());
    }
}

#[test]
fn ordinary_same_title_contributions_and_read_permission_do_not_conflict() {
    let mut registry = CodePluginRegistry::default();
    for (id, hash) in [("example.first", 'a'), ("example.second", 'b')] {
        install(&mut registry, manifest(id, &[]), hash);
        registry.set_enabled(id, true).unwrap();
    }
    registry.validate().unwrap();
    assert_eq!(
        registry.installed[0].granted,
        vec![Capability::SelectedFilesRead]
    );
}

#[test]
fn legacy_registry_defaults_to_format_two_without_implicit_choices() {
    let registry: CodePluginRegistry = serde_json::from_value(json!({
        "installed":[], "preferredPreviews":{}
    }))
    .unwrap();
    let value = serde_json::to_value(&registry).unwrap();
    assert_eq!(value["formatVersion"], 2);
    assert_eq!(value["zipProvider"], Value::Null);
    assert_eq!(value["overrides"], json!([]));
    let mut invalid = value;
    invalid["formatVersion"] = json!(99);
    assert!(
        serde_json::from_value::<CodePluginRegistry>(invalid)
            .unwrap()
            .validate()
            .is_err()
    );
}

fn reference(kind: ContributionKind, plugin_id: &str, contribution_id: &str) -> ContributionRef {
    ContributionRef {
        kind,
        plugin_id: plugin_id.into(),
        contribution_id: contribution_id.into(),
    }
}

fn command(plugin_id: &str) -> ContributionRef {
    reference(ContributionKind::Command, plugin_id, "check")
}

fn with_replacement(id: &str, target: &str) -> PluginManifest {
    let mut plugin = manifest(id, &[]);
    plugin.contributes.commands[0]
        .replaces
        .push(command(target));
    plugin
}

fn binding(reference: ContributionRef, hash: char) -> ContributionBinding {
    ContributionBinding {
        contribution: reference,
        package_hash: hash.to_string().repeat(64),
    }
}

fn archive(id: &str) -> PluginManifest {
    PluginManifest::parse_json(&serde_json::to_vec(&json!({
        "manifestVersion":2, "id":id, "name":"ZIP", "description":"Fixture",
        "version":"1.0.0", "apiVersion":"0.2.0",
        "capabilities":["archive-input.read", "archive-output.write"],
        "contributes":{"archiveEncoders":[{"id":"zip", "name":"ZIP", "handler":"shared", "slot":"archive.create.zip.v1"}]}
    })).unwrap()).unwrap()
}

#[test]
fn stored_bindings_allow_dormant_missing_targets_but_reject_structural_errors() {
    let mut registry = CodePluginRegistry {
        zip_provider: Some(binding(
            reference(ContributionKind::ArchiveEncoder, "example.missing", "zip"),
            'a',
        )),
        ..CodePluginRegistry::default()
    };
    registry.overrides.push(ContributionOverride {
        target: binding(command("example.absent"), 'a'),
        replacement: binding(command("example.also-absent"), 'b'),
    });
    registry.validate().unwrap();
    let valid = registry.clone();
    for case in 0..5 {
        registry = valid.clone();
        match case {
            0 => registry.overrides[0].target.package_hash = "invalid".into(),
            1 => registry.overrides[0].replacement.contribution.kind = ContributionKind::Preview,
            2 => {
                registry.overrides[0].replacement.contribution =
                    registry.overrides[0].target.contribution.clone()
            }
            3 => registry.overrides.push(registry.overrides[0].clone()),
            _ => {
                registry.zip_provider.as_mut().unwrap().contribution.kind =
                    ContributionKind::Command
            }
        }
        assert!(registry.validate().is_err(), "accepted case {case}");
    }
    registry = valid;
    registry.overrides = (0..129)
        .map(|index| ContributionOverride {
            target: binding(command(&format!("example.target-{index}")), 'a'),
            replacement: binding(command(&format!("example.replacement-{index}")), 'b'),
        })
        .collect();
    assert!(registry.validate().is_err());
}

#[test]
fn active_override_graph_rejects_cycles_chains_and_multiple_replacements() {
    let mut registry = CodePluginRegistry::default();
    let mut first = with_replacement("example.first", "example.second");
    first.contributes.commands[0]
        .replaces
        .push(command("example.third"));
    let mut second = with_replacement("example.second", "example.first");
    second.contributes.commands[0]
        .replaces
        .push(command("example.third"));
    let third = with_replacement("example.third", "example.second");
    for (plugin, hash) in [(first, 'a'), (second, 'b'), (third, 'c')] {
        let id = plugin.id.clone();
        install(&mut registry, plugin, hash);
        registry.set_enabled(&id, true).unwrap();
    }
    registry.overrides.push(ContributionOverride {
        target: binding(command("example.second"), 'b'),
        replacement: binding(command("example.first"), 'a'),
    });
    registry.validate().unwrap();
    let before = registry.clone();
    for (target, target_hash, replacement, replacement_hash) in [
        ("example.first", 'a', "example.second", 'b'),
        ("example.third", 'c', "example.second", 'b'),
        ("example.second", 'b', "example.third", 'c'),
    ] {
        registry = before.clone();
        registry.overrides.push(ContributionOverride {
            target: binding(command(target), target_hash),
            replacement: binding(command(replacement), replacement_hash),
        });
        assert!(
            registry.validate().is_err(),
            "accepted {target} -> {replacement}"
        );
    }
}

#[test]
fn exact_override_only_routes_the_confirmed_contribution_not_its_shared_handler() {
    let mut registry = CodePluginRegistry::default();
    let mut original = manifest("example.original", &[]);
    original.manifest_version = 1;
    original
        .contributes
        .commands
        .push(aether_plugin_protocol::CommandContribution {
            id: "other".into(),
            title: "Other".into(),
            handler: "shared".into(),
            replaces: vec![],
        });
    original
        .contributes
        .previews
        .push(aether_plugin_protocol::PreviewContribution {
            id: "table".into(),
            name: "Table".into(),
            extensions: vec!["csv".into()],
            handler: "shared".into(),
            replaces: vec![],
        });
    install(&mut registry, original, 'a');
    install(
        &mut registry,
        with_replacement("example.replacement", "example.original"),
        'b',
    );
    registry.set_enabled("example.original", true).unwrap();
    registry.set_enabled("example.replacement", true).unwrap();
    assert_eq!(
        registry
            .effective_contribution(&command("example.original"))
            .unwrap()
            .plugin
            .manifest
            .id,
        "example.original"
    );
    registry
        .bind_override(
            &command("example.original"),
            &command("example.replacement"),
        )
        .unwrap();
    let resolved = registry
        .effective_contribution(&command("example.original"))
        .unwrap();
    assert_eq!(resolved.plugin.manifest.id, "example.replacement");
    assert_eq!(resolved.contribution, command("example.replacement"));
    assert_eq!(resolved.handler, "shared");
    assert_eq!(resolved.package_hash, "b".repeat(64));
    for request in [
        reference(ContributionKind::Command, "example.original", "other"),
        reference(ContributionKind::Preview, "example.original", "table"),
    ] {
        assert_eq!(
            registry
                .effective_contribution(&request)
                .unwrap()
                .plugin
                .manifest
                .id,
            "example.original"
        );
    }
    registry
        .remove_override(&command("example.original"))
        .unwrap();
    assert_eq!(
        registry
            .effective_contribution(&command("example.original"))
            .unwrap()
            .plugin
            .manifest
            .id,
        "example.original"
    );
}

#[test]
fn override_authority_needs_both_enabled_authorized_and_unchanged_hashes() {
    let mut registry = CodePluginRegistry::default();
    install(&mut registry, manifest("example.original", &[]), 'a');
    install(
        &mut registry,
        with_replacement("example.replacement", "example.original"),
        'b',
    );
    registry.set_enabled("example.original", true).unwrap();
    registry.set_enabled("example.replacement", true).unwrap();
    registry
        .bind_override(
            &command("example.original"),
            &command("example.replacement"),
        )
        .unwrap();
    let active = registry.clone();
    for change in 0..5 {
        registry = active.clone();
        match change {
            0 => registry.set_enabled("example.replacement", false).unwrap(),
            1 => registry.grant("example.replacement", vec![]).unwrap(),
            2 => registry.installed[1].package_hash = "c".repeat(64),
            3 => registry.installed[0].package_hash = "c".repeat(64),
            _ => registry.uninstall("example.replacement").unwrap(),
        }
        registry.validate().unwrap();
        assert_eq!(registry.relation_diagnostics().len(), 1);
        assert_eq!(
            registry
                .effective_contribution(&command("example.original"))
                .unwrap()
                .plugin
                .manifest
                .id,
            "example.original"
        );
    }
    registry = active;
    registry.set_enabled("example.original", false).unwrap();
    assert!(
        registry
            .effective_contribution(&command("example.original"))
            .is_err(),
        "alias must not re-enable target"
    );
    assert!(registry.installed[1].enabled);
}

#[test]
fn missing_or_undeclared_override_cannot_be_approved_and_dormant_relations_are_diagnostic() {
    let mut registry = CodePluginRegistry::default();
    install(
        &mut registry,
        with_replacement("example.replacement", "example.missing"),
        'b',
    );
    registry.set_enabled("example.replacement", true).unwrap();
    assert_eq!(
        registry.relation_diagnostics().len(),
        1,
        "an uninstalled declared target is visible before approval"
    );
    let before = registry.clone();
    assert!(
        registry
            .bind_override(&command("example.missing"), &command("example.replacement"))
            .is_err()
    );
    assert_eq!(registry, before);
    install(&mut registry, manifest("example.original", &[]), 'a');
    registry.set_enabled("example.original", true).unwrap();
    assert!(
        registry
            .bind_override(
                &command("example.original"),
                &command("example.replacement")
            )
            .is_err()
    );
    registry.overrides.push(ContributionOverride {
        target: binding(command("example.missing"), 'a'),
        replacement: binding(command("example.replacement"), 'b'),
    });
    registry.validate().unwrap();
    assert_eq!(registry.relation_diagnostics().len(), 1);
    assert!(
        registry
            .effective_contribution(&command("example.missing"))
            .is_err()
    );
}

#[test]
fn preview_replacement_must_support_all_original_extensions() {
    let mut registry = CodePluginRegistry::default();
    for (id, hash, extensions, replaces) in [
        ("example.original", 'a', vec!["csv", "tsv"], vec![]),
        (
            "example.narrow",
            'b',
            vec!["csv"],
            vec![reference(
                ContributionKind::Preview,
                "example.original",
                "table",
            )],
        ),
        (
            "example.broad",
            'c',
            vec!["csv", "tsv", "txt"],
            vec![reference(
                ContributionKind::Preview,
                "example.original",
                "table",
            )],
        ),
    ] {
        let mut plugin = manifest(id, &[]);
        plugin
            .contributes
            .previews
            .push(aether_plugin_protocol::PreviewContribution {
                id: "table".into(),
                name: "Table".into(),
                extensions: extensions.into_iter().map(String::from).collect(),
                handler: "shared".into(),
                replaces,
            });
        install(&mut registry, plugin, hash);
        registry.set_enabled(id, true).unwrap();
    }
    let target = reference(ContributionKind::Preview, "example.original", "table");
    assert!(
        registry
            .bind_override(
                &target,
                &reference(ContributionKind::Preview, "example.narrow", "table")
            )
            .is_err()
    );
    registry
        .bind_override(
            &target,
            &reference(ContributionKind::Preview, "example.broad", "table"),
        )
        .unwrap();
    registry
        .prefer_preview("tsv", Some("example.original:table"))
        .unwrap();
    assert_eq!(
        registry.preferred_preview("tsv"),
        Some("example.original:table")
    );
    assert_eq!(
        registry
            .effective_contribution(&target)
            .unwrap()
            .plugin
            .manifest
            .id,
        "example.broad"
    );
}

#[test]
fn zip_slot_has_explicit_selection_and_never_chooses_a_fallback() {
    let mut registry = CodePluginRegistry::default();
    for (id, hash) in [("example.first", 'a'), ("example.second", 'b')] {
        install(&mut registry, archive(id), hash);
        registry.set_enabled(id, true).unwrap();
    }
    let first = reference(ContributionKind::ArchiveEncoder, "example.first", "zip");
    assert!(registry.resolve_zip_provider().is_err());
    registry.select_zip_provider(Some(&first)).unwrap();
    assert_eq!(registry.resolve_zip_provider().unwrap().contribution, first);
    let selected = registry.clone();
    registry.set_enabled("example.first", false).unwrap();
    assert!(registry.resolve_zip_provider().is_err());
    assert!(registry.installed[1].enabled);
    assert!(
        registry.zip_provider.is_some(),
        "retain the invalid selection for diagnosis"
    );
    assert_eq!(registry.relation_diagnostics().len(), 1);
    registry = selected;
    registry.installed[0].package_hash = "c".repeat(64);
    assert!(registry.resolve_zip_provider().is_err());
    registry.select_zip_provider(None).unwrap();
    assert!(registry.resolve_zip_provider().is_err());
    assert!(
        registry
            .select_zip_provider(Some(&command("example.second")))
            .is_err()
    );
}

#[test]
fn archive_override_is_exact_and_selection_remains_separate() {
    let mut registry = CodePluginRegistry::default();
    install(&mut registry, archive("example.first"), 'a');
    let mut replacement = archive("example.second");
    let first = reference(ContributionKind::ArchiveEncoder, "example.first", "zip");
    replacement.contributes.archive_encoders[0]
        .replaces
        .push(first.clone());
    install(&mut registry, replacement, 'b');
    registry.set_enabled("example.first", true).unwrap();
    registry.set_enabled("example.second", true).unwrap();
    assert!(registry.resolve_zip_provider().is_err());
    registry.select_zip_provider(Some(&first)).unwrap();
    registry
        .bind_override(
            &first,
            &reference(ContributionKind::ArchiveEncoder, "example.second", "zip"),
        )
        .unwrap();
    assert!(
        registry.resolve_zip_provider().is_err(),
        "a selected encoder becoming shadowed requires an explicit slot change"
    );
    registry.select_zip_provider(Some(&first)).unwrap();
    assert_eq!(
        registry.resolve_zip_provider().unwrap().plugin.manifest.id,
        "example.second"
    );
    assert_eq!(
        registry
            .zip_provider
            .as_ref()
            .unwrap()
            .contribution
            .plugin_id,
        "example.second"
    );
    registry.set_enabled("example.second", false).unwrap();
    assert!(
        registry.resolve_zip_provider().is_err(),
        "the actual selected replacement never silently falls back"
    );
    assert_eq!(
        registry
            .effective_contribution(&first)
            .unwrap()
            .plugin
            .manifest
            .id,
        "example.first"
    );
    registry.select_zip_provider(None).unwrap();
    assert!(registry.resolve_zip_provider().is_err());
}

#[test]
fn reviewed_enable_requires_an_explicit_disable_set_and_preserves_grants() {
    let mut registry = CodePluginRegistry::default();
    install(
        &mut registry,
        manifest("example.first", &["example.second"]),
        'a',
    );
    install(&mut registry, manifest("example.second", &[]), 'b');
    registry.set_enabled("example.first", true).unwrap();
    registry.revision = 7;
    let before = registry.clone();
    let actions = vec![PluginChange::SetEnabled {
        plugin_id: "example.second".into(),
        enabled: true,
    }];
    assert!(registry.plan_change(actions.clone(), vec![]).is_err());
    assert_eq!(registry, before);
    let plan = registry
        .plan_change(actions.clone(), vec!["example.first".into()])
        .unwrap();
    assert_eq!(plan.expected_registry_revision(), 7);
    assert_eq!(plan.actions(), actions);
    assert_eq!(plan.disable_plugins(), ["example.first"]);
    assert!(
        plan.lost_contributions()
            .contains(&command("example.first"))
    );
    assert_eq!(plan.affected_packages().len(), 2);
    let next = registry.apply_change_plan(&plan).unwrap();
    assert_eq!(
        registry, before,
        "planning and applying return data without partial mutation"
    );
    assert!(!next.installed[0].enabled);
    assert_eq!(next.installed[0].granted, before.installed[0].granted);
    assert!(next.installed[1].enabled);
    assert_eq!(
        next.revision, 7,
        "only Store owns the CAS revision increment"
    );
    for impact in plan.affected_packages() {
        assert_eq!(impact.before.as_ref().unwrap().package_hash.len(), 64);
        assert_eq!(impact.after.as_ref().unwrap().version, "1.0.0");
    }
}

#[test]
fn reviewed_changes_reject_stale_revision_or_hash_and_never_partially_apply() {
    let mut registry = CodePluginRegistry::default();
    install(&mut registry, manifest("example.first", &[]), 'a');
    registry.set_enabled("example.first", true).unwrap();
    let plan = registry
        .plan_change(
            vec![PluginChange::SetEnabled {
                plugin_id: "example.first".into(),
                enabled: false,
            }],
            vec![],
        )
        .unwrap();
    for change in 0..3 {
        let mut stale = registry.clone();
        match change {
            0 => stale.revision += 1,
            1 => stale.installed[0].package_hash = "b".repeat(64),
            _ => stale.installed[0].granted.clear(),
        }
        let before = stale.clone();
        assert_eq!(
            stale.apply_change_plan(&plan).unwrap_err().kind,
            AppErrorKind::Conflict
        );
        assert_eq!(stale, before);
    }
    let before = registry.clone();
    assert!(
        registry
            .plan_change(
                vec![PluginChange::SetEnabled {
                    plugin_id: "missing.plugin".into(),
                    enabled: true
                }],
                vec!["example.first".into()]
            )
            .is_err()
    );
    assert_eq!(registry, before);
}

#[test]
fn reviewed_archive_replacement_and_slot_migration_are_explicit_and_atomic() {
    let mut registry = CodePluginRegistry::default();
    install(&mut registry, archive("example.first"), 'a');
    let first = reference(ContributionKind::ArchiveEncoder, "example.first", "zip");
    let second = reference(ContributionKind::ArchiveEncoder, "example.second", "zip");
    let mut replacement = archive("example.second");
    replacement.contributes.archive_encoders[0]
        .replaces
        .push(first.clone());
    install(&mut registry, replacement, 'b');
    registry.set_enabled("example.first", true).unwrap();
    registry.set_enabled("example.second", true).unwrap();
    registry.select_zip_provider(Some(&first)).unwrap();
    let plan = registry
        .plan_change(
            vec![
                PluginChange::BindOverride {
                    target: first.clone(),
                    replacement: second.clone(),
                },
                PluginChange::SelectZipProvider {
                    contribution: Some(second.clone()),
                },
            ],
            vec![],
        )
        .unwrap();
    let slot_change = plan.zip_provider_change().unwrap();
    assert_eq!(slot_change.before.as_ref().unwrap().contribution, first);
    assert_eq!(slot_change.after.as_ref().unwrap().contribution, second);
    assert!(plan.lost_contributions().contains(&first));
    let encoded = serde_json::to_value(&plan).unwrap();
    assert_eq!(
        encoded["overrideChanges"][0]["after"]["target"]["packageHash"],
        "a".repeat(64)
    );
    assert_eq!(
        encoded["overrideChanges"][0]["after"]["replacement"]["packageHash"],
        "b".repeat(64)
    );
    assert!(!plan.override_changes()[0].before_active);
    assert!(plan.override_changes()[0].after_active);
    let next = registry.apply_change_plan(&plan).unwrap();
    assert_eq!(next.resolve_zip_provider().unwrap().contribution, second);
    let mut disabled = next.clone();
    disabled.set_enabled("example.second", false).unwrap();
    assert!(disabled.resolve_zip_provider().is_err());
    assert!(disabled.installed[0].enabled);
    assert_eq!(registry.resolve_zip_provider().unwrap().contribution, first);
}

#[test]
fn reviewed_install_grant_enable_and_rollback_retain_original_authority_rules() {
    let registry = CodePluginRegistry::default();
    let plan = registry
        .plan_change(
            vec![
                PluginChange::Install {
                    manifest: manifest("example.first", &[]),
                    package_hash: "a".repeat(64),
                    source: PluginSource::Local,
                },
                PluginChange::Grant {
                    plugin_id: "example.first".into(),
                    granted: vec![Capability::SelectedFilesRead],
                },
                PluginChange::SetEnabled {
                    plugin_id: "example.first".into(),
                    enabled: true,
                },
            ],
            vec![],
        )
        .unwrap();
    let installed = registry.apply_change_plan(&plan).unwrap();
    assert!(installed.installed[0].enabled);
    assert!(plan.affected_packages()[0].before.is_none());
    assert_eq!(
        plan.affected_packages()[0]
            .after
            .as_ref()
            .unwrap()
            .package_hash,
        "a".repeat(64)
    );
    let mut updated_manifest = manifest("example.first", &[]);
    updated_manifest.version = "2.0.0".into();
    let update = installed
        .plan_change(
            vec![PluginChange::Install {
                manifest: updated_manifest,
                package_hash: "b".repeat(64),
                source: PluginSource::Local,
            }],
            vec![],
        )
        .unwrap();
    assert!(
        update
            .lost_contributions()
            .contains(&command("example.first"))
    );
    let updated = installed.apply_change_plan(&update).unwrap();
    assert!(!updated.installed[0].enabled);
    assert!(updated.installed[0].granted.is_empty());
    let rollback = updated
        .plan_change(
            vec![PluginChange::Rollback {
                plugin_id: "example.first".into(),
            }],
            vec![],
        )
        .unwrap();
    let rolled_back = updated.apply_change_plan(&rollback).unwrap();
    assert_eq!(rolled_back.installed[0].package_hash, "a".repeat(64));
    assert!(!rolled_back.installed[0].enabled);
    assert!(rolled_back.installed[0].granted.is_empty());
    let removal = rolled_back
        .plan_change(
            vec![PluginChange::Uninstall {
                plugin_id: "example.first".into(),
            }],
            vec![],
        )
        .unwrap();
    assert!(
        rolled_back
            .apply_change_plan(&removal)
            .unwrap()
            .installed
            .is_empty()
    );
}

#[test]
fn reviewed_override_removal_and_slot_clear_expose_the_actual_loss() {
    let mut registry = CodePluginRegistry::default();
    for (plugin, hash) in [
        (manifest("example.first", &[]), 'a'),
        (with_replacement("example.second", "example.first"), 'b'),
        (archive("example.zip"), 'c'),
    ] {
        let id = plugin.id.clone();
        install(&mut registry, plugin, hash);
        registry.set_enabled(&id, true).unwrap();
    }
    registry
        .bind_override(&command("example.first"), &command("example.second"))
        .unwrap();
    registry
        .select_zip_provider(Some(&reference(
            ContributionKind::ArchiveEncoder,
            "example.zip",
            "zip",
        )))
        .unwrap();
    let plan = registry
        .plan_change(
            vec![
                PluginChange::RemoveOverride {
                    target: command("example.first"),
                },
                PluginChange::SelectZipProvider { contribution: None },
            ],
            vec![],
        )
        .unwrap();
    assert!(
        plan.lost_contributions()
            .contains(&command("example.first"))
    );
    assert!(plan.zip_provider_change().unwrap().after.is_none());
    let encoded = serde_json::to_value(&plan).unwrap();
    assert_eq!(
        encoded["overrideChanges"][0]["before"]["replacement"]["packageHash"],
        "b".repeat(64)
    );
    assert_eq!(encoded["overrideChanges"][0]["after"], Value::Null);
    for id in ["example.first", "example.second", "example.zip"] {
        assert!(
            plan.affected_packages()
                .iter()
                .any(|impact| impact.plugin_id == id),
            "missing affected {id}"
        );
    }
    let next = registry.apply_change_plan(&plan).unwrap();
    assert_eq!(
        next.effective_contribution(&command("example.first"))
            .unwrap()
            .contribution,
        command("example.first")
    );
    assert!(next.resolve_zip_provider().is_err());
}

#[test]
fn dormant_chain_cannot_become_active_through_any_enable_mutation() {
    let mut registry = CodePluginRegistry::default();
    for (plugin, hash) in [
        (manifest("example.first", &[]), 'a'),
        (with_replacement("example.second", "example.first"), 'b'),
        (with_replacement("example.third", "example.second"), 'c'),
    ] {
        let id = plugin.id.clone();
        install(&mut registry, plugin, hash);
        if id != "example.third" {
            registry.set_enabled(&id, true).unwrap();
        }
    }
    registry.overrides = vec![
        ContributionOverride {
            target: binding(command("example.first"), 'a'),
            replacement: binding(command("example.second"), 'b'),
        },
        ContributionOverride {
            target: binding(command("example.second"), 'b'),
            replacement: binding(command("example.third"), 'c'),
        },
    ];
    registry.validate().unwrap();
    let before = registry.clone();
    assert!(registry.set_enabled("example.third", true).is_err());
    assert_eq!(registry, before);
    assert!(
        registry
            .plan_change(
                vec![PluginChange::SetEnabled {
                    plugin_id: "example.third".into(),
                    enabled: true
                }],
                vec![]
            )
            .is_err()
    );
    assert_eq!(registry, before);
    let plan = registry
        .plan_change(
            vec![
                PluginChange::SetEnabled {
                    plugin_id: "example.third".into(),
                    enabled: true,
                },
                PluginChange::RemoveOverride {
                    target: command("example.first"),
                },
            ],
            vec![],
        )
        .unwrap();
    assert!(registry.apply_change_plan(&plan).unwrap().installed[2].enabled);
}

#[test]
fn invalid_review_disable_lists_and_permission_actions_fail_without_mutation() {
    let mut registry = CodePluginRegistry::default();
    install(&mut registry, manifest("example.first", &[]), 'a');
    let before = registry.clone();
    for (actions, disabled) in [
        (vec![], vec!["example.first".into(), "example.first".into()]),
        (
            vec![PluginChange::SetEnabled {
                plugin_id: "example.first".into(),
                enabled: true,
            }],
            vec!["example.first".into()],
        ),
        (
            vec![PluginChange::Grant {
                plugin_id: "example.first".into(),
                granted: vec![Capability::ArchiveOutputWrite],
            }],
            vec![],
        ),
    ] {
        assert!(registry.plan_change(actions, disabled).is_err());
        assert_eq!(registry, before);
    }
}

#[test]
fn selection_invalidation_is_an_impact_even_if_the_stored_ref_is_retained() {
    let mut registry = CodePluginRegistry::default();
    install(&mut registry, archive("example.zip"), 'a');
    registry.set_enabled("example.zip", true).unwrap();
    registry
        .select_zip_provider(Some(&reference(
            ContributionKind::ArchiveEncoder,
            "example.zip",
            "zip",
        )))
        .unwrap();
    let plan = registry
        .plan_change(
            vec![PluginChange::SetEnabled {
                plugin_id: "example.zip".into(),
                enabled: false,
            }],
            vec![],
        )
        .unwrap();
    let slot = plan.zip_provider_change().unwrap();
    assert_eq!(slot.before, slot.after);
    assert!(slot.before_available);
    assert!(!slot.after_available);
    let next = registry.apply_change_plan(&plan).unwrap();
    assert!(next.resolve_zip_provider().is_err());
    assert!(next.zip_provider.is_some());
}

#[test]
fn reinstall_and_rollback_revoke_relation_consent_even_when_content_hash_reappears() {
    let first = reference(ContributionKind::ArchiveEncoder, "example.first", "zip");
    let second = reference(ContributionKind::ArchiveEncoder, "example.second", "zip");
    for rollback in [false, true] {
        let mut registry = CodePluginRegistry::default();
        install(&mut registry, archive("example.first"), 'a');
        let mut replacement = archive("example.second");
        replacement.contributes.archive_encoders[0]
            .replaces
            .push(first.clone());
        install(&mut registry, replacement.clone(), 'b');
        if rollback {
            replacement.version = "2.0.0".into();
            install(&mut registry, replacement.clone(), 'c');
        }
        registry.set_enabled("example.first", true).unwrap();
        registry.set_enabled("example.second", true).unwrap();
        registry.bind_override(&first, &second).unwrap();
        registry.select_zip_provider(Some(&second)).unwrap();
        if rollback {
            registry.rollback("example.second").unwrap();
        } else {
            registry
                .install(replacement, "b".repeat(64), PluginSource::Local)
                .unwrap();
        }
        assert!(
            registry.overrides.is_empty(),
            "package replacement revokes old relation consent"
        );
        assert!(
            registry.zip_provider.is_none(),
            "package replacement revokes its selected slot"
        );
        registry
            .grant(
                "example.second",
                vec![Capability::ArchiveInputRead, Capability::ArchiveOutputWrite],
            )
            .unwrap();
        registry.set_enabled("example.second", true).unwrap();
        assert_eq!(
            registry
                .effective_contribution(&first)
                .unwrap()
                .contribution,
            first
        );
        assert!(registry.resolve_zip_provider().is_err());
    }
}
