use super::*;
use aether_core::plugins::{
    PluginPackage, PluginRegistry,
    sidebar::{CustomItem, DirectoryTarget, Section},
};
use settings_controls::{bounds, saved};

const ID: &str = "example.my-sidebar";

fn registry(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<PluginRegistry> {
    inspect(handle, entity, cx, |this, _, _| {
        PluginRegistry::from_settings(&this.settings)
    })
}

fn projected(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<Vec<(Section, Vec<String>)>> {
    inspect(handle, entity, cx, |this, _, _| {
        this.sidebar_keys_for_test()
    })
}

fn press(handle: AnyWindowHandle, id: impl Into<String>, cx: &mut AsyncApp) -> Result<()> {
    let id: String = id.into();
    let section = if id.starts_with("plugin-group")
        || id.starts_with("plugin-add")
        || id.starts_with("sidebar-layout-select:")
        || id == "plugin-export"
        || id == "plugin-reset"
    {
        0
    } else {
        8
    };
    click(handle, ("settings-section", section), cx)?;
    category_settings::reveal_setting(handle, section, id.clone(), cx)?;
    click(handle, id, cx)
}

fn press_item(handle: AnyWindowHandle, id: String, cx: &mut AsyncApp) -> Result<()> {
    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, "plugin-items-scroll", cx)?;
    for _ in 0..5 {
        let viewport = bounds(handle, "plugin-items-scroll")?;
        let item = bounds(handle, id.clone())?;
        if item.top() >= viewport.top() && item.bottom() <= viewport.bottom() {
            return click(handle, id, cx);
        }
        zoom::scroll(
            handle,
            viewport.center(),
            ScrollDelta::Pixels(point(px(0.), viewport.center().y - item.center().y)),
            false,
            cx,
        )?;
    }
    anyhow::bail!("could not scroll to plugin item {id}")
}

fn sidebar_click(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    id: impl Into<ElementId>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let id = id.into();
    draw(handle, cx)?;
    let scroll = inspect(handle, entity, cx, |this, _, _| {
        this.sidebar_scroll_for_test()
    })?;
    let target = bounds(handle, id.clone())?;
    scroll.set_offset(point(
        px(0.),
        (scroll.offset().y - target.center().y + scroll.bounds().center().y).min(px(0.)),
    ));
    draw(handle, cx)?;
    click(handle, id, cx)
}

fn section_expanded(handle: AnyWindowHandle, section: Section, cx: &mut AsyncApp) -> Result<bool> {
    draw(handle, cx)?;
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("missing AX tree")?;
    let tree: serde_json::Value = serde_json::from_str(&tree)?;
    let id = format!(
        "{:?}",
        ElementId::from(("sidebar-section", section as usize))
    );
    let node = tree["nodes"]
        .as_object()
        .context("missing AX nodes")?
        .values()
        .find(|node| node["element_id"] == id)
        .context("missing section heading")?;
    node["aria"]["expanded"]
        .as_bool()
        .context("missing expanded state")
}

async fn install(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    path: &Path,
    cx: &mut AsyncApp,
) -> Result<()> {
    aether_platform::dialogs::testing::select_files_on_next_open(vec![path.to_owned()]);
    press(handle, "plugin-install", cx)?;
    wait(handle, entity, cx, "plugin installed", |this| {
        PluginRegistry::from_settings(&this.settings)
            .packages
            .iter()
            .any(|p| p.id == ID)
    })
    .await?;
    saved(handle, entity, cx).await?;
    click(handle, "dismiss-notice", cx)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "sidebar plugin fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(850.))))?;
    entity.update(cx, |this, cx| this.set_setting("mode", "light".into(), cx));
    let original = projected(handle, entity, cx)?;
    sidebar_click(
        handle,
        entity,
        ("sidebar-section", Section::Favorites as usize),
        cx,
    )?;
    ensure!(
        !section_expanded(handle, Section::Favorites, cx)?,
        "favorites did not collapse"
    );
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    press(handle, "plugin-category:mine", cx)?;
    let mut package = PluginPackage::parse(include_bytes!(
        "../../../../../plugins/sidebar-customizer/aether-plugin.json"
    ))?;
    package.id = ID.into();
    package.name = "我的侧栏".into();
    package.contributes.sidebar.items = (0..24)
        .map(|i| CustomItem {
            id: format!("folder-{i:02}"),
            label: format!("项目文件夹 {i:02}"),
            section: Section::Devices,
            target: DirectoryTarget::HomeRelative {
                path: "Documents".into(),
            },
        })
        .collect();
    let path = root.join("aether-plugin.json");
    std::fs::write(&path, serde_json::to_vec_pretty(&package)?)?;
    install(handle, entity, &path, cx).await?;
    ensure!(
        registry(handle, entity, cx)?.active.as_deref() == Some(ID),
        "install did not activate the sidebar"
    );
    ensure!(
        projected(handle, entity, cx)?[0].1[1] == "downloads",
        "package item order did not apply"
    );
    completed.push("independent-json-package-installs-and-activates-in-one-step");
    ensure!(
        !super::plugin_rows::present(handle, "plugin-items-scroll", cx)?,
        "sidebar editor still lives in Plugins"
    );
    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, "settings-card-sidebar", cx)?;
    ensure!(
        bounds(handle, "sidebar-layout-editor")?.size.width <= px(681.),
        "sidebar editor stretched across the settings page"
    );
    completed.push("sidebar-layout-editor-belongs-to-appearance-and-keeps-a-readable-width");

    press_item(handle, "plugin-item-up:downloads".into(), cx)?;
    press_item(handle, "plugin-item-visible:sidebar-home".into(), cx)?;
    let favorites = &projected(handle, entity, cx)?[0].1;
    ensure!(
        favorites[0] == "downloads" && !favorites.iter().any(|key| key == "sidebar-home"),
        "item move/hide did not apply"
    );
    press_item(handle, "plugin-item-visible:sidebar-home".into(), cx)?;
    press(handle, "plugin-group:devices", cx)?;
    press(handle, "plugin-group-up", cx)?;
    ensure!(
        projected(handle, entity, cx)?[0].0 == Section::Devices,
        "section move did not apply"
    );
    press(handle, "plugin-group:remote", cx)?;
    press(handle, "plugin-group-visible", cx)?;
    ensure!(
        projected(handle, entity, cx)?.len() == 5,
        "hidden group still projected"
    );
    press(handle, "plugin-group-visible", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    ensure!(
        !section_expanded(handle, Section::Favorites, cx)?
            && section_expanded(handle, Section::Devices, cx)?,
        "reordering transferred collapse state to a different group"
    );
    sidebar_click(
        handle,
        entity,
        ("sidebar-section", Section::Devices as usize),
        cx,
    )?;
    sidebar_click(
        handle,
        entity,
        ("sidebar-section", Section::Favorites as usize),
        cx,
    )?;
    ensure!(
        bounds(handle, ("place", 4usize))?.top() < bounds(handle, "sidebar-home")?.top(),
        "actual sidebar row order differs from configuration"
    );
    polish::frames(handle, cx, 12).await?;
    polish::capture(handle, "sidebar-plugin-reordered", cx)?;
    completed
        .push("group-and-item-order-visibility-and-collapse-identity-apply-to-rendered-sidebar");

    click(handle, "settings", cx)?;
    press(handle, "plugin-group:favorites", cx)?;
    press(handle, "plugin-add-current", cx)?;
    let item = registry(handle, entity, cx)?
        .layout(ID)
        .unwrap()
        .items
        .last()
        .unwrap()
        .clone();
    ensure!(
        item.target.resolve(root) == Some(root.to_path_buf()),
        "add current directory saved the wrong target"
    );
    click(handle, "settings-back-to-files", cx)?;
    go(handle, entity, &root.join("destination"), cx).await?;
    sidebar_click(handle, entity, format!("sidebar-custom:{}", item.id), cx)?;
    wait(handle, entity, cx, "custom sidebar navigation", |this| {
        this.local_directory().as_deref() == Some(root)
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    click(handle, "settings", cx)?;
    press_item(handle, format!("plugin-item-delete:{}", item.key()), cx)?;
    ensure!(
        root.join("alpha.txt").exists()
            && !registry(handle, entity, cx)?
                .layout(ID)
                .unwrap()
                .items
                .iter()
                .any(|entry| entry.id == item.id),
        "remove entry affected files or kept the shortcut"
    );
    completed.push("custom-folder-entry-navigates-and-removal-preserves-directory-contents");

    press(handle, "plugin-group:types", cx)?;
    press_item(handle, "plugin-item-up:family-documents".into(), cx)?;
    press_item(handle, "plugin-item-visible:family-documents".into(), cx)?;
    let types = projected(handle, entity, cx)?
        .into_iter()
        .find(|(section, _)| *section == Section::Types)
        .unwrap()
        .1;
    ensure!(
        !types
            .iter()
            .any(|id| id == "family-documents" || id == "kind-pdf"),
        "hidden parent leaked child types"
    );
    press_item(handle, "plugin-item-visible:family-documents".into(), cx)?;
    click(handle, "settings-back-to-files", cx)?;
    sidebar_click(
        handle,
        entity,
        ("sidebar-section", Section::Types as usize),
        cx,
    )?;
    sidebar_click(handle, entity, "expand-family-documents", cx)?;
    let types = projected(handle, entity, cx)?
        .into_iter()
        .find(|(section, _)| *section == Section::Types)
        .unwrap()
        .1;
    let parent = types
        .iter()
        .position(|id| id == "family-documents")
        .context("missing parent type")?;
    let child = types
        .iter()
        .position(|id| id == "kind-pdf")
        .context("missing child type")?;
    ensure!(
        child > parent
            && types[parent + 1..=child]
                .iter()
                .all(|id| id.starts_with("kind-")),
        "type reorder detached a child from its parent"
    );
    sidebar_click(handle, entity, "expand-family-documents", cx)?;
    sidebar_click(
        handle,
        entity,
        ("sidebar-section", Section::Types as usize),
        cx,
    )?;
    completed.push("type-sorting-retains-parent-child-structure-and-parent-visibility");

    click(handle, "settings", cx)?;
    lifecycle(handle, entity, &path, root, &original, completed, cx).await?;
    selection(handle, entity, completed, cx).await?;
    layouts(handle, entity, completed, cx).await?;
    saved(handle, entity, cx).await?;
    let expected = registry(handle, entity, cx)?;
    let stored = inspect(handle, entity, cx, |this, _, _| {
        this.services.store.load_settings()
    })??;
    ensure!(
        PluginRegistry::from_settings(&stored) == expected,
        "plugin configuration was not persisted"
    );
    entity.update(cx, |this, cx| this.reload_settings(cx));
    wait(handle, entity, cx, "plugin settings reloaded", |this| {
        this.settings.revision == stored.revision
    })
    .await?;
    ensure!(
        registry(handle, entity, cx)? == expected,
        "settings reload changed plugin configuration"
    );
    completed.push("plugin-package-and-user-overrides-persist-through-store-reload");
    Ok(())
}

async fn lifecycle(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    path: &Path,
    root: &Path,
    original: &[(Section, Vec<String>)],
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let configured = registry(handle, entity, cx)?.layout(ID).unwrap().clone();
    let export = root.join("exported.aether-plugin.json");
    aether_platform::dialogs::testing::save_to_on_next_open(export.clone());
    press(handle, "plugin-export", cx)?;
    wait(handle, entity, cx, "plugin exported", |_| export.exists()).await?;
    ensure!(
        PluginPackage::parse(&std::fs::read(&export)?)?
            .contributes
            .sidebar
            == configured,
        "export did not include current configuration"
    );
    let before = registry(handle, entity, cx)?;
    let bad = root.join("bad-plugin.json");
    std::fs::write(&bad, br#"{"schemaVersion":99,"id":"example.my-sidebar"}"#)?;
    aether_platform::dialogs::testing::select_files_on_next_open(vec![bad]);
    press(handle, "plugin-install", cx)?;
    wait(handle, entity, cx, "bad plugin rejected", |this| {
        this.error.is_some()
    })
    .await?;
    ensure!(
        registry(handle, entity, cx)? == before,
        "invalid update changed installed configuration"
    );
    entity.update(cx, |this, cx| {
        this.error = None;
        cx.notify();
    });
    press(handle, format!("plugin-enable:{ID}"), cx)?;
    ensure!(
        projected(handle, entity, cx)? == original,
        "disable did not restore default catalog"
    );
    press(handle, format!("plugin-uninstall:{ID}"), cx)?;
    ensure!(
        registry(handle, entity, cx)?.packages.is_empty()
            && registry(handle, entity, cx)?.configurations[ID] == configured,
        "uninstall lost saved configuration"
    );
    install(handle, entity, path, cx).await?;
    ensure!(
        registry(handle, entity, cx)?.active_layout() == Some(&configured),
        "reinstall failed to restore user configuration"
    );
    press(handle, "plugin-reset", cx)?;
    let default = PluginPackage::parse(&std::fs::read(path)?)?
        .contributes
        .sidebar;
    ensure!(
        registry(handle, entity, cx)?.active_layout() == Some(&default),
        "reset did not use package defaults"
    );
    press(handle, "plugin-group:favorites", cx)?;
    press_item(handle, "plugin-item-up:downloads".into(), cx)?;
    completed.push("export-invalid-update-disable-uninstall-reinstall-and-reset-use-one-lifecycle");
    Ok(())
}

async fn selection(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    const OFFICIAL: &str = "aether.sidebar-customizer";
    press(handle, "plugin-category:official", cx)?;
    press(handle, format!("plugin-install-bundled:{OFFICIAL}"), cx)?;
    saved(handle, entity, cx).await?;
    ensure!(
        registry(handle, entity, cx)?.packages.len() == 2
            && registry(handle, entity, cx)?.active.as_deref() == Some(OFFICIAL),
        "installing a second package did not activate it or removed another package"
    );
    ensure!(
        registry(handle, entity, cx)?.is_bundled(OFFICIAL)
            && !registry(handle, entity, cx)?.is_bundled(ID),
        "official and imported package sources were mixed"
    );
    ensure!(
        projected(handle, entity, cx)?[0].1[0] == "sidebar-home",
        "switching providers kept the previous layout"
    );
    click(handle, "dismiss-notice", cx)?;
    category_settings::reveal_setting(handle, 8, "settings-heading", cx)?;
    polish::move_pointer(handle, point(px(16.), px(16.)), cx)?;
    polish::frames(handle, cx, 24).await?;
    polish::capture(handle, "sidebar-plugin-official", cx)?;
    press(handle, "plugin-category:mine", cx)?;
    press(handle, format!("sidebar-layout-select:{ID}"), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_editor
            .selected
            .as_deref()
            == Some(ID))?
            && registry(handle, entity, cx)?.active.as_deref() == Some(OFFICIAL),
        "selecting a configuration silently changed the active provider"
    );
    category_settings::reveal_setting(handle, 0, "plugin-items-scroll", cx)?;
    ensure!(
        bounds(handle, "plugin-item:downloads")?.top()
            < bounds(handle, "plugin-item:sidebar-home")?.top(),
        "editor did not load the selected package configuration"
    );
    press(handle, format!("plugin-enable:{ID}"), cx)?;
    press(handle, "plugin-category:official", cx)?;
    ensure!(!super::plugin_rows::present(
        handle,
        &format!("plugin-uninstall:{OFFICIAL}"),
        cx
    )?);
    ensure!(
        registry(handle, entity, cx)?.is_bundled(OFFICIAL)
            && registry(handle, entity, cx)?.active.as_deref() == Some(ID)
            && projected(handle, entity, cx)?[0].1[0] == "downloads",
        "switching back did not retain the inactive official package and local layout"
    );
    saved(handle, entity, cx).await?;
    press(handle, "plugin-category:mine", cx)?;
    completed.push(
        "official-and-my-plugins-separate-by-installation-source-with-explicit-provider-switch",
    );
    Ok(())
}

async fn layouts(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    workbench_layout(handle, "workbench-form-light-1200", cx).await?;
    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, "settings-card-sidebar", cx)?;
    polish::move_pointer(handle, point(px(16.), px(16.)), cx)?;
    polish::frames(handle, cx, 24).await?;
    polish::capture(handle, "sidebar-plugin-editor-light", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
    workbench_layout(handle, "workbench-form-dark-900", cx).await?;
    press(handle, "plugin-group:devices", cx)?;
    category_settings::reveal_setting(handle, 0, "plugin-items-scroll", cx)?;
    let before = bounds(handle, "plugin-item:custom:folder-00")?;
    ensure!(
        before.size.height >= px(43.)
            && bounds(handle, "plugin-items-scroll")?.size.height <= px(321.),
        "long editor list stretched or squeezed its rows"
    );
    press_item(handle, "plugin-item-visible:custom:folder-23".into(), cx)?;
    ensure!(
        registry(handle, entity, cx)?
            .active_layout()
            .unwrap()
            .hidden_items
            .contains(&"custom:folder-23".into()),
        "last entry of long list was not reachable"
    );
    polish::frames(handle, cx, 24).await?;
    polish::capture(handle, "sidebar-plugin-editor-dark-scroll", cx)?;
    ensure!(
        bounds(handle, "plugin-item:custom:folder-00")?.top() < before.top(),
        "wheel did not scroll the nested list"
    );
    category_settings::reveal_setting(handle, 0, "settings-card-sidebar", cx)?;
    polish::capture(handle, "sidebar-plugin-editor-dark", cx)?;
    completed.push("light-1200-and-dark-900-layouts-keep-26-item-editor-bounded-and-scrollable");
    completed
        .push("workbench-name-is-labeled-aligned-with-save-and-separated-from-secondary-actions");
    Ok(())
}

async fn workbench_layout(handle: AnyWindowHandle, capture: &str, cx: &mut AsyncApp) -> Result<()> {
    click(handle, ("settings-section", 8usize), cx)?;
    polish::frames(handle, cx, 24).await?;
    category_settings::reveal_setting(handle, 8, "workbench-profiles", cx)?;
    let input = bounds(handle, "workbench-name")?;
    let save = bounds(handle, "workbench-save")?;
    let label = bounds(handle, "workbench-name-label")?;
    let import = bounds(handle, "workbench-import")?;
    ensure!(
        (input.size.height - px(48.)).abs() <= px(1.)
            && input.size.width >= px(220.)
            && (input.center().y - save.center().y).abs() <= px(1.)
            && input.right() <= save.left()
            && label.bottom() <= input.top()
            && import.top() >= input.bottom(),
        "workbench form is cramped or misaligned: {input:?} / {save:?}"
    );
    category_settings::reveal_setting(handle, 8, "workbench-profiles", cx)?;
    polish::frames(handle, cx, 24).await?;
    let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
    ensure!(
        bounds(handle, "workbench-name-label")?.top() >= px(0.)
            && bounds(handle, "workbench-import")?.bottom() <= viewport.height,
        "workbench form is not fully visible after scrolling"
    );
    polish::capture(handle, capture, cx)
}

pub(super) async fn settings_details(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    for (mode, index, width, height) in
        [("light", 1usize, 1200., 800.), ("dark", 2usize, 900., 600.)]
    {
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        category_settings::reveal_setting(handle, 0, ("appearance-mode", index), cx)?;
        click(handle, ("appearance-mode", index), cx)?;
        saved(handle, entity, cx).await?;
        category_settings::reveal_setting(handle, 0, "settings-font-choose", cx)?;
        click(handle, "settings-font-choose", cx)?;
        category_settings::reveal_setting(handle, 0, "settings-font-search", cx)?;
        click(handle, "settings-font-search", cx)?;
        text(handle, "Helvetica", cx)?;
        polish::frames(handle, cx, 24).await?;
        polish::capture(handle, &format!("font-search-{mode}-{width:.0}"), cx)?;
        category_settings::reveal_setting(handle, 0, "settings-font-choose", cx)?;
        click(handle, "settings-font-choose", cx)?;
        click(handle, ("settings-section", 8usize), cx)?;
        press(handle, "plugin-category:mine", cx)?;
        workbench_layout(handle, &format!("workbench-details-{mode}-{width:.0}"), cx).await?;
        click(handle, ("settings-section", 0usize), cx)?;
        polish::frames(handle, cx, 24).await?;
    }
    completed.push("font-search-and-workbench-form-visible-in-light-wide-and-dark-narrow-window");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "saved plugin bootstrapped", |this| {
        this.tab().pane().loading == LoadState::Ready && this.settings.revision > 0
    })
    .await?;
    let registry = registry(handle, entity, cx)?;
    ensure!(
        registry.active.as_deref() == Some(ID)
            && registry.is_bundled("aether.sidebar-customizer")
            && !registry.is_bundled(ID)
            && registry
                .active_layout()
                .unwrap()
                .hidden_items
                .contains(&"custom:folder-23".into()),
        "process restart lost plugin state"
    );
    ensure!(
        projected(handle, entity, cx)?[0].1[0] == "downloads",
        "process restart lost sidebar ordering"
    );
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    press(handle, "plugin-category:mine", cx)?;
    polish::frames(handle, cx, 24).await?;
    polish::capture(handle, "sidebar-plugin-after-restart", cx)?;
    completed.push("installed-plugin-activation-layout-and-visibility-survive-process-restart");
    Ok(())
}
