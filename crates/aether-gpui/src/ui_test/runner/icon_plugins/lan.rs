use super::*;
use aether_core::{
    icon_plugins::IconPackage,
    skin_plugins::{SkinPackage, SkinRegistry},
};

fn external_path(key: &str) -> Result<PathBuf> {
    Ok(std::env::var_os(key)
        .with_context(|| format!("Missing {key}"))?
        .into())
}

pub(in crate::ui_test::runner) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let path = external_path("AETHER_ICON_PACKAGE")?;
    let bytes = std::fs::read(&path)?;
    let package = IconPackage::parse(&bytes)?;
    let id = package.id.as_str();
    let folder = root.join("00-会议资料");
    std::fs::create_dir(&folder)?;
    for name in [
        "01-安装包.dmg",
        "02-插件规范.pdf",
        "03-工作清单.md",
        "04-费用明细.xlsx",
        "05-插件包.zip",
        "06-会议纪要.docx",
        "07-环境配置.json",
        "08-演示.mov",
        "09-演讲稿.pages",
        "10-无扩展名",
    ] {
        std::fs::write(root.join(name), "icon fixture")?;
    }
    let photo = root.join("11-照片.png");
    std::fs::write(
        &photo,
        include_bytes!("../../fixtures/grid-blue-landscape.png"),
    )?;
    entity.update(cx, |this, cx| {
        this.load_active(cx);
        this.set_setting("mode", "light".into(), cx);
    });
    wait(handle, entity, cx, "lan icon files", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    saved(handle, entity, cx).await?;
    click(handle, ("view", 0usize), cx)?;
    polish::frames(handle, cx, 12).await?;
    let check = list_columns::check_id(handle, entity, 0, Some("02-插件规范.pdf"), cx)?;
    click(handle, check, cx)?;
    let before = inspect(handle, entity, cx, |this, _, _| {
        (
            this.tab().id,
            this.local_directory(),
            this.tab().pane().selection.selected.clone(),
        )
    })?;
    click(handle, "settings", cx)?;
    plugin_platform::press(handle, "plugin-category:mine", cx)?;
    aether_platform::dialogs::testing::select_files_on_next_open(vec![path]);
    plugin_platform::press(handle, "plugin-install", cx)?;
    saved(handle, entity, cx).await?;
    selected(handle, entity, None, cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        IconRegistry::from_settings(&this.settings)
            .packages
            .iter()
            .any(|entry| entry.package == package && entry.enabled && !entry.bundled)
    })?);
    completed.push("external-icon-install-keeps-selection");

    let baseline = inspect(handle, entity, cx, |this, _, _| {
        this.settings.values.clone()
    })?;
    choose(handle, entity, Some(id), cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        baseline
            .iter()
            .filter(|(key, _)| key.as_str() != "iconPlugins")
            .all(|(key, value)| this.settings.values.get(key) == Some(value))
    })?);
    polish::capture(handle, "lan-settings", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 16).await?;
    folder_color(handle, &folder, 0xb994ff, cx)?;
    polish::capture(handle, "lan-list-light", cx)?;
    completed.push("lan-icon-choice-only-changes-icons");

    key(handle, "cmd-2", cx)?;
    polish::frames(handle, cx, 28).await?;
    let movie = theme_menus::bounds(
        handle,
        format!(
            "file-icon-{}",
            Location::Local(root.join("08-演示.mov")).stable_key()
        ),
    )?;
    theme_menus::paint_matches(
        handle,
        movie.origin + point(movie.size.width * 0.2, movie.size.height * 0.7),
        rgb(0x8a66c4),
        "video without a real thumbnail keeps the selected icon",
        cx,
    )?;
    let photo_key = inspect(handle, entity, cx, |this, _, _| {
        format!(
            "{}-{}",
            this.tab().pane().id,
            Location::Local(photo.clone()).stable_key()
        )
    })?;
    let image = theme_menus::bounds(handle, format!("grid-media-{photo_key}"))?;
    theme_menus::paint_matches(
        handle,
        image.origin + point(image.size.width * 0.5, image.size.height * 0.25),
        rgb(0x2084c4),
        "lan keeps real thumbnail",
        cx,
    )?;
    polish::capture(handle, "lan-grid-light", cx)?;
    entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
    saved(handle, entity, cx).await?;
    polish::capture(handle, "lan-grid-dark", cx)?;
    click(handle, ("view", 2usize), cx)?;
    polish::frames(handle, cx, 16).await?;
    folder_color(handle, &folder, 0xb994ff, cx)?;
    polish::capture(handle, "lan-columns-dark", cx)?;
    completed.push("lan-icons-list-grid-columns-light-dark");

    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    store.assign_tags(&Location::Local(folder.clone()), &["tag-red".into()])?;
    entity.update(cx, |this, cx| this.refresh_sidebar_tags(cx));
    wait(handle, entity, cx, "lan icon tag", |this| {
        !this.sidebar.projection_pending_for_test()
    })
    .await?;
    polish::frames(handle, cx, 20).await?;
    folder_color(handle, &folder, 0xff857f, cx)?;
    completed.push("lan-icons-keep-thumbnails-and-tags");

    let skin_bytes = std::fs::read(external_path("AETHER_ICON_SKIN")?)?;
    let skin = SkinPackage::parse(&skin_bytes)?;
    entity.update(cx, |this, cx| this.install_plugin_bytes(&skin_bytes, cx));
    saved(handle, entity, cx).await?;
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 0, cx).await?;
    let apply = format!("skin-apply:{}", skin.id);
    category_settings::reveal_setting(handle, 0, apply.clone(), cx)?;
    click(handle, apply, cx)?;
    saved(handle, entity, cx).await?;
    selected(handle, entity, Some(id), cx)?;
    click(handle, "settings-back-to-files", cx)?;
    click(handle, ("view", 0usize), cx)?;
    entity.update(cx, |this, cx| this.set_setting("mode", "light".into(), cx));
    saved(handle, entity, cx).await?;
    ensure!(theme_menus::bounds(handle, "skin-sidebar").is_ok());
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            (
                this.tab().id,
                this.local_directory(),
                this.tab().pane().selection.selected.clone(),
            ) == before
        })?,
        "skin switch lost browser state"
    );
    polish::capture(handle, "lan-sidebar-light", cx)?;
    entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
    saved(handle, entity, cx).await?;
    polish::capture(handle, "lan-sidebar-dark", cx)?;
    completed.push("lan-icons-work-with-both-shells");

    click(handle, "settings", cx)?;
    plugin_platform::press(handle, format!("icons-disable:{id}"), cx)?;
    saved(handle, entity, cx).await?;
    selected(handle, entity, None, cx)?;
    plugin_platform::press(handle, format!("icons-enable:{id}"), cx)?;
    saved(handle, entity, cx).await?;
    selected(handle, entity, None, cx)?;
    choose(handle, entity, Some(id), cx).await?;
    plugin_platform::press(handle, format!("icons-uninstall:{id}"), cx)?;
    saved(handle, entity, cx).await?;
    selected(handle, entity, None, cx)?;
    completed.push("lan-icons-disable-uninstall-restore-default");
    entity.update(cx, |this, cx| this.install_plugin_bytes(&bytes, cx));
    saved(handle, entity, cx).await?;
    choose(handle, entity, Some(id), cx).await?;
    Ok(())
}

pub(in crate::ui_test::runner) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let package = IconPackage::parse(&std::fs::read(external_path("AETHER_ICON_PACKAGE")?)?)?;
    selected(handle, entity, Some(&package.id), cx)?;
    ensure!(inspect(
        handle,
        entity,
        cx,
        |this, _, _| SkinRegistry::from_settings(&this.settings)
            .current()
            .contributes
            .skin
            .layout
            .shell
            == aether_core::skin_plugins::Shell::Sidebar
    )?);
    click(handle, "settings", cx)?;
    choose(handle, entity, None, cx).await?;
    choose(handle, entity, Some(&package.id), cx).await?;
    completed.push("lan-icons-restart-keeps-choice-and-recovers-default");
    Ok(())
}
