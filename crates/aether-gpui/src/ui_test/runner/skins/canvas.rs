//! 在真实窗口验证无预制框架画布和局部交互。
use super::*;
use aether_core::skin_plugins::SkinPackage;

pub(super) async fn exercise(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    external: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let bytes = std::fs::read(external.join("canvas.json"))?;
    let package = SkinPackage::parse(&bytes)?;
    let draft = scene_drafts(entity, cx).join("canvas-draft.json");
    std::fs::write(&draft, &bytes)?;
    let snapshot = |this: &Explorer| {
        (
            this.tab().id,
            this.local_directory(),
            this.tab().pane().selection.selected.clone(),
        )
    };
    let initial = entity.read_with(cx, |this, _| snapshot(this));
    entity.update(cx, |this, cx| this.start_skin_trial(draft.clone(), cx));
    wait(handle, entity, cx, "external canvas", |this| {
        this.appearance.skin.as_ref() == &package.contributes.skin
    })
    .await?;
    polish::frames(handle, cx, 18).await?;
    let b = |id: &str| settings_controls::bounds(handle, id.to_owned());
    ensure!(
        b("canvas-titlebar")?.top() == px(12.) && b("canvas-titlebar")?.size.height == px(44.),
        "Host added an undeclared titlebar"
    );
    ensure!(!plugin_rows::present(handle, "canvas-drawer", cx)?);
    ensure!(entity.read_with(cx, |this, _| snapshot(this) == initial));
    capture(handle, "canvas-wide", cx).await?;
    click(handle, "canvas-toggle", cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        b("canvas-drawer")?.top() == px(68.)
            && b("canvas-drawer")?.right() <= px(1280.)
            && b("canvas-grid")?.right() <= b("canvas-list")?.left()
    );
    ensure!(b("canvas-grid")?.bottom() <= b("canvas-new-tab")?.top());
    capture(handle, "canvas-drawer", cx).await?;
    let initial_width = b("canvas-drawer")?.size.width;
    let start = b("canvas-resize-drawer")?.center();
    let end = start - point(px(48.), px(0.));
    settings_controls::drag_start(handle, start, end, cx)?;
    polish::frames(handle, cx, 3).await?;
    settings_controls::drag_release(handle, end, cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(
        b("canvas-drawer")?.size.width > initial_width + px(24.),
        "Panel resize did not change the actual canvas"
    );
    let resized_width = b("canvas-drawer")?.size.width;
    click(handle, "canvas-resize-drawer", cx)?;
    key(handle, "right", cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(
        b("canvas-drawer")?.size.width == resized_width + px(8.),
        "Focused resize handle ignored the keyboard"
    );
    click(handle, "canvas-grid", cx)?;
    ensure!(entity.read_with(cx, |this, _| this.tab().mode() == ViewMode::Grid));
    click(handle, "canvas-list", cx)?;
    ensure!(entity.read_with(cx, |this, _| this.tab().mode() == ViewMode::List));
    click(handle, "canvas-close", cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(!plugin_rows::present(handle, "canvas-drawer", cx)?);
    pointer(
        handle,
        b("canvas-toggle")?.center(),
        Modifiers::default(),
        2,
        cx,
    )?;
    polish::frames(handle, cx, 6).await?;
    ensure!(plugin_rows::present(handle, "canvas-drawer", cx)?);
    click(handle, "canvas-drawer", cx)?;
    ensure!(
        handle.update(cx, |_, window, cx| {
            entity.read(cx).skin_ui.focus["drawer"].contains_focused(window, cx)
        })?,
        "Canvas panel did not retain focus above the underlying file area"
    );
    key(handle, "escape", cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(
        !plugin_rows::present(handle, "canvas-drawer", cx)?,
        "Escape did not close the focused local panel"
    );
    click(handle, "canvas-toggle", cx)?;
    polish::frames(handle, cx, 6).await?;
    click(handle, "canvas-close", cx)?;
    key(handle, "enter", cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(entity.read_with(cx, |this, _| snapshot(this) == initial));
    completed.push("canvas-native-layout-local-state-and-commands");
    click(handle, "canvas-settings", cx)?;
    polish::frames(handle, cx, 10).await?;
    ensure!(entity.read_with(cx, |this, _| this.page == Page::Settings));
    click(handle, "settings-back-to-files", cx)?;
    polish::frames(handle, cx, 10).await?;
    entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
    settled(handle, entity, cx).await?;
    capture(handle, "canvas-dark", cx).await?;
    entity.update(cx, |this, cx| this.set_setting("mode", "light".into(), cx));
    let mut changed: serde_json::Value = serde_json::from_slice(&bytes)?;
    changed["contributes"]["skin"]["ui"]["wide"]["body"]["children"][1]["style"]["right"] =
        json!(200);
    let revised = serde_json::to_vec(&changed)?;
    let revised_package = SkinPackage::parse(&revised)?;
    std::fs::write(&draft, &revised)?;
    wait(handle, entity, cx, "canvas live geometry", |this| {
        this.appearance.skin.as_ref() == &revised_package.contributes.skin
    })
    .await?;
    click(handle, "canvas-toggle", cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(b("canvas-drawer")?.right() == px(1080.));
    capture(handle, "canvas-revised", cx).await?;
    changed["contributes"]["skin"]["ui"]["wide"]["body"]["children"][1]["onEscape"]["kind"] =
        json!("runScript");
    std::fs::write(&draft, serde_json::to_vec(&changed)?)?;
    wait(
        handle,
        entity,
        cx,
        "invalid canvas retains usable layout",
        |this| this.skin_trial.as_ref().is_some_and(|t| t.error.is_some()),
    )
    .await?;
    ensure!(b("canvas-drawer")?.right() == px(1080.));
    std::fs::write(&draft, &revised)?;
    wait(handle, entity, cx, "canvas recovery", |this| {
        this.skin_trial.as_ref().is_some_and(|t| t.error.is_none())
    })
    .await?;
    click(handle, "skin-trial-cancel", cx)?;
    polish::frames(handle, cx, 10).await?;
    ensure!(entity.read_with(cx, |this, _| this.skin_trial.is_none()
        && snapshot(this) == initial));
    completed.push("canvas-settings-theme-live-edit-and-recovery");
    Ok(())
}
