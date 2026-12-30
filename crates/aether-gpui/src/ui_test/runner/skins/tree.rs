//! 让编译后才生成的外部包接管真实窗口，所有按钮均按实测几何点击。
use super::*;
use aether_core::skin_plugins::SkinPackage;

pub(super) async fn exercise(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    external: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let bytes = std::fs::read(external.join("tree.json"))?;
    let original = SkinPackage::parse(&bytes)?;
    let draft = scene_drafts(entity, cx).join("tree-draft.json");
    std::fs::write(&draft, &bytes)?;
    let before = current(handle, entity, cx)?;
    let snapshot = |this: &Explorer| {
        (
            this.tab().id,
            this.local_directory(),
            this.tab().pane().selection.selected.clone(),
            this.tab().browser().navigation.history.clone(),
            this.settings.bool("verticalTabs"),
        )
    };
    let initial = entity.read_with(cx, |this, _| snapshot(this));
    ensure!(initial.2.len() == 1);
    entity.update(cx, |this, cx| this.start_skin_trial(draft.clone(), cx));
    wait(handle, entity, cx, "external tree", |this| {
        this.appearance.skin.as_ref() == &original.contributes.skin
    })
    .await?;
    polish::frames(handle, cx, 18).await?;
    let bounds = |id: &'static str| settings_controls::bounds(handle, id);
    let geometry = |ids: &[&'static str]| {
        ids.iter()
            .map(|&id| (id, bounds(id).ok()))
            .collect::<Vec<_>>()
    };
    capture(handle, "tree-wide", cx).await?;
    ensure!(
        bounds("tree-NewFolder")?.bottom() <= bounds("tree-List")?.top()
            && bounds("tree-List")?.bottom() <= bounds("tree-Grid")?.top()
            && bounds("tree-Grid")?.right() <= bounds("tree-sidebar")?.left()
            && bounds("tree-sidebar")?.right() <= bounds("tree-files")?.left()
            && bounds("tree-tabs")?.bottom() <= bounds("address-bar")?.top()
            && bounds("tree-files")?.size.width > px(600.),
        "Unexpected wide tree geometry: {:?}",
        geometry(&[
            "tree-NewFolder",
            "tree-List",
            "tree-Grid",
            "tree-sidebar",
            "tree-files",
            "tree-tabs",
            "address-bar"
        ])
    );
    click(handle, "tree-Grid", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().mode() == ViewMode::Grid),
        "Grid action missing"
    );
    click(handle, "tree-List", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().mode() == ViewMode::List),
        "List action missing"
    );
    click(handle, "tree-Rename", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.dialog == Some(Dialog::Rename)),
        "Missing native rename dialog"
    );
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 8).await?;
    click(handle, "tree-DeselectAll", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this
            .tab()
            .pane()
            .selection
            .selected
            .is_empty())
            && !plugin_rows::present(handle, "tree-Rename", cx)?
            && !plugin_rows::present(handle, "tree-Info", cx)?,
        "Selection group still visible"
    );
    capture(handle, "tree-unselected", cx).await?;
    let id = list_columns::check_id(handle, entity, 0, Some("alpha.txt"), cx)?;
    click(handle, id, cx)?;
    ensure!(
        plugin_rows::present(handle, "tree-Rename", cx)?
            && entity.read_with(cx, |this, _| snapshot(this) == initial)
    );
    click(handle, "tree-Preview", cx)?;
    polish::frames(handle, cx, 14).await?;
    ensure!(bounds("tree-preview")?.left() >= bounds("tree-files")?.right());
    completed.push("tree-native-actions-and-selection");

    handle.update(cx, |_, window, _| window.resize(size(px(990.), px(720.))))?;
    polish::frames(handle, cx, 14).await?;
    capture(handle, "tree-compact", cx).await?;
    ensure!(
        bounds("tree-Forward")?.right() <= bounds("tree-NewFolder")?.left()
            && bounds("tree-NewFolder")?.bottom() <= bounds("tree-files")?.top()
            && bounds("directory-search")?.bottom() <= bounds("tree-NewFolder")?.top()
            && bounds("tree-tabs")?.top() >= bounds("tree-status")?.bottom()
            && bounds("tree-files")?.size.width >= px(340.)
            && bounds("tree-preview")?.left() >= bounds("tree-files")?.right()
            && !plugin_rows::present(handle, "tree-Grid", cx)?,
        "Compact tree did not reflow: {:?}",
        geometry(&[
            "tree-Forward",
            "tree-NewFolder",
            "directory-search",
            "tree-tabs",
            "tree-status",
            "tree-files",
            "tree-preview"
        ])
    );
    click(handle, "tree-Preview", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(1280.), px(800.))))?;
    completed.push("tree-responsive-reflow");

    let mut changed: serde_json::Value = serde_json::from_slice(&bytes)?;
    let children = changed["contributes"]["skin"]["ui"]["wide"]["body"]["children"]
        .as_array_mut()
        .unwrap();
    let mut rail = children.remove(0);
    rail["tone"] = json!("inspector");
    rail["children"][0]["square"] = json!(false);
    rail["children"].as_array_mut().unwrap().swap(2, 3);
    children.push(rail);
    let revised = serde_json::to_vec(&changed)?;
    let package = SkinPackage::parse(&revised)?;
    std::fs::write(&draft, &revised)?;
    wait(handle, entity, cx, "live tree reorder", |this| {
        this.appearance.skin.as_ref() == &package.contributes.skin
    })
    .await?;
    polish::frames(handle, cx, 12).await?;
    capture(handle, "tree-revised", cx).await?;
    ensure!(
        bounds("tree-Grid")?.left() >= bounds("tree-files")?.right()
            && bounds("tree-Grid")?.bottom() <= bounds("tree-List")?.top(),
        "Live reorder missing"
    );
    changed["contributes"]["skin"]["ui"]["wide"]["body"]["children"][3]["children"][0]["action"] =
        json!("runScript");
    std::fs::write(&draft, serde_json::to_vec(&changed)?)?;
    wait(handle, entity, cx, "reject unknown command", |this| {
        this.skin_trial.as_ref().is_some_and(|t| t.error.is_some())
    })
    .await?;
    click(handle, "skin-trial-apply", cx)?;
    ensure!(
        current(handle, entity, cx)? == before
            && entity.read_with(cx, |this, _| this.skin_trial.is_some()
                && this.appearance.skin.as_ref() == &package.contributes.skin
                && snapshot(this) == initial)
            && bounds("tree-Grid")?.left() >= bounds("tree-files")?.right()
    );
    std::fs::write(&draft, &revised)?;
    wait(handle, entity, cx, "recover live tree", |this| {
        this.skin_trial.as_ref().is_some_and(|t| t.error.is_none())
    })
    .await?;
    completed.push("tree-live-edit-and-recovery");
    click(handle, "skin-trial-apply", cx)?;
    settled(handle, entity, cx).await?;
    ensure!(
        current(handle, entity, cx)? == package.id
            && entity.read_with(cx, |this, _| this.skin_trial.is_none()
                && snapshot(this) == initial)
    );
    capture(handle, "tree-installed", cx).await?;
    click(handle, "tree-Sidebar", cx)?;
    ensure!(!plugin_rows::present(handle, "tree-sidebar", cx)?);
    click(handle, "tree-settings", cx)?;
    polish::frames(handle, cx, 10).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.page == Page::Settings)
            && !plugin_rows::present(handle, "tree-NewFolder", cx)?
    );
    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 10).await?;
    click(handle, "tree-Sidebar", cx)?;
    ensure!(
        plugin_rows::present(handle, "tree-sidebar", cx)?
            && entity.read_with(cx, |this, _| !this.show_preview
                && snapshot(this) == initial)
    );
    completed.push("tree-settings-and-install");
    Ok(())
}
