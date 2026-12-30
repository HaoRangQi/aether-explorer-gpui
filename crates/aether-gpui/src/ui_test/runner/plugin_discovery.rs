//! 真实插件目录、系统文件选择器回调、组合权限审阅与外观隔离。
use super::{
    category_settings::reveal_setting,
    plugin_platform::{idle, press},
    polish::{capture, frames},
    *,
};
use aether_core::{
    icon_plugins::IconRegistry,
    plugins::PluginSource,
    skin_plugins::{SkinRegistry, default_package},
};
const SKIN: &str = "indie.finder-classic";
const ICON: &str = "official.icons-soft-color";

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
        let members =
            aether_plugin_protocol::collection::Collection::parse(&std::fs::read(&path)?)?
                .members
                .len();
        aether_platform::dialogs::testing::select_files_on_next_open(vec![path.clone()]);
        press(handle, "plugin-install", cx)?;
        wait(handle, entity, cx, "collection review", |this| {
            this.dialog == Some(Dialog::PluginReview)
        })
        .await?;
        frames(handle, cx, 6).await?;
        capture(handle, "collection-review", cx)?;
        ensure!(entity.read_with(cx,|this,_|matches!(&this.plugin_workbench.review,Some(crate::views::plugins::reviewed::ReviewedPluginChange::Official(p)) if p.collection_name().is_some() && p.plan().impacts().len()==members && p.plan().impacts().iter().all(|item|item.key.source==PluginSource::Local))));
        click(handle, "dialog-cancel", cx)?;
        frames(handle, cx, 4).await?;
        ensure!(entity.read_with(cx, |this, _| {
            original(this)
                && this.plugin_workbench.registry.installed.is_empty()
                && !SkinRegistry::from_settings(&this.settings)
                    .packages
                    .iter()
                    .any(|p| p.package.id == SKIN)
        }));
        plugin_platform::install_local(handle, entity, path, cx).await?;
        ensure!(
            entity.read_with(cx, |this, _| original(this)
                && this.dialog.is_none()
                && SkinRegistry::from_settings(&this.settings)
                    .packages
                    .iter()
                    .any(|p| p.package.id == SKIN && p.enabled)
                && IconRegistry::from_settings(&this.settings)
                    .packages
                    .iter()
                    .any(|p| p.package.id == "aether.icons-lan-color"
                        && p.enabled
                        && !p.bundled)
                && this.plugin_workbench.registry.installed.len() == members - 2
                && this
                    .plugin_workbench
                    .registry
                    .installed
                    .iter()
                    .all(|p| p.source == PluginSource::Local && p.enabled)),
            "Collection not installed atomically: {:?}",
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
