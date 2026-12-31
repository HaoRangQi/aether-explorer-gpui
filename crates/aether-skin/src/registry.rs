//! 宿主提供已保存的配置值，插件协议不读取磁盘或修改应用配置。
use crate::Skin;
use aether_plugin_protocol::declaration::{Result, invalid, validate_id, validate_text};

pub trait SkinSettings {
    fn skin_plugins(&self) -> Option<&serde_json::Value>;
}

use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, sync::LazyLock};

pub const MAX_BYTES: usize = 64 * 1024;
pub const MAX_PACKAGES: usize = 16;
pub const BUNDLED_SKINS: [(&str, &str); 4] = [
    ("new.mulan", "mulan.json"),
    ("new.qingyu", "qingyu.json"),
    ("new.yehang", "yehang.json"),
    ("new.zhuxu", "zhuxu.json"),
];

fn is_bundled_id(id: &str) -> bool {
    BUNDLED_SKINS.iter().any(|&(known, _)| known == id)
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SkinPackage {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    pub contributes: Contribution,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Contribution {
    pub skin: Skin,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Installed {
    pub package: SkinPackage,
    pub enabled: bool,
    #[serde(default)]
    pub vertical: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SkinRegistry {
    pub packages: Vec<Installed>,
    pub active: Option<String>,
    #[serde(default)]
    pub follow_theme: bool,
    // 有记录且在列表中：随应用升级；有记录但已移除：尊重卸载，不再预装。
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    bundled: BTreeSet<String>,
}
pub fn default_package() -> &'static SkinPackage {
    static DEFAULT: LazyLock<SkinPackage> = LazyLock::new(|| {
        SkinPackage::parse(include_bytes!("../../../plugins/skins/default.json"))
            .expect("validated default skin")
    });
    &DEFAULT
}
impl SkinPackage {
    /// 独立创作总是生成新包，避免把预览误当作对原包的更新。
    pub fn fork(&self, id: String, name: String) -> Result<Self> {
        if id == self.id || id == default_package().id || is_bundled_id(&id) {
            return Err(invalid(
                "Choose an ID distinct from the source and bundled skins",
            ));
        }
        let package = Self {
            id,
            name,
            version: "1.0.0".into(),
            ..self.clone()
        };
        package.validate()?;
        Ok(package)
    }

    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_BYTES {
            return Err(invalid("Skin exceeds 64 KiB"));
        }
        let package: Self = serde_json::from_slice(bytes)?;
        package.validate()?;
        Ok(package)
    }
    fn validate(&self) -> Result<()> {
        validate_id(&self.id)?;
        validate_text(&self.name, 100, "skin name")?;
        if self.schema_version != 1
            || self.version.len() > 32
            || self.version.split('.').count() != 3
            || self
                .version
                .split('.')
                .any(|s| s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err(invalid(
                "Expected skin schemaVersion 1 and major.minor.patch",
            ));
        }
        let s = &self.contributes.skin;
        s.validate().map_err(invalid)?;
        if serde_json::to_vec(self)?.len() > MAX_BYTES {
            return Err(invalid("Skin exceeds 64 KiB"));
        }
        Ok(())
    }
}
impl SkinRegistry {
    pub fn from_settings(settings: &impl SkinSettings) -> Self {
        settings
            .skin_plugins()
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default()
    }
    pub fn from_value(value: &serde_json::Value) -> Result<Self> {
        let registry: Self = serde_json::from_value(value.clone())?;
        if registry.bundled.iter().any(|id| !is_bundled_id(id)) {
            return Err(invalid("Unknown bundled skin ID"));
        }
        if registry.packages.len() > MAX_PACKAGES {
            return Err(invalid("At most 16 skins can be installed"));
        }
        for (i, item) in registry.packages.iter().enumerate() {
            item.package.validate()?;
            let id = &item.package.id;
            if id == &default_package().id
                || registry.packages[..i].iter().any(|v| v.package.id == *id)
            {
                return Err(invalid("Reserved or duplicate skin ID"));
            }
        }
        if registry.active.is_some() && registry.current().id == default_package().id {
            return Err(invalid("Active skin missing or disabled"));
        }
        Ok(registry)
    }
    pub fn current(&self) -> &SkinPackage {
        self.packages
            .iter()
            .find(|e| e.enabled && Some(&e.package.id) == self.active.as_ref())
            .map(|e| &e.package)
            .unwrap_or_else(|| default_package())
    }
    pub fn install(&mut self, bytes: &[u8]) -> Result<()> {
        self.install_for(bytes, None)
    }

    /// 从指定行更新时，文件必须匹配当前仍已安装的包。
    pub fn install_for(&mut self, bytes: &[u8], expected: Option<&str>) -> Result<()> {
        let package = SkinPackage::parse(bytes)?;
        if let Some(id) = expected
            && (package.id != id || !self.packages.iter().any(|p| p.package.id == id))
        {
            return Err(invalid(format!(
                "Expected installed skin {id}, got {}",
                package.id
            )));
        }
        if package.id == default_package().id {
            return Err(invalid("Reserved default skin ID"));
        }
        if self.packages.len() >= MAX_PACKAGES
            && !self
                .packages
                .iter()
                .any(|item| item.package.id == package.id)
        {
            return Err(invalid("At most 16 skins can be installed"));
        }
        self.bundled.remove(&package.id);
        self.upsert(package);
        Ok(())
    }

    pub fn is_bundled(&self, id: &str) -> bool {
        self.bundled.contains(id) && self.packages.iter().any(|p| p.package.id == id)
    }

    pub fn clear_imported_sources(&mut self) -> bool {
        // 保留已卸载的记录，导入的实际包一律视为手动安装。
        let before = self.bundled.len();
        self.bundled
            .retain(|id| !self.packages.iter().any(|p| &p.package.id == id));
        self.bundled.len() != before
    }

    pub fn restore_bundled(&mut self, package: &SkinPackage) -> Result<()> {
        if !is_bundled_id(&package.id) || self.packages.iter().any(|p| p.package.id == package.id) {
            return Err(invalid("Expected uninstalled bundled skin"));
        }
        self.install(&serde_json::to_vec(package)?)?;
        self.bundled.insert(package.id.clone());
        Ok(())
    }

    /// 只有随包安装的皮肤可自动升级。同 ID 的旧版手动安装始终由用户管理。
    pub fn sync_bundled(&mut self, id: &str, bytes: &[u8]) -> Result<bool> {
        let package = SkinPackage::parse(bytes)?;
        if !is_bundled_id(id) || package.id != id {
            return Err(invalid("Unexpected bundled skin ID"));
        }
        let managed = self.bundled.contains(id);
        if let Some(item) = self.packages.iter().find(|item| item.package.id == id) {
            if !managed || version(&package.version) <= version(&item.package.version) {
                return Ok(false);
            }
        } else if managed || self.packages.len() >= MAX_PACKAGES {
            return Ok(false);
        }
        self.bundled.insert(id.into());
        self.upsert(package);
        Ok(true)
    }

    fn upsert(&mut self, package: SkinPackage) {
        if let Some(existing) = self
            .packages
            .iter_mut()
            .find(|e| e.package.id == package.id)
        {
            existing.package = package;
        } else {
            self.packages.push(Installed {
                package,
                enabled: true,
                vertical: None,
            });
        }
    }

    pub fn select(&mut self, id: &str) -> Result<()> {
        let next = if id == default_package().id {
            None
        } else if self
            .packages
            .iter()
            .any(|p| p.enabled && p.package.id == id)
        {
            Some(id.into())
        } else {
            return Err(invalid("Unavailable skin"));
        };
        // 换肤时先展示作者配色；重复选择不覆盖用户刚调好的主题。
        if self.active != next {
            self.active = next;
            self.follow_theme = false;
        }
        Ok(())
    }
    pub fn change(&mut self, id: &str, enabled: Option<bool>) -> Result<()> {
        let i = self
            .packages
            .iter()
            .position(|p| p.package.id == id)
            .ok_or_else(|| invalid("Unknown skin"))?;
        if let Some(on) = enabled {
            self.packages[i].enabled = on;
        } else {
            self.packages.remove(i);
            if is_bundled_id(id) {
                self.bundled.insert(id.into());
            }
        }
        if enabled != Some(true) && self.active.as_deref() == Some(id) {
            self.active = None;
        }
        Ok(())
    }
}
// 已校验为三段数字且总长度不超过 32；按数值比较，避免 1.10 小于 1.9。
fn version(value: &str) -> [u128; 3] {
    let mut segments = value.split('.');
    std::array::from_fn(|_| segments.next().unwrap().parse().unwrap())
}
