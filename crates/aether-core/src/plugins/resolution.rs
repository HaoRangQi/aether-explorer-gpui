//! 精确贡献路由和显式用户选择；包名、标题与 handler 不参与身份比较。
use super::{
    CodePluginRegistry, InstalledCodePlugin, PluginChange, PluginChangePlan, PluginOverrideChange,
    PluginPackageImpact, PluginPackageState, PluginZipProviderChange,
    code::{has_permissions, validate_package_hash},
    invalid,
};
use crate::{AppError, AppErrorKind, Result};
use aether_plugin_protocol::{ContributionKind, ContributionRef, ZIP_ARCHIVE_SLOT};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ContributionBinding {
    pub contribution: ContributionRef,
    pub package_hash: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ContributionOverride {
    pub target: ContributionBinding,
    pub replacement: ContributionBinding,
}

#[derive(Clone, Debug)]
pub struct ResolvedContribution<'a> {
    pub plugin: &'a InstalledCodePlugin,
    pub contribution: ContributionRef,
    pub handler: &'a str,
    pub package_hash: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DormantReason {
    MissingPlugin,
    MissingContribution,
    PackageChanged,
    Disabled,
    PermissionRequired,
    UndeclaredReplacement,
    IncompatibleReplacement,
    Shadowed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginRelationDiagnostic {
    pub target: ContributionRef,
    pub replacement: Option<ContributionRef>,
    pub reason: DormantReason,
}

struct ContributionMetadata<'a> {
    handler: &'a str,
    replaces: &'a [ContributionRef],
    extensions: &'a [String],
    slot: Option<&'a str>,
}

impl CodePluginRegistry {
    pub fn plan_change(
        &self,
        actions: Vec<PluginChange>,
        disable_plugins: Vec<String>,
    ) -> Result<PluginChangePlan> {
        self.validate()?;
        if actions.len() > 256 || disable_plugins.len() > 16 {
            return Err(invalid(
                "A reviewed change allows at most 256 actions and 16 explicitly disabled packages",
            ));
        }
        let mut unique = HashSet::new();
        if disable_plugins.iter().any(|id| !unique.insert(id)) {
            return Err(invalid("Explicitly disabled plugin IDs must be unique"));
        }
        if actions.iter().any(|action| matches!(action, PluginChange::SetEnabled { plugin_id, enabled: true } if unique.contains(plugin_id))) {
            return Err(invalid("A reviewed change cannot both disable and enable the same plugin"));
        }
        let next = self.reviewed_result(&actions, &disable_plugins)?;
        let lost_contributions = self
            .contribution_refs()
            .into_iter()
            .filter(|reference| {
                let before = self.effective_binding(reference);
                before.is_some() && before != next.effective_binding(reference)
            })
            .collect::<Vec<_>>();
        let mut touched = BTreeSet::new();
        touched.extend(disable_plugins.iter().cloned());
        for action in &actions {
            action.add_touched(&mut touched);
            if let PluginChange::RemoveOverride { target } = action
                && let Some(binding) = self
                    .overrides
                    .iter()
                    .find(|item| item.target.contribution == *target)
            {
                touched.insert(binding.replacement.contribution.plugin_id.clone());
            }
        }
        touched.extend(lost_contributions.iter().map(|item| item.plugin_id.clone()));
        let slot = PluginZipProviderChange {
            before: self.zip_provider.clone(),
            after: next.zip_provider.clone(),
            before_available: self.resolve_zip_provider().is_ok(),
            after_available: next.resolve_zip_provider().is_ok(),
        };
        let zip_provider_change = (slot.before != slot.after
            || slot.before_available != slot.after_available)
            .then_some(slot);
        if let Some(slot) = &zip_provider_change {
            touched.extend(
                slot.before
                    .iter()
                    .chain(&slot.after)
                    .map(|binding| binding.contribution.plugin_id.clone()),
            );
        }
        let all_ids = self
            .installed
            .iter()
            .chain(&next.installed)
            .map(|p| p.manifest.id.clone())
            .collect::<BTreeSet<_>>();
        let affected_packages = all_ids
            .into_iter()
            .filter_map(|id| {
                let before = self.installed.iter().find(|p| p.manifest.id == id);
                let after = next.installed.iter().find(|p| p.manifest.id == id);
                (before != after || touched.contains(&id)).then(|| PluginPackageImpact {
                    plugin_id: id,
                    before: before.map(package_state),
                    after: after.map(package_state),
                })
            })
            .collect();
        Ok(PluginChangePlan {
            expected_registry_revision: self.revision,
            actions,
            disable_plugins,
            affected_packages,
            lost_contributions,
            zip_provider_change,
            override_changes: self.override_changes_to(&next),
            expected_state: self.clone(),
        })
    }

    fn override_changes_to(&self, next: &Self) -> Vec<PluginOverrideChange> {
        let targets = self
            .overrides
            .iter()
            .chain(&next.overrides)
            .map(|item| item.target.contribution.clone())
            .collect::<BTreeSet<_>>();
        targets
            .into_iter()
            .filter_map(|target| {
                let before = self
                    .overrides
                    .iter()
                    .find(|item| item.target.contribution == target);
                let after = next
                    .overrides
                    .iter()
                    .find(|item| item.target.contribution == target);
                let before_active = before.is_some_and(|item| self.override_reason(item).is_none());
                let after_active = after.is_some_and(|item| next.override_reason(item).is_none());
                (before != after || before_active != after_active).then(|| PluginOverrideChange {
                    target,
                    before: before.cloned(),
                    after: after.cloned(),
                    before_active,
                    after_active,
                })
            })
            .collect()
    }

    pub fn apply_change_plan(&self, plan: &PluginChangePlan) -> Result<Self> {
        if self.revision != plan.expected_registry_revision || self != &plan.expected_state {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Plugin registry or package identity changed after review",
            )
            .with_code("plugin.review_conflict"));
        }
        let fresh = self.plan_change(plan.actions.clone(), plan.disable_plugins.clone())?;
        if fresh != *plan {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Plugin change impact changed after review",
            )
            .with_code("plugin.review_conflict"));
        }
        self.reviewed_result(&plan.actions, &plan.disable_plugins)
    }

    fn reviewed_result(
        &self,
        actions: &[PluginChange],
        disable_plugins: &[String],
    ) -> Result<Self> {
        let mut next = self.clone();
        for id in disable_plugins {
            next.plugin_mut(id)?.enabled = false;
        }
        // 显式 slot 选择最后解析，以便一次审阅原子批准新的贡献关系和实际编码器。
        for action in actions {
            if !matches!(action, PluginChange::SelectZipProvider { .. }) {
                next.apply_reviewed_action(action)?;
            }
        }
        next.validate()?;
        for action in actions {
            if let PluginChange::SelectZipProvider { contribution } = action {
                next.select_zip_provider(contribution.as_ref())?;
            }
        }
        next.validate()?;
        Ok(next)
    }

    fn apply_reviewed_action(&mut self, action: &PluginChange) -> Result<()> {
        match action {
            PluginChange::Install {
                manifest,
                package_hash,
                source,
            } => self.install_unchecked(manifest.clone(), package_hash.clone(), *source),
            PluginChange::Grant { plugin_id, granted } => {
                self.grant_unchecked(plugin_id, granted.clone())
            }
            PluginChange::SetEnabled { plugin_id, enabled } => {
                self.plugin_mut(plugin_id)?.enabled = *enabled;
                Ok(())
            }
            PluginChange::Rollback { plugin_id } => self.rollback_unchecked(plugin_id),
            PluginChange::Uninstall { plugin_id } => self.uninstall_unchecked(plugin_id),
            PluginChange::BindOverride {
                target,
                replacement,
            } => {
                let binding = self.approved_override(target, replacement)?;
                self.overrides.push(binding);
                Ok(())
            }
            PluginChange::RemoveOverride { target } => {
                let index = self
                    .overrides
                    .iter()
                    .position(|item| item.target.contribution == *target)
                    .ok_or_else(|| {
                        AppError::new(
                            AppErrorKind::NotFound,
                            "Contribution override is not installed",
                        )
                    })?;
                self.overrides.remove(index);
                Ok(())
            }
            PluginChange::SelectZipProvider { .. } => Ok(()),
        }
    }

    fn contribution_refs(&self) -> Vec<ContributionRef> {
        self.installed
            .iter()
            .flat_map(|plugin| {
                let contributes = &plugin.manifest.contributes;
                contributes
                    .commands
                    .iter()
                    .map(|item| (ContributionKind::Command, &item.id))
                    .chain(
                        contributes
                            .previews
                            .iter()
                            .map(|item| (ContributionKind::Preview, &item.id)),
                    )
                    .chain(
                        contributes
                            .archive_encoders
                            .iter()
                            .map(|item| (ContributionKind::ArchiveEncoder, &item.id)),
                    )
                    .map(|(kind, id)| ContributionRef {
                        kind,
                        plugin_id: plugin.manifest.id.clone(),
                        contribution_id: id.clone(),
                    })
            })
            .collect()
    }

    fn effective_binding(&self, reference: &ContributionRef) -> Option<ContributionBinding> {
        self.effective_contribution(reference)
            .ok()
            .map(|actual| ContributionBinding {
                contribution: actual.contribution,
                package_hash: actual.package_hash.to_owned(),
            })
    }

    /// 精确入口最多转到一个已批准的替代贡献，不传递其他替代权。
    pub fn effective_contribution(
        &self,
        requested: &ContributionRef,
    ) -> Result<ResolvedContribution<'_>> {
        self.validate_relations()?;
        self.direct_contribution(requested)?;
        let actual = self
            .overrides
            .iter()
            .find(|item| {
                item.target.contribution == *requested && self.override_reason(item).is_none()
            })
            .map_or(requested, |item| &item.replacement.contribution);
        self.direct_contribution(actual)
    }

    /// 未选择或选择失效均明确失败；不根据安装顺序寻找其他编码器。
    pub fn resolve_zip_provider(&self) -> Result<ResolvedContribution<'_>> {
        let selected = self.zip_provider.as_ref().ok_or_else(|| {
            AppError::new(
                AppErrorKind::NotFound,
                "Select a ZIP archive plugin before creating an archive",
            )
            .with_code("archive.provider_required")
        })?;
        if let Some(reason) = self.selected_provider_reason(selected) {
            return Err(unavailable(reason));
        }
        if selected.contribution.kind != ContributionKind::ArchiveEncoder {
            return Err(invalid("ZIP provider must refer to an archive encoder"));
        }
        self.validate_relations()?;
        self.direct_contribution(&selected.contribution)
    }

    pub fn select_zip_provider(&mut self, contribution: Option<&ContributionRef>) -> Result<()> {
        self.transact(|next| {
            next.zip_provider = contribution
                .map(|reference| {
                    if reference.kind != ContributionKind::ArchiveEncoder {
                        return Err(invalid("ZIP provider must refer to an archive encoder"));
                    }
                    let actual = next.effective_contribution(reference)?;
                    Ok(ContributionBinding {
                        contribution: actual.contribution,
                        package_hash: actual.package_hash.to_owned(),
                    })
                })
                .transpose()?;
            Ok(())
        })
    }

    pub fn bind_override(
        &mut self,
        target: &ContributionRef,
        replacement: &ContributionRef,
    ) -> Result<()> {
        self.transact(|next| {
            let binding = next.approved_override(target, replacement)?;
            next.overrides.push(binding);
            Ok(())
        })
    }

    pub fn remove_override(&mut self, target: &ContributionRef) -> Result<()> {
        self.transact(|next| {
            let index = next
                .overrides
                .iter()
                .position(|item| item.target.contribution == *target)
                .ok_or_else(|| {
                    AppError::new(
                        AppErrorKind::NotFound,
                        "Contribution override is not installed",
                    )
                })?;
            next.overrides.remove(index);
            Ok(())
        })
    }

    pub fn relation_diagnostics(&self) -> Vec<PluginRelationDiagnostic> {
        let mut diagnostics = Vec::new();
        if let Some(selected) = &self.zip_provider
            && let Some(reason) = self.selected_provider_reason(selected)
        {
            diagnostics.push(PluginRelationDiagnostic {
                target: selected.contribution.clone(),
                replacement: None,
                reason,
            });
        }
        diagnostics.extend(self.overrides.iter().filter_map(|item| {
            self.override_reason(item)
                .map(|reason| PluginRelationDiagnostic {
                    target: item.target.contribution.clone(),
                    replacement: Some(item.replacement.contribution.clone()),
                    reason,
                })
        }));
        for replacement in self.contribution_refs() {
            if let Some((_, metadata)) = self.lookup_contribution(&replacement) {
                for target in metadata.replaces {
                    if self.lookup_contribution(target).is_none()
                        && !self.overrides.iter().any(|item| {
                            item.target.contribution == *target
                                && item.replacement.contribution == replacement
                        })
                    {
                        let reason = if self
                            .installed
                            .iter()
                            .any(|plugin| plugin.manifest.id == target.plugin_id)
                        {
                            DormantReason::MissingContribution
                        } else {
                            DormantReason::MissingPlugin
                        };
                        diagnostics.push(PluginRelationDiagnostic {
                            target: target.clone(),
                            replacement: Some(replacement.clone()),
                            reason,
                        });
                    }
                }
            }
        }
        diagnostics
    }

    pub(super) fn validate_relations(&self) -> Result<()> {
        if let Some(binding) = &self.zip_provider {
            validate_binding(binding)?;
            if binding.contribution.kind != ContributionKind::ArchiveEncoder {
                return Err(invalid("ZIP provider must refer to an archive encoder"));
            }
        }
        if self.overrides.len() > 128 {
            return Err(invalid(
                "At most 128 contribution overrides can be approved",
            ));
        }
        let mut targets = HashSet::new();
        for item in &self.overrides {
            validate_binding(&item.target)?;
            validate_binding(&item.replacement)?;
            if item.target.contribution.kind != item.replacement.contribution.kind
                || item.target.contribution == item.replacement.contribution
                || !targets.insert(&item.target.contribution)
            {
                return Err(invalid(
                    "Overrides require one same-kind, non-self replacement per target",
                ));
            }
        }
        let active = self
            .overrides
            .iter()
            .filter(|item| self.override_reason(item).is_none())
            .collect::<Vec<_>>();
        if active.iter().any(|item| {
            active
                .iter()
                .any(|other| item.replacement.contribution == other.target.contribution)
        }) {
            return Err(invalid(
                "Active contribution overrides cannot form a cycle or chain",
            ));
        }
        Ok(())
    }

    fn direct_contribution(&self, reference: &ContributionRef) -> Result<ResolvedContribution<'_>> {
        reference
            .validate()
            .map_err(|error| invalid(error.to_string()))?;
        let (plugin, metadata) = self
            .lookup_contribution(reference)
            .ok_or_else(|| unavailable(DormantReason::MissingContribution))?;
        if !plugin.enabled {
            return Err(unavailable(DormantReason::Disabled));
        }
        if !has_permissions(plugin) {
            return Err(unavailable(DormantReason::PermissionRequired));
        }
        Ok(ResolvedContribution {
            plugin,
            contribution: reference.clone(),
            handler: metadata.handler,
            package_hash: &plugin.package_hash,
        })
    }

    fn active_binding(&self, reference: &ContributionRef) -> Result<ContributionBinding> {
        let resolved = self.direct_contribution(reference)?;
        Ok(ContributionBinding {
            contribution: reference.clone(),
            package_hash: resolved.package_hash.to_owned(),
        })
    }

    fn approved_override(
        &self,
        target: &ContributionRef,
        replacement: &ContributionRef,
    ) -> Result<ContributionOverride> {
        let binding = ContributionOverride {
            target: self.active_binding(target)?,
            replacement: self.active_binding(replacement)?,
        };
        if let Some(reason) = self.override_reason(&binding) {
            return Err(unavailable(reason));
        }
        Ok(binding)
    }

    fn binding_reason(&self, binding: &ContributionBinding) -> Option<DormantReason> {
        let Some(plugin) = self
            .installed
            .iter()
            .find(|plugin| plugin.manifest.id == binding.contribution.plugin_id)
        else {
            return Some(DormantReason::MissingPlugin);
        };
        if plugin.package_hash != binding.package_hash {
            return Some(DormantReason::PackageChanged);
        }
        if self.lookup_contribution(&binding.contribution).is_none() {
            return Some(DormantReason::MissingContribution);
        }
        if !plugin.enabled {
            return Some(DormantReason::Disabled);
        }
        if !has_permissions(plugin) {
            return Some(DormantReason::PermissionRequired);
        }
        None
    }

    fn selected_provider_reason(&self, binding: &ContributionBinding) -> Option<DormantReason> {
        self.binding_reason(binding).or_else(|| {
            self.overrides
                .iter()
                .any(|item| {
                    item.target.contribution == binding.contribution
                        && self.override_reason(item).is_none()
                })
                .then_some(DormantReason::Shadowed)
        })
    }

    fn override_reason(&self, item: &ContributionOverride) -> Option<DormantReason> {
        if let Some(reason) = self
            .binding_reason(&item.target)
            .or_else(|| self.binding_reason(&item.replacement))
        {
            return Some(reason);
        }
        let (_, target) = self.lookup_contribution(&item.target.contribution)?;
        let (_, replacement) = self.lookup_contribution(&item.replacement.contribution)?;
        if !replacement.replaces.contains(&item.target.contribution) {
            return Some(DormantReason::UndeclaredReplacement);
        }
        if item.target.contribution.kind != item.replacement.contribution.kind
            || (item.target.contribution.kind == ContributionKind::Preview
                && target
                    .extensions
                    .iter()
                    .any(|extension| !replacement.extensions.contains(extension)))
            || (item.target.contribution.kind == ContributionKind::ArchiveEncoder
                && target.slot != replacement.slot)
        {
            return Some(DormantReason::IncompatibleReplacement);
        }
        None
    }

    fn lookup_contribution(
        &self,
        reference: &ContributionRef,
    ) -> Option<(&InstalledCodePlugin, ContributionMetadata<'_>)> {
        let plugin = self
            .installed
            .iter()
            .find(|plugin| plugin.manifest.id == reference.plugin_id)?;
        let contributes = &plugin.manifest.contributes;
        let metadata = match reference.kind {
            ContributionKind::Command => contributes
                .commands
                .iter()
                .find(|item| item.id == reference.contribution_id)
                .map(|item| ContributionMetadata {
                    handler: &item.handler,
                    replaces: &item.replaces,
                    extensions: &[],
                    slot: None,
                }),
            ContributionKind::Preview => contributes
                .previews
                .iter()
                .find(|item| item.id == reference.contribution_id)
                .map(|item| ContributionMetadata {
                    handler: &item.handler,
                    replaces: &item.replaces,
                    extensions: &item.extensions,
                    slot: None,
                }),
            ContributionKind::ArchiveEncoder => contributes
                .archive_encoders
                .iter()
                .find(|item| item.id == reference.contribution_id && item.slot == ZIP_ARCHIVE_SLOT)
                .map(|item| ContributionMetadata {
                    handler: &item.handler,
                    replaces: &item.replaces,
                    extensions: &[],
                    slot: Some(&item.slot),
                }),
        }?;
        Some((plugin, metadata))
    }
}

impl PluginChange {
    fn add_touched(&self, ids: &mut BTreeSet<String>) {
        match self {
            Self::Install { manifest, .. } => {
                ids.insert(manifest.id.clone());
            }
            Self::Grant { plugin_id, .. }
            | Self::SetEnabled { plugin_id, .. }
            | Self::Rollback { plugin_id }
            | Self::Uninstall { plugin_id } => {
                ids.insert(plugin_id.clone());
            }
            Self::SelectZipProvider { contribution } => {
                if let Some(reference) = contribution {
                    ids.insert(reference.plugin_id.clone());
                }
            }
            Self::BindOverride {
                target,
                replacement,
            } => {
                ids.insert(target.plugin_id.clone());
                ids.insert(replacement.plugin_id.clone());
            }
            Self::RemoveOverride { target } => {
                ids.insert(target.plugin_id.clone());
            }
        }
    }
}

fn package_state(plugin: &InstalledCodePlugin) -> PluginPackageState {
    PluginPackageState {
        version: plugin.manifest.version.clone(),
        package_hash: plugin.package_hash.clone(),
        enabled: plugin.enabled,
        granted: plugin.granted.clone(),
    }
}

fn validate_binding(binding: &ContributionBinding) -> Result<()> {
    binding
        .contribution
        .validate()
        .map_err(|error| invalid(error.to_string()))?;
    validate_package_hash(&binding.package_hash)
}

fn unavailable(reason: DormantReason) -> AppError {
    let kind = if reason == DormantReason::PermissionRequired {
        AppErrorKind::PermissionDenied
    } else {
        AppErrorKind::NotFound
    };
    AppError::new(
        kind,
        format!("Plugin contribution is unavailable: {reason:?}"),
    )
    .with_code("plugin.contribution_unavailable")
}
