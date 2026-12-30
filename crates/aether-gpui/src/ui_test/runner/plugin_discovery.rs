//! 真实插件目录、系统文件选择器回调、组合权限审阅与外观隔离。
use super::{
    category_settings::reveal_setting,
    plugin_platform::{idle, press},
    polish::{capture, frames},
    *,
};
use crate::views::plugins::reviewed::ReviewedPluginChange;
use aether_core::{
    icon_plugins::{IconPackage, IconRegistry},
    plugins::{PluginKey, PluginKind, PluginSource},
    skin_plugins::{SkinPackage, SkinRegistry, default_package},
};
use aether_plugin_protocol::{
    collection::{Collection, Kind},
    package::PluginBundle,
};
use std::collections::{BTreeMap, BTreeSet};

const SKIN: &str = "indie.finder-classic";
const ICON: &str = "official.icons-soft-color";

// 试用包与作者示例的成员不同。独立从原包读取身份，不拿弹窗本身当预期结果。
fn member_keys(collection: &Collection) -> Result<BTreeSet<PluginKey>> {
    let mut keys = BTreeSet::new();
    for (kind, bytes) in &collection.members {
        let (kind, id) = match kind {
            Kind::Skin => (PluginKind::Skin, SkinPackage::parse(bytes)?.id),
            Kind::Icon => (PluginKind::Icon, IconPackage::parse(bytes)?.id),
            Kind::Code => (PluginKind::Code, PluginBundle::parse(bytes)?.manifest.id),
        };
        ensure!(
            keys.insert(PluginKey::new(kind, PluginSource::Local, id)),
            "Duplicate collection member"
        );
    }
    Ok(keys)
}

fn installed(this: &Explorer) -> BTreeMap<PluginKey, bool> {
    let mut packages = BTreeMap::new();
    let skins = SkinRegistry::from_settings(&this.settings);
    for skin in &skins.packages {
        let id = &skin.package.id;
        packages.insert(
            PluginKey::declarative(PluginKind::Skin, skins.is_bundled(id), id),
            skin.enabled,
        );
    }
    for icon in IconRegistry::from_settings(&this.settings).packages {
        packages.insert(
            PluginKey::declarative(PluginKind::Icon, icon.bundled, icon.package.id),
            icon.enabled,
        );
    }
    for code in &this.plugin_workbench.registry.installed {
        packages.insert(
            PluginKey::new(PluginKind::Code, code.source, &code.manifest.id),
            code.enabled,
        );
    }
    packages
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let folder = root.join("胶片与图集");
    std::fs::create_dir(&folder)?;
    std::fs::create_dir(folder.join("已交付"))?;
    std::fs::write(folder.join("清单.csv"), "name,size")?;
    go(handle, entity, &folder, cx).await?;
    toolbar_layout::resize_to(handle, 1220., 820., cx).await?;
    wait(handle, entity, cx, "official resources", |this| {
        !this.plugin_workbench.available.is_empty()
    })
    .await?;
    let original = |this: &Explorer| {
        SkinRegistry::from_settings(&this.settings).current() == default_package()
            && IconRegistry::from_settings(&this.settings).active.is_none()
    };
    ensure!(entity.read_with(cx, |this, _| original(this)
        && this.plugin_workbench.registry.installed.is_empty()));
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 0, cx).await?;
    reveal_setting(handle, 0, "skin-discover", cx)?;
    click(handle, "skin-discover", cx)?;
    frames(handle, cx, 10).await?;
    capture(handle, "discover", cx)?;
    ensure!(entity.read_with(cx, |this, _| {
        this.settings_section == 8
            && original(this)
            && !SkinRegistry::from_settings(&this.settings)
                .packages
                .iter()
                .any(|p| p.package.id == SKIN)
    }));
    toolbar_layout::resize_to(handle, 830., 600., cx).await?;
    capture(handle, "discover-compact", cx)?;
    toolbar_layout::resize_to(handle, 1220., 820., cx).await?;
    completed.push("discover-no-implicit-install");
    if let Some(path) = std::env::var_os("AETHER_COLLECTION_FIXTURE") {
        let path = PathBuf::from(path);
        let collection = Collection::parse(&std::fs::read(&path)?)?;
        let members = member_keys(&collection)?;
        let mut expected = entity.read_with(cx, |this, _| installed(this));
        aether_platform::dialogs::testing::select_files_on_next_open(vec![path.clone()]);
        press(handle, "plugin-install", cx)?;
        wait(handle, entity, cx, "collection review", |this| {
            this.dialog == Some(Dialog::PluginReview)
        })
        .await?;
        frames(handle, cx, 6).await?;
        capture(handle, "collection-review", cx)?;
        ensure!(
            entity.read_with(cx, |this, _| {
                let Some(ReviewedPluginChange::Official(review)) = &this.plugin_workbench.review
                else {
                    return false;
                };
                let impacts = review.plan().impacts();
                review.collection_name() == Some(collection.name.as_str())
                    && impacts.len() == members.len()
                    && impacts
                        .iter()
                        .all(|item| item.before.is_none() && item.after)
                    && impacts
                        .iter()
                        .map(|item| item.key.clone())
                        .collect::<BTreeSet<_>>()
                        == members
            }),
            "Review does not match the local collection: {members:?}"
        );
        click(handle, "dialog-cancel", cx)?;
        frames(handle, cx, 4).await?;
        ensure!(
            entity.read_with(cx, |this, _| {
                this.dialog.is_none() && original(this) && installed(this) == expected
            }),
            "Cancelling collection installation changed the registry or appearance"
        );
        expected.extend(members.into_iter().map(|key| (key, true)));
        plugin_platform::install_local(handle, entity, path, cx).await?;
        let actual = entity.read_with(cx, |this, _| installed(this));
        ensure!(
            actual == expected
                && entity.read_with(cx, |this, _| original(this) && this.dialog.is_none()),
            "Collection installation: expected {expected:?}, got {actual:?}, dialog error: {:?}",
            entity.read_with(cx, |this, _| this.dialog_error.clone())
        );
        completed.push("local-collection-cancel-and-confirm-keeps-original");
    }
    press(handle, "discover-group:photo", cx)?;
    wait(handle, entity, cx, "group review", |this| {
        this.dialog == Some(Dialog::PluginReview)
    })
    .await?;
    frames(handle, cx, 6).await?;
    capture(handle, "discover-permissions", cx)?;
    idle(handle, entity, cx).await?;
    ensure!(entity.read_with(cx, |this, _| {
        this.dialog.is_none()
            && original(this)
            && this
                .plugin_workbench
                .registry
                .installed
                .iter()
                .filter(|p| p.enabled && p.source == PluginSource::Official)
                .count()
                == 3
    }));
    completed.push("photo-group-installs-three-with-permission-review");
    press(handle, "discover-icon:official.icons-soft-color", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(entity.read_with(cx, |this, _| {
        SkinRegistry::from_settings(&this.settings).current() == default_package()
            && IconRegistry::from_settings(&this.settings)
                .active
                .as_deref()
                == Some(ICON)
    }));
    press(handle, "discover-skin", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    frames(handle, cx, 10).await?;
    ensure!(entity.read_with(cx, |this, _| {
        SkinRegistry::from_settings(&this.settings).current().id == SKIN
            && IconRegistry::from_settings(&this.settings)
                .active
                .as_deref()
                == Some(ICON)
            && this.local_directory().as_ref() == Some(&folder)
    }));
    capture(handle, "discover-enabled", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    frames(handle, cx, 12).await?;
    ensure!(entity.read_with(cx, |this, _| this.page == Page::Files
        && this.local_directory().as_ref() == Some(&folder)));
    capture(handle, "discover-applied", cx)?;
    completed.push("explicit-skin-and-icon-selection-preserves-folder");
    Ok(())
}
