//! 使用真实副本、模板与色板，确认预览和安装之间没有设置写入。
use super::{
    polish::{capture, frames},
    *,
};
use aether_core::skin_plugins::{SkinPackage, SkinRegistry, default_package};

async fn open(handle: AnyWindowHandle, entity: &Entity<Explorer>, cx: &mut AsyncApp) -> Result<()> {
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 0, cx).await?;
    category_settings::reveal_setting(handle, 0, "skin-studio", cx)?;
    click(handle, "skin-studio", cx)?;
    wait(handle, entity, cx, "studio opens", |this| {
        this.skin_trial.is_some()
    })
    .await?;
    frames(handle, cx, 10).await
}
pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let folder = root.join("胶片档案");
    std::fs::create_dir(&folder)?;
    for n in ["海边.jpg", "选片清单.txt", "冬季散步.mov"] {
        std::fs::write(folder.join(n), b"studio")?;
    }
    go(handle, entity, &folder, cx).await?;
    // 暮岚的导航底色始终偏暗。只有浅色模式的深色工作区文字与它构成低对比样本。
    entity.update(cx, |this, cx| this.set_setting("mode", "light".into(), cx));
    settings_controls::saved(handle, entity, cx).await?;
    toolbar_layout::resize_to(handle, 1220., 810., cx).await?;
    let base = entity.read_with(cx, |this, _| SkinRegistry::from_settings(&this.settings));
    ensure!(
        base.current() == default_package() && !base.packages.is_empty(),
        "Need fresh profile and bundled skins"
    );
    open(handle, entity, cx).await?;
    click(handle, "studio-next", cx)?;
    frames(handle, cx, 8).await?;
    ensure!(entity.read_with(cx, |this, _| this.appearance.skin.layout
        == base.packages[0].package.contributes.skin.layout));
    click(handle, "studio-component", cx)?;
    click(handle, "studio-round-up", cx)?;
    click(handle, "studio-surface", cx)?;
    ensure!(entity.read_with(cx, |this, _| {
        this.appearance.skin.ui.is_none()
            && this.appearance.skin.layout_styles.values().any(|s| {
                s.radius == Some(2)
                    && s.material == Some(aether_core::skin_plugins::canvas::Material::Surface)
            })
    }));
    capture(handle, "studio-dynamic", cx)?;
    click(handle, "studio-frame", cx)?;
    click(handle, "studio-prev", cx)?;
    click(handle, "studio-mirror", cx)?;
    frames(handle, cx, 10).await?;
    capture(handle, "studio-mirror", cx)?;
    ensure!(entity.read_with(cx, |this, _| this.appearance.skin.ui
        != base.current().contributes.skin.ui
        && SkinRegistry::from_settings(&this.settings) == base));
    click(handle, "skin-trial-cancel", cx)?;
    frames(handle, cx, 8).await?;
    ensure!(entity.read_with(cx, |this, _| this.skin_trial.is_none()
        && this.appearance.skin.as_ref() == &base.current().contributes.skin
        && this.local_directory() == Some(folder.clone())));
    completed.push("template, mirrored sidebar, cancel restores original skin and current folder");
    open(handle, entity, cx).await?;
    click(handle, "studio-name", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "蓝调胶片", cx)?;
    click(handle, "studio-geometry", cx)?;
    click(handle, "studio-up", cx)?;
    let width = default_package().contributes.skin.geometry.sidebar_width;
    ensure!(
        entity.read_with(cx, |this, _| this.appearance.skin.geometry.sidebar_width
            == width + 8)
    );
    click(handle, "studio-undo", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.appearance.skin.geometry.sidebar_width
            == width)
    );
    click(handle, "studio-redo", cx)?;
    click(handle, "studio-height", cx)?;
    click(handle, "studio-up", cx)?;
    toolbar_layout::resize_to(handle, 900., 600., cx).await?;
    capture(handle, "studio-compact", cx)?;
    click(handle, "studio-color", cx)?;
    click(handle, ("studio-swatch", 1usize), cx)?;
    frames(handle, cx, 6).await?;
    capture(handle, "studio-colors", cx)?;
    click(handle, "studio-component", cx)?;
    click(handle, "studio-target-next", cx)?;
    click(handle, "studio-target-prev", cx)?;
    click(handle, "studio-control-glass", cx)?;
    click(handle, "studio-undo", cx)?;
    click(handle, "studio-glass", cx)?;
    click(handle, "studio-round-up", cx)?;
    let before = entity.read_with(cx, |this, cx| this.studio_sample(cx));
    click(handle, ("studio-base", 3usize), cx)?;
    ensure!(
        entity.read_with(cx, |this, cx| this.studio_sample(cx)) == before,
        "low-contrast background was not blocked"
    );
    click(handle, ("studio-base", 1usize), cx)?;
    frames(handle, cx, 5).await?;
    capture(handle, "studio-components", cx)?;
    let bytes = entity
        .read_with(cx, |this, cx| this.studio_sample(cx))
        .context("Missing studio bytes")?;
    let sample = SkinPackage::parse(&bytes)?;
    let mut ui = sample
        .contributes
        .skin
        .ui
        .clone()
        .context("missing canvas")?;
    let mut found = false;
    ui.visit_elements_mut(|_, e| {
        if e.id.as_deref() == Some("original-workspace") {
            found = e.style.material == Some(aether_core::skin_plugins::canvas::Material::Glass)
                && e.style.radius == Some(22)
                && e.style.background.as_deref() == Some("$block");
        }
    });
    ensure!(found, "component style did not survive editing and export");
    completed.push("dynamic and canvas material, radius and background edits with undo and export");
    ensure!(
        sample.name == "蓝调胶片"
            && sample.id.starts_with("studio.")
            && sample.contributes.skin.geometry.sidebar_width == width + 8
            && sample.contributes.skin.light == base.packages[0].package.contributes.skin.light
            && sample
                .contributes
                .skin
                .views
                .as_ref()
                .unwrap()
                .metrics
                .row_height
                .is_some()
    );
    ensure!(
        entity.read_with(cx, |this, _| SkinRegistry::from_settings(&this.settings)
            == base)
    );
    std::fs::write(root.join("studio.skin.json"), &bytes)?;
    click(handle, "skin-trial-apply", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    let installed = entity.read_with(cx, |this, _| SkinRegistry::from_settings(&this.settings));
    ensure!(
        installed.current() == &sample
            && installed.packages.starts_with(&base.packages)
            && installed.packages.len() == base.packages.len() + 1
    );
    completed.push("compact geometry undo/redo, light and dark palette, separate export and install, inputs unchanged");
    Ok(())
}
