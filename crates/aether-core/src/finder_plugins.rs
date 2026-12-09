//! 官方 Finder 服务插件；宿主持有原生服务包，插件只声明开关与文案。
use crate::{
    AppError, AppErrorKind, Result, Settings,
    plugins::{invalid, validate_id, validate_text},
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const MAX_FINDER_PACKAGE_BYTES: usize = 16 * 1024;
pub const HOSTED_SERVICE_BUNDLE: &str = "Aether Finder Services.service";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FinderServicePackage {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    pub contributes: FinderContributions,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FinderContributions {
    pub finder_services: FinderServicesContribution,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FinderServicesContribution {
    pub service_bundle: String,
    pub toggle_title: String,
    pub toggle_description: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstalledFinderServicePackage {
    pub package: FinderServicePackage,
    pub enabled: bool,
    pub injected: bool,
    pub bundled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinderServiceRegistry {
    pub packages: Vec<InstalledFinderServicePackage>,
}

pub fn bundled_package() -> FinderServicePackage {
    FinderServicePackage::parse(include_bytes!(
        "../../../plugins/integrations/finder-services.json"
    ))
    .expect("validated bundled Finder service package")
}

impl FinderServicePackage {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_FINDER_PACKAGE_BYTES {
            return Err(invalid("Finder service plugin exceeds 16 KiB"));
        }
        let value: serde_json::Value = serde_json::from_slice(bytes)?;
        if !value.is_object()
            || !value["contributes"].is_object()
            || !value["contributes"]["finderServices"].is_object()
        {
            return Err(invalid(
                "Finder service plugin and contributions must be JSON objects",
            ));
        }
        let package: Self = serde_json::from_value(value)?;
        package.validate()?;
        Ok(package)
    }

    pub fn validate(&self) -> Result<()> {
        if self.schema_version != 1 {
            return Err(invalid(
                "Unsupported Finder service schemaVersion; expected 1",
            ));
        }
        validate_id(&self.id)?;
        validate_text(&self.name, 120, "Finder service name")?;
        if !self.description.is_empty() {
            validate_text(&self.description, 2048, "Finder service description")?;
        }
        let parts = self.version.split('.').collect::<Vec<_>>();
        if self.version.len() > 32
            || parts.len() != 3
            || parts
                .iter()
                .any(|p| p.is_empty() || !p.bytes().all(|c| c.is_ascii_digit()))
        {
            return Err(invalid("Finder service version must use major.minor.patch"));
        }
        let bundle = &self.contributes.finder_services.service_bundle;
        if bundle.is_empty()
            || bundle == "."
            || bundle == ".."
            || bundle.contains('/')
            || bundle.contains('\\')
            || !bundle.ends_with(".service")
        {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Finder service bundle must be a single .service component",
            ));
        }
        validate_text(
            &self.contributes.finder_services.toggle_title,
            120,
            "Finder service toggle title",
        )?;
        validate_text(
            &self.contributes.finder_services.toggle_description,
            2048,
            "Finder service toggle description",
        )?;
        if serde_json::to_vec(self)?.len() > MAX_FINDER_PACKAGE_BYTES {
            return Err(invalid("Finder service plugin exceeds 16 KiB"));
        }
        Ok(())
    }
}

impl FinderServiceRegistry {
    pub fn from_settings(settings: &Settings) -> Self {
        settings
            .values
            .get("finderPlugins")
            .map(|value| Self::from_value(value).expect("validated Finder service settings"))
            .unwrap_or_default()
    }

    pub(crate) fn from_value(value: &serde_json::Value) -> Result<Self> {
        let entries = value
            .as_object()
            .and_then(|o| o.get("packages"))
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| invalid("Finder service registry requires a packages array"))?;
        if entries.len() > 4 {
            return Err(invalid("At most 4 Finder service plugins can be installed"));
        }
        let registry: Self = serde_json::from_value(value.clone())?;
        registry.validate()?;
        Ok(registry)
    }

    pub fn validate(&self) -> Result<()> {
        if self.packages.len() > 4 {
            return Err(invalid("At most 4 Finder service plugins can be installed"));
        }
        let mut ids = HashSet::new();
        for p in &self.packages {
            p.package.validate()?;
            if !ids.insert(&p.package.id) {
                return Err(invalid("Duplicate installed Finder service plugin ID"));
            }
            if p.injected && !p.enabled {
                return Err(invalid(
                    "Finder service injection requires an enabled plugin",
                ));
            }
        }
        if self.packages.iter().filter(|p| p.enabled).count() > 1 {
            return Err(invalid("Only one Finder service plugin may be enabled"));
        }
        if self.packages.iter().filter(|p| p.injected).count() > 1 {
            return Err(invalid("Only one Finder service plugin may be injected"));
        }
        if serde_json::to_vec(self)?.len() > 256 * 1024 {
            return Err(invalid("Finder service settings exceed 256 KiB"));
        }
        Ok(())
    }

    pub fn install(&mut self, package: FinderServicePackage, bundled: bool) -> Result<()> {
        package.validate()?;
        let mut next = self.clone();
        let id = package.id.clone();
        if next
            .packages
            .iter()
            .any(|p| p.enabled && p.package.id != id)
        {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Disable the current Finder service plugin before installing another",
            )
            .with_code("finder.conflict"));
        }
        let installed = InstalledFinderServicePackage {
            package,
            enabled: true,
            injected: false,
            bundled,
        };
        if let Some(index) = next.packages.iter().position(|p| p.package.id == id) {
            next.packages[index] = installed;
        } else {
            next.packages.push(installed);
        }
        next.validate()?;
        *self = next;
        Ok(())
    }

    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<()> {
        let index = self
            .packages
            .iter()
            .position(|p| p.package.id == id)
            .ok_or_else(not_found)?;
        if enabled
            && let Some(other) = self
                .packages
                .iter()
                .find(|p| p.enabled && p.package.id != id)
        {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                format!(
                    "Finder service is provided by {}; disable it before enabling {id}",
                    other.package.id
                ),
            )
            .with_code("finder.conflict"));
        }
        self.packages[index].enabled = enabled;
        if !enabled {
            self.packages[index].injected = false;
        }
        Ok(())
    }

    pub fn set_injected(&mut self, id: &str, injected: bool) -> Result<()> {
        let index = self
            .packages
            .iter()
            .position(|p| p.package.id == id)
            .ok_or_else(not_found)?;
        if injected && !self.packages[index].enabled {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Enable the Finder service plugin before adding its services",
            )
            .with_code("finder.disabled"));
        }
        if injected
            && let Some(other) = self
                .packages
                .iter()
                .find(|p| p.injected && p.package.id != id)
        {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                format!(
                    "Finder service is already provided by {}; remove it before {id}",
                    other.package.id
                ),
            )
            .with_code("finder.conflict"));
        }
        self.packages[index].injected = injected;
        Ok(())
    }

    pub fn uninstall(&mut self, id: &str) -> Result<()> {
        let index = self
            .packages
            .iter()
            .position(|p| p.package.id == id)
            .ok_or_else(not_found)?;
        if self.packages[index].bundled {
            return Err(AppError::new(
                AppErrorKind::Unsupported,
                "Bundled Finder service plugins can be disabled but not uninstalled",
            ));
        }
        self.packages.remove(index);
        Ok(())
    }

    pub fn enabled_package(&self) -> Option<&InstalledFinderServicePackage> {
        self.packages.iter().find(|p| p.enabled)
    }
}

fn not_found() -> AppError {
    AppError::new(
        AppErrorKind::NotFound,
        "Finder service plugin is not installed",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn bundled_package_declares_the_hosted_service_and_toggle() {
        let package = bundled_package();
        assert_eq!(package.id, "official.finder-services");
        assert_eq!(package.name, "访达服务");
        assert_eq!(
            package.contributes.finder_services.service_bundle,
            HOSTED_SERVICE_BUNDLE
        );
        assert!(!package.contributes.finder_services.toggle_title.is_empty());
    }

    #[test]
    fn install_enable_and_inject_are_gated_by_state() {
        let mut registry = FinderServiceRegistry::default();
        registry.install(bundled_package(), true).unwrap();
        assert!(registry.packages[0].enabled);
        assert!(!registry.packages[0].injected);
        registry
            .set_injected("official.finder-services", true)
            .unwrap();
        assert!(registry.packages[0].injected);
        registry
            .set_enabled("official.finder-services", false)
            .unwrap();
        assert!(!registry.packages[0].enabled);
        assert!(!registry.packages[0].injected);
    }

    #[test]
    fn injection_requires_enabled_unique_packages() {
        let mut registry = FinderServiceRegistry::default();
        registry.install(bundled_package(), true).unwrap();
        registry
            .set_enabled("official.finder-services", false)
            .unwrap();
        assert!(
            registry
                .set_injected("official.finder-services", true)
                .is_err()
        );
    }

    #[test]
    fn service_bundle_must_be_a_single_service_component() {
        let value = json!({
            "schemaVersion": 1,
            "id": "example.bad-finder",
            "name": "Bad",
            "version": "0.1.0",
            "description": "",
            "contributes": {
                "finderServices": {
                    "serviceBundle": "../Escape.service",
                    "toggleTitle": "Bad",
                    "toggleDescription": "Bad"
                }
            }
        });
        let error = FinderServicePackage::parse(serde_json::to_vec(&value).unwrap().as_slice())
            .unwrap_err();
        assert_eq!(error.kind, AppErrorKind::InvalidPath);
    }

    #[test]
    fn registry_round_trips_and_rejects_unknown_fields() {
        let mut registry = FinderServiceRegistry::default();
        registry.install(bundled_package(), true).unwrap();
        registry
            .set_injected("official.finder-services", true)
            .unwrap();
        let encoded = serde_json::to_value(&registry).unwrap();
        assert_eq!(
            FinderServiceRegistry::from_value(&encoded).unwrap(),
            registry
        );
        let mut broken = encoded.clone();
        broken["packages"][0]["unknown"] = json!(true);
        assert!(FinderServiceRegistry::from_value(&broken).is_err());
    }
}
