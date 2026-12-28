//! 代码包元数据与授权规则；组件文件由运行层按内容地址管理。
use super::{ContributionBinding, ContributionOverride, invalid};
use crate::{AppError, AppErrorKind, Result};
use aether_plugin_protocol::{Capability, PluginManifest};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

const MAX_PLUGINS: usize = 16;
const MAX_REGISTRY_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PluginSource {
    Official,
    Local,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CodePluginVersion {
    pub manifest: PluginManifest,
    pub package_hash: String,
    pub source: PluginSource,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InstalledCodePlugin {
    pub manifest: PluginManifest,
    pub package_hash: String,
    pub source: PluginSource,
    pub enabled: bool,
    pub granted: Vec<Capability>,
    pub previous: Option<CodePluginVersion>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct CodePluginRegistry {
    /// CAS revision 属于 Store 行，不复制到 JSON payload。
    #[serde(skip)]
    pub revision: u64,
    pub format_version: u32,
    pub installed: Vec<InstalledCodePlugin>,
    pub preferred_previews: BTreeMap<String, String>,
    pub zip_provider: Option<ContributionBinding>,
    pub overrides: Vec<ContributionOverride>,
}

impl Default for CodePluginRegistry {
    fn default() -> Self {
        Self {
            revision: 0,
            format_version: 2,
            installed: Vec::new(),
            preferred_previews: BTreeMap::new(),
            zip_provider: None,
            overrides: Vec::new(),
        }
    }
}

impl CodePluginRegistry {
    pub fn validate(&self) -> Result<()> {
        if self.format_version != 2 {
            return Err(invalid(
                "Unsupported code plugin registry formatVersion; expected 2",
            ));
        }
        if self.installed.len() > MAX_PLUGINS {
            return Err(invalid("At most 16 code plugins can be installed"));
        }
        if self.preferred_previews.len() > 128
            || self
                .preferred_previews
                .iter()
                .any(|(extension, id)| !valid_extension(extension) || !valid_qualified_id(id))
        {
            return Err(invalid(
                "Preview preferences require at most 128 valid extension/provider pairs",
            ));
        }
        let mut ids = HashSet::new();
        for plugin in &self.installed {
            validate_version(&plugin.manifest, &plugin.package_hash)?;
            if !ids.insert(&plugin.manifest.id) {
                return Err(invalid("Duplicate installed code plugin ID"));
            }
            validate_grants(&plugin.manifest, &plugin.granted)?;
            if plugin.enabled && !has_permissions(plugin) {
                return Err(permission_denied());
            }
            if let Some(previous) = &plugin.previous {
                validate_version(&previous.manifest, &previous.package_hash)?;
                if previous.manifest.id != plugin.manifest.id {
                    return Err(invalid("Previous version belongs to a different plugin"));
                }
            }
        }
        let mut replacements = HashSet::new();
        if self
            .installed
            .iter()
            .filter(|p| p.enabled && p.manifest.contributes.ai_codec.is_some())
            .count()
            > 1
        {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Only one AI codec can be enabled",
            ));
        }
        for (index, plugin) in self.installed.iter().enumerate().filter(|(_, p)| p.enabled) {
            for hook in &plugin.manifest.contributes.behaviors {
                if hook.mode == aether_plugin_protocol::behavior::Mode::Replace
                    && !replacements.insert(hook.target)
                {
                    return Err(AppError::new(
                        AppErrorKind::Conflict,
                        format!(
                            "Only one replacement can be enabled for {}",
                            hook.target.id()
                        ),
                    ));
                }
            }
            if self.installed[index + 1..].iter().any(|other| {
                other.enabled
                    && (plugin.manifest.conflicts.contains(&other.manifest.id)
                        || other.manifest.conflicts.contains(&plugin.manifest.id))
            }) {
                return Err(AppError::new(
                    AppErrorKind::Conflict,
                    "Conflicting code plugins cannot be enabled together",
                )
                .with_code("plugin.package_conflict"));
            }
        }
        self.validate_relations()?;
        if serde_json::to_vec(self)?.len() > MAX_REGISTRY_BYTES {
            return Err(invalid("Code plugin registry exceeds 4 MiB"));
        }
        Ok(())
    }

    /// 安装和更新只记录已校验包；所有来源都需要重新审阅权限与显式启用。
    pub fn install(
        &mut self,
        manifest: PluginManifest,
        package_hash: String,
        source: PluginSource,
    ) -> Result<()> {
        self.transact(|next| next.install_unchecked(manifest, package_hash, source))
    }

    pub(super) fn install_unchecked(
        &mut self,
        manifest: PluginManifest,
        package_hash: String,
        source: PluginSource,
    ) -> Result<()> {
        validate_version(&manifest, &package_hash)?;
        self.revoke_package_bindings(&manifest.id);
        let current = self
            .installed
            .iter_mut()
            .find(|p| p.manifest.id == manifest.id);
        let mut plugin = InstalledCodePlugin {
            manifest,
            package_hash,
            source,
            enabled: false,
            granted: Vec::new(),
            previous: None,
        };
        if let Some(current) = current {
            plugin.previous = if current.package_hash != plugin.package_hash {
                Some(CodePluginVersion {
                    manifest: current.manifest.clone(),
                    package_hash: current.package_hash.clone(),
                    source: current.source,
                })
            } else {
                current.previous.clone()
            };
            *current = plugin;
        } else {
            self.installed.push(plugin);
        }
        Ok(())
    }

    pub fn grant(&mut self, id: &str, granted: Vec<Capability>) -> Result<()> {
        self.transact(|next| next.grant_unchecked(id, granted))
    }

    pub(super) fn grant_unchecked(&mut self, id: &str, granted: Vec<Capability>) -> Result<()> {
        let plugin = self.plugin_mut(id)?;
        validate_grants(&plugin.manifest, &granted)?;
        plugin.granted = granted;
        if !has_permissions(plugin) {
            plugin.enabled = false;
        }
        Ok(())
    }

    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<()> {
        self.transact(|next| {
            let plugin = next.plugin_mut(id)?;
            if enabled && !has_permissions(plugin) {
                return Err(permission_denied());
            }
            plugin.enabled = enabled;
            Ok(())
        })
    }

    /// 回退不恢复旧授权；重新启用前仍须审阅旧版本的能力请求。
    pub fn rollback(&mut self, id: &str) -> Result<()> {
        self.transact(|next| next.rollback_unchecked(id))
    }

    pub(super) fn rollback_unchecked(&mut self, id: &str) -> Result<()> {
        let plugin = self.plugin_mut(id)?;
        let previous = plugin.previous.take().ok_or_else(|| {
            AppError::new(
                AppErrorKind::NotFound,
                "No previous plugin version is available",
            )
        })?;
        plugin.previous = Some(CodePluginVersion {
            manifest: std::mem::replace(&mut plugin.manifest, previous.manifest),
            package_hash: std::mem::replace(&mut plugin.package_hash, previous.package_hash),
            source: std::mem::replace(&mut plugin.source, previous.source),
        });
        plugin.enabled = false;
        plugin.granted.clear();
        self.revoke_package_bindings(id);
        Ok(())
    }

    pub fn uninstall(&mut self, id: &str) -> Result<()> {
        self.transact(|next| next.uninstall_unchecked(id))
    }

    pub(super) fn uninstall_unchecked(&mut self, id: &str) -> Result<()> {
        let index = self
            .installed
            .iter()
            .position(|p| p.manifest.id == id)
            .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "Code plugin is not installed"))?;
        self.installed.remove(index);
        self.preferred_previews.retain(|_, provider| {
            provider
                .split_once(':')
                .is_none_or(|(plugin_id, _)| plugin_id != id)
        });
        Ok(())
    }

    pub fn prefer_preview(&mut self, extension: &str, qualified_id: Option<&str>) -> Result<()> {
        if !valid_extension(extension) {
            return Err(invalid(
                "Preview extension must contain 1–16 lowercase letters or digits",
            ));
        }
        let mut next = self.clone();
        if let Some(id) = qualified_id {
            if !valid_qualified_id(id) || !next.has_preview(extension, id, false) {
                return Err(invalid(
                    "Preview provider is not installed or does not support this extension",
                ));
            }
            next.preferred_previews
                .insert(extension.to_owned(), id.to_owned());
        } else {
            next.preferred_previews.remove(extension);
        }
        next.validate()?;
        *self = next;
        Ok(())
    }

    /// 已卸载、停用或新版不再提供的 provider 始终回到内置预览器。
    pub fn preferred_preview(&self, extension: &str) -> Option<&str> {
        self.preferred_previews
            .get(extension)
            .filter(|id| self.has_preview(extension, id, true))
            .map(String::as_str)
    }

    fn has_preview(&self, extension: &str, id: &str, enabled_only: bool) -> bool {
        self.installed
            .iter()
            .filter(|plugin| !enabled_only || plugin.enabled)
            .any(|plugin| {
                plugin.manifest.contributes.previews.iter().any(|provider| {
                    plugin.manifest.qualified_preview_id(&provider.id) == id
                        && provider
                            .extensions
                            .iter()
                            .any(|supported| supported == extension)
                })
            })
    }

    pub(super) fn transact(&mut self, change: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        let mut next = self.clone();
        change(&mut next)?;
        next.validate()?;
        *self = next;
        Ok(())
    }

    fn revoke_package_bindings(&mut self, id: &str) {
        self.overrides.retain(|binding| {
            binding.target.contribution.plugin_id != id
                && binding.replacement.contribution.plugin_id != id
        });
        if self
            .zip_provider
            .as_ref()
            .is_some_and(|binding| binding.contribution.plugin_id == id)
        {
            self.zip_provider = None;
        }
    }

    pub(super) fn plugin_mut(&mut self, id: &str) -> Result<&mut InstalledCodePlugin> {
        self.installed
            .iter_mut()
            .find(|p| p.manifest.id == id)
            .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "Code plugin is not installed"))
    }
}

pub(crate) fn valid_extension(extension: &str) -> bool {
    !extension.is_empty()
        && extension.len() <= 16
        && extension
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

fn valid_qualified_id(id: &str) -> bool {
    let Some((plugin, local)) = id.split_once(':') else {
        return false;
    };
    !plugin.is_empty()
        && plugin.len() <= 128
        && plugin.contains('.')
        && plugin
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b".-".contains(&c))
        && !local.is_empty()
        && local.len() <= 48
        && local
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

fn validate_version(manifest: &PluginManifest, hash: &str) -> Result<()> {
    // Deserialize 本身不验证清单语义；落盘和读取均经过公共 parser。
    PluginManifest::parse_json(&serde_json::to_vec(manifest)?)
        .map_err(|error| invalid(format!("Invalid code plugin manifest: {error}")))?;
    validate_package_hash(hash)
}

pub(super) fn validate_package_hash(hash: &str) -> Result<()> {
    if hash.len() != 64
        || !hash
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    {
        return Err(invalid(
            "Plugin package hash must contain 64 lowercase hexadecimal digits",
        ));
    }
    Ok(())
}

fn validate_grants(manifest: &PluginManifest, granted: &[Capability]) -> Result<()> {
    for (index, capability) in granted.iter().enumerate() {
        if !manifest.capabilities.contains(capability) || granted[..index].contains(capability) {
            return Err(invalid("Granted capabilities must be requested and unique"));
        }
    }
    Ok(())
}

pub(super) fn has_permissions(plugin: &InstalledCodePlugin) -> bool {
    plugin
        .manifest
        .capabilities
        .iter()
        .all(|capability| plugin.granted.contains(capability))
}

fn permission_denied() -> AppError {
    AppError::new(
        AppErrorKind::PermissionDenied,
        "Review and grant every requested capability before enabling this plugin",
    )
    .with_code("plugin.permission_required")
}
