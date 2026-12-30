//! 外部组合只允许全新本地包。已安装的同 ID 包必须通过单独的更新入口审阅。
use super::*;
use crate::skin_plugins::{BUNDLED_SKINS, SkinPackage, SkinRegistry};
use aether_plugin_protocol::{
    collection::{Collection, Kind, MAX_MEMBERS},
    package::PluginBundle,
};

fn occupied(id: &str) -> AppError {
    // 这里只传验证过的 ID，供界面指出要从集合中移除的具体项目。
    AppError::new(AppErrorKind::Conflict, id).with_code("plugins.collection_occupied")
}
fn invalid_member(error: impl std::fmt::Display) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, error.to_string())
        .with_code("plugins.collection_invalid")
}
impl OfficialPluginChange {
    pub fn review_collection(
        code: &CodePluginRegistry,
        settings: &Settings,
        collection: &Collection,
    ) -> Result<Self> {
        settings.validate()?;
        if !(2..=MAX_MEMBERS).contains(&collection.members.len()) {
            return Err(super::super::invalid("Expected 2–16 collection members"));
        }
        let mut next = settings.clone();
        let mut projected = code.clone();
        let mut skins = SkinRegistry::from_settings(settings);
        let mut icons = IconRegistry::from_settings(settings);
        let mut selected = BTreeSet::new();
        let mut actions = Vec::new();
        for (kind, bytes) in &collection.members {
            let (kind, id) = match kind {
                Kind::Skin => {
                    let p = SkinPackage::parse(bytes).map_err(invalid_member)?;
                    if skins.packages.iter().any(|s| s.package.id == p.id)
                        || BUNDLED_SKINS.iter().any(|(id, _)| *id == p.id)
                        || crate::skin_plugins::default_package().id == p.id
                    {
                        return Err(occupied(&p.id));
                    }
                    skins.install(bytes)?;
                    (PluginKind::Skin, p.id)
                }
                Kind::Icon => {
                    let p = IconPackage::parse(bytes).map_err(invalid_member)?;
                    let id = p.id.clone();
                    if icons.packages.iter().any(|s| s.package.id == id)
                        || crate::icon_plugins::original_package().id == id
                        || crate::icon_plugins::bundled_packages()
                            .iter()
                            .any(|p| p.id == id)
                    {
                        return Err(occupied(&id));
                    }
                    icons.install(p, false)?;
                    (PluginKind::Icon, id)
                }
                Kind::Code => {
                    let bundle = PluginBundle::parse(bytes).map_err(invalid_member)?;
                    let id = bundle.manifest.id.clone();
                    if projected.installed.iter().any(|p| p.manifest.id == id) {
                        return Err(occupied(&id));
                    }
                    projected.install(
                        bundle.manifest.clone(),
                        bundle.sha256.clone(),
                        PluginSource::Local,
                    )?;
                    actions.push(PluginChange::Install {
                        manifest: bundle.manifest,
                        package_hash: bundle.sha256,
                        source: PluginSource::Local,
                    });
                    (PluginKind::Code, id)
                }
            };
            selected.insert(PluginKey::new(kind, PluginSource::Local, id));
        }
        if skins != SkinRegistry::from_settings(settings) {
            next.set("skinPlugins", serde_json::to_value(skins)?)?;
        }
        if icons != IconRegistry::from_settings(settings) {
            next.set("iconPlugins", serde_json::to_value(icons)?)?;
        }
        let mut plan = Self::review_filtered(
            &projected,
            &next,
            true,
            Selection::Keys(&selected),
            &selected,
        )?;
        actions.extend_from_slice(plan.code.actions());
        plan.code = code.plan_change(actions, vec![])?;
        Ok(plan)
    }
}
