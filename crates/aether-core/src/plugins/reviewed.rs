//! 宿主可展示但不能自行构造的审阅合同；状态计算由 Registry 负责。
use super::{CodePluginRegistry, ContributionBinding, ContributionOverride, PluginSource};
use aether_plugin_protocol::{Capability, ContributionRef, PluginManifest};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum PluginChange {
    Install {
        manifest: PluginManifest,
        package_hash: String,
        source: PluginSource,
    },
    Grant {
        plugin_id: String,
        granted: Vec<Capability>,
    },
    SetEnabled {
        plugin_id: String,
        enabled: bool,
    },
    SelectZipProvider {
        contribution: Option<ContributionRef>,
    },
    BindOverride {
        target: ContributionRef,
        replacement: ContributionRef,
    },
    RemoveOverride {
        target: ContributionRef,
    },
    Rollback {
        plugin_id: String,
    },
    Uninstall {
        plugin_id: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginPackageState {
    pub version: String,
    pub package_hash: String,
    pub enabled: bool,
    pub granted: Vec<Capability>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginPackageImpact {
    pub plugin_id: String,
    pub before: Option<PluginPackageState>,
    pub after: Option<PluginPackageState>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginZipProviderChange {
    pub before: Option<ContributionBinding>,
    pub after: Option<ContributionBinding>,
    pub before_available: bool,
    pub after_available: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginOverrideChange {
    pub target: ContributionRef,
    pub before: Option<ContributionOverride>,
    pub after: Option<ContributionOverride>,
    pub before_active: bool,
    pub after_active: bool,
}

/// 只能由 Core 构造；调用方展示后保留原对象，在同一 revision/hash 下提交。
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginChangePlan {
    pub(super) expected_registry_revision: u64,
    pub(super) actions: Vec<PluginChange>,
    pub(super) disable_plugins: Vec<String>,
    pub(super) affected_packages: Vec<PluginPackageImpact>,
    pub(super) lost_contributions: Vec<ContributionRef>,
    pub(super) zip_provider_change: Option<PluginZipProviderChange>,
    pub(super) override_changes: Vec<PluginOverrideChange>,
    #[serde(skip)]
    pub(super) expected_state: CodePluginRegistry,
}

impl PluginChangePlan {
    pub fn expected_registry_revision(&self) -> u64 {
        self.expected_registry_revision
    }
    pub fn actions(&self) -> &[PluginChange] {
        &self.actions
    }
    pub fn disable_plugins(&self) -> &[String] {
        &self.disable_plugins
    }
    pub fn affected_packages(&self) -> &[PluginPackageImpact] {
        &self.affected_packages
    }
    pub fn lost_contributions(&self) -> &[ContributionRef] {
        &self.lost_contributions
    }
    pub fn zip_provider_change(&self) -> Option<&PluginZipProviderChange> {
        self.zip_provider_change.as_ref()
    }
    pub fn override_changes(&self) -> &[PluginOverrideChange] {
        &self.override_changes
    }
}
