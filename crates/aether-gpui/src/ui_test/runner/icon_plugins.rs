use super::*;
pub(super) mod lan;
use aether_core::{
    Location,
    icon_plugins::{IconRegistry, bundled_packages, original_package},
};

const SOFT: &str = "official.icons-soft-color";

async fn choose(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    id: Option<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, ("settings-section", 0usize), cx)?;
    let probe = id.map_or_else(
        || "settings-icons-default".to_owned(),
        |id| format!("settings-icons:{id}"),
    );
    category_settings::reveal_setting(handle, 0, probe.clone(), cx)?;
    click(handle, probe, cx)?;
    saved(handle, entity, cx).await?;
    selected(handle, entity, id, cx)
}

async fn saved(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    settings_controls::saved(handle, entity, cx).await?;
    polish::frames(handle, cx, 12).await
}

fn selected(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    expected: Option<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let registry = IconRegistry::from_settings(&this.settings);
            registry.active.as_deref() == expected
                && this.file_icons.package.as_ref() == registry.active_package()
        })?,
        "selection and file renderer differ"
    );
    Ok(())
}

fn folder_color(
    handle: AnyWindowHandle,
    path: &Path,
    expected: u32,
    cx: &mut AsyncApp,
) -> Result<()> {
    let bounds = theme_menus::bounds(
        handle,
        format!("file-icon-{}", Location::Local(path.into()).stable_key()),
    )?;
    theme_menus::paint_matches(
        handle,
        bounds.origin + point(bounds.size.width * 0.5, bounds.size.height * 0.66),
        rgb(expected),
        "icon folder body",
        cx,
    )
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let folder = root.join("00-folder");
    std::fs::create_dir(&folder)?;
    for name in [
        "01-report.docx",
        "02-slides.pptx",
        "03-budget.xlsx",
        "04-reader.pdf",
        "05-package.zip",
        "06-design.fig",
        "07-source.rs",
        "08-settings.json",
        "09-music.mp3",
        "10-movie.mp4",
        "11-book.epub",
        "12-setup.dmg",
        "13-disc.iso",
        "14-android.apk",
        "15-text.md",
        "16-other.bin",
    ] {
        std::fs::write(root.join(name), "icon fixture")?;
    }
    std::fs::write(
        root.join("17-photo.png"),
        include_bytes!("../fixtures/grid-blue-landscape.png"),
    )?;
    entity.update(cx, |this, cx| {
        this.load_active(cx);
        this.set_setting("mode", "light".into(), cx);
    });
    wait(handle, entity, cx, "icons directory", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    saved(handle, entity, cx).await?;
    key(handle, "cmd-2", cx)?;
    polish::frames(handle, cx, 18).await?;
    selected(handle, entity, None, cx)?;
    folder_color(handle, &folder, 0x79a8ff, cx)?;
    polish::capture(handle, "icons-original-grid-light", cx)?;
    completed.push("original-vectors-remain-default-and-paint-original-blue-folder");

    click(handle, "settings", cx)?;
    category_settings::reveal_setting(handle, 0, "settings-icons-default", cx)?;
    ensure!(!plugin_rows::present(
        handle,
        &format!("settings-icons:{SOFT}"),
        cx
    )?);
    polish::capture(handle, "icons-settings-default-only", cx)?;
    completed.push("appearance-always-offers-default-before-any-icon-plugin-is-installed");
    plugin_platform::press(handle, format!("icons-install:{SOFT}"), cx)?;
    saved(handle, entity, cx).await?;
    selected(handle, entity, None, cx)?;
    let baseline = inspect(handle, entity, cx, |this, _, _| {
        this.settings.values.clone()
    })?;
    choose(handle, entity, Some(SOFT), cx).await?;
    polish::capture(handle, "icons-settings-soft-selected", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| baseline
            .iter()
            .filter(|(k, _)| k.as_str() != "iconPlugins")
            .all(|(k, v)| this.settings.values.get(k) == Some(v)))?,
        "icon selection changed unrelated settings"
    );
    click(handle, ("settings-section", 8usize), cx)?;
    category_settings::reveal_setting(handle, 8, "settings-target-iconPlugins", cx)?;
    ensure!(!plugin_rows::present(
        handle,
        "plugin-row:official.icons-original",
        cx
    )?);
    ensure!(!plugin_rows::present(
        handle,
        &format!("icons-use:{SOFT}"),
        cx
    )?);
    polish::capture(handle, "icons-plugin-manager", cx)?;
    completed.push("enabled-plugin-adds-appearance-choice-default-is-not-a-plugin-and-selection-changes-only-icons");

    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 16).await?;
    folder_color(handle, &folder, 0xe6c781, cx)?;
    let photo = root.join("17-photo.png");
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
        "real photo thumbnail",
        cx,
    )?;
    polish::capture(handle, "icons-soft-grid-light", cx)?;
    entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
    saved(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.dark
        && this.tab().mode() == ViewMode::Grid)?);
    polish::capture(handle, "icons-soft-grid-dark", cx)?;
    for (index, mode, capture) in [
        (0usize, ViewMode::List, "icons-soft-list-dark"),
        (2usize, ViewMode::Columns, "icons-soft-columns-dark"),
    ] {
        click(handle, ("view", index), cx)?;
        ensure!(inspect(handle, entity, cx, |this, _, _| this.tab().mode() == mode)?);
        polish::frames(handle, cx, 14).await?;
        folder_color(handle, &folder, 0xe6c781, cx)?;
        polish::capture(handle, capture, cx)?;
    }
    completed.push("soft-color-icons-paint-list-grid-and-miller-in-light-and-dark-windows");

    let store = inspect(handle, entity, cx, |this, _, _| this.services.store.clone())?;
    store.assign_tags(&Location::Local(folder.clone()), &["tag-red".into()])?;
    store.assign_tags(
        &Location::Local(root.join("01-report.docx")),
        &["tag-blue".into()],
    )?;
    entity.update(cx, |this, cx| this.refresh_sidebar_tags(cx));
    wait(handle, entity, cx, "icon folder tag", |this| {
        !this.sidebar.projection_pending_for_test()
    })
    .await?;
    key(handle, "cmd-2", cx)?;
    polish::frames(handle, cx, 20).await?;
    folder_color(handle, &folder, 0xff8c85, cx)?;
    let dot_key = inspect(handle, entity, cx, |this, _, _| {
        format!(
            "file-tags:grid-{}:{}:tag-blue",
            this.tab().pane().id,
            Location::Local(root.join("01-report.docx")).stable_key()
        )
    })?;
    let dot = theme_menus::bounds(handle, dot_key)?;
    theme_menus::paint_matches(
        handle,
        dot.center(),
        rgb(0x007aff),
        "blue file tag alongside new icons",
        cx,
    )?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .sidebar
        .tags_for(&Location::Local(root.join("01-report.docx")))
        .iter()
        .any(|id| id == "tag-blue"))?);
    polish::capture(handle, "icons-soft-tagged-grid", cx)?;
    completed.push("soft-folder-recolors-from-tags-and-file-tag-projection-remains");

    let (services, paths, location) = inspect(handle, entity, cx, |this, _, _| {
        (
            this.services.clone(),
            this.paths.clone(),
            this.tab().pane().location.clone(),
        )
    })?;
    let (second, other) =
        cx.update(|cx| crate::app::create_window(services, paths, location, None, true, cx))?;
    wait(second, &other, cx, "icons second window", |this| {
        this.tab().pane().loading == LoadState::Ready && this.file_icons.package.id == SOFT
    })
    .await?;
    click(handle, "settings", cx)?;
    plugin_platform::press(handle, format!("icons-disable:{SOFT}"), cx)?;
    saved(handle, entity, cx).await?;
    selected(handle, entity, None, cx)?;
    wait(second, &other, cx, "icons disable broadcast", |this| {
        this.file_icons.package.id == original_package().id
    })
    .await?;
    choose(handle, entity, None, cx).await?;
    ensure!(!plugin_rows::present(
        handle,
        &format!("settings-icons:{SOFT}"),
        cx
    )?);
    plugin_platform::press(handle, format!("icons-enable:{SOFT}"), cx)?;
    saved(handle, entity, cx).await?;
    selected(handle, entity, None, cx)?;
    choose(handle, entity, Some(SOFT), cx).await?;
    wait(second, &other, cx, "icons use broadcast", |this| {
        this.file_icons.package.id == SOFT
    })
    .await?;
    cx.update(|cx| second.update(cx, |_, window, _| window.remove_window()))?;
    completed
        .push("disable-restores-original-enable-keeps-choice-and-use-broadcasts-to-other-window");

    let mut local = bundled_packages()[0].clone();
    local.id = "example.local-icons".into();
    local.name = "Local icon fixture".into();
    let path = root.join("local-icons.json");
    std::fs::write(&path, serde_json::to_vec(&local)?)?;
    plugin_platform::press(handle, "plugin-category:mine", cx)?;
    aether_platform::dialogs::testing::select_files_on_next_open(vec![path]);
    plugin_platform::press(handle, "plugin-install", cx)?;
    wait(handle, entity, cx, "local icons installed", |this| {
        IconRegistry::from_settings(&this.settings)
            .packages
            .iter()
            .any(|p| p.package.id == "example.local-icons")
    })
    .await?;
    saved(handle, entity, cx).await?;
    selected(handle, entity, Some(SOFT), cx)?;
    choose(handle, entity, Some("example.local-icons"), cx).await?;
    let before = inspect(handle, entity, cx, |this, _, _| {
        this.settings.values.clone()
    })?;
    local
        .contributes
        .file_icons
        .icons
        .get_mut("folder")
        .unwrap()
        .svg = "<script/>".into();
    let invalid = serde_json::to_vec(&local)?;
    entity.update(cx, |this, cx| this.install_plugin_bytes(&invalid, cx));
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.settings.values
            == before
            && this.error.is_some())?,
        "invalid icon update changed settings"
    );
    entity.update(cx, |this, cx| {
        this.error = None;
        cx.notify();
    });
    plugin_platform::press(handle, "icons-uninstall:example.local-icons", cx)?;
    saved(handle, entity, cx).await?;
    selected(handle, entity, None, cx)?;
    completed.push(
        "local-json-picker-installs-use-selects-invalid-svg-is-atomic-uninstall-restores-original",
    );

    plugin_platform::press(handle, "plugin-category:official", cx)?;
    choose(handle, entity, Some(SOFT), cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(650.))))?;
    polish::frames(handle, cx, 16).await?;
    category_settings::reveal_setting(handle, 0, "settings-target-fileIcons", cx)?;
    polish::capture(handle, "icons-settings-narrow-dark", cx)?;
    let section = theme_menus::bounds(handle, "settings-target-fileIcons")?;
    for probe in [
        "settings-icons-default".to_owned(),
        format!("settings-icons:{SOFT}"),
    ] {
        let option = theme_menus::bounds(handle, probe)?;
        ensure!(
            option.left() >= section.left() && option.right() <= section.right(),
            "icon option overflows"
        );
    }
    click(handle, ("settings-section", 8usize), cx)?;
    category_settings::reveal_setting(handle, 8, "settings-target-iconPlugins", cx)?;
    polish::capture(handle, "icons-plugin-manager-narrow", cx)?;
    let row = theme_menus::bounds(handle, format!("plugin-row:{SOFT}"))?;
    let actions = theme_menus::bounds(handle, format!("plugin-row-actions:{SOFT}"))?;
    let title = theme_menus::bounds(handle, format!("plugin-row-title:{SOFT}"))?;
    ensure!(
        actions.right() <= row.right() && title.right() <= actions.left(),
        "icon plugin row overflows"
    );
    completed.push("icon-manager-fits-narrow-window-and-keeps-soft-choice-for-restart");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    selected(handle, entity, Some(SOFT), cx)?;
    click(handle, "settings", cx)?;
    choose(handle, entity, None, cx).await?;
    choose(handle, entity, Some(SOFT), cx).await?;
    polish::capture(handle, "icons-restored-after-restart", cx)?;
    completed
        .push("independent-restart-restores-selected-package-and-original-remains-recoverable");
    Ok(())
}
