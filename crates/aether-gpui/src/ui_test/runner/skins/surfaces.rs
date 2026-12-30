//! 外部文件模板实际替换行、列头、树、多列和详情，不创建第二个文件容器。
use super::*;
use aether_core::{Location, skin_plugins::SkinPackage};

pub(super) async fn exercise(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    external: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let path = external.join("surfaces.json");
    let package = SkinPackage::parse(&std::fs::read(&path)?)?;
    let root = entity.read_with(cx, |this, _| this.local_directory().unwrap());
    let original_preview = entity.read_with(cx, |this, _| this.show_preview);
    let original_selection =
        entity.read_with(cx, |this, _| this.tab().pane().selection.selected.clone());
    entity.update(cx, |this, cx| {
        this.start_skin_trial(path, cx);
        this.show_preview = true;
        this.set_view(ViewMode::List, cx);
    });
    wait(handle, entity, cx, "file surfaces", |this| {
        this.appearance.skin.as_ref() == &package.contributes.skin
    })
    .await?;
    polish::frames(handle, cx, 20).await?;
    let pane = entity.read_with(cx, |this, _| this.tab().pane().id);
    let key = Location::Local(root.join("alpha.txt")).stable_key();
    let b = |id: &str| settings_controls::bounds(handle, id.to_owned());
    capture(handle, "surfaces-list-preview", cx).await?;
    let first = Location::Local(root.join("destination")).stable_key();
    let next = Location::Local(root.join("move-target")).stable_key();
    let pitch = b(&format!("template-frame-{pane}-{next}-columns"))?.top()
        - b(&format!("template-frame-{pane}-{first}-columns"))?.top();
    let zoom = entity.read_with(cx, |this, _| this.file_zoom_factor());
    let expected = 52. * zoom;
    ensure!(
        (pitch - px(expected)).abs() <= px(0.6)
            && (entity.read_with(cx, |this, _| this.row_pitch()) - expected).abs() < 0.01,
        "Row metrics not consumed: {pitch:?}"
    );
    ensure!((b("list-heading-0-name")?.size.height - px(48. * zoom)).abs() <= px(1.));
    ensure!(
        b(&format!("template-frame-{pane}-{key}-columns"))?.right()
            <= b(&format!("template-frame-{pane}-{key}-checkbox"))?.left()
    );
    ensure!(
        b("template-heading-0-name-sort")?.right() <= b("template-heading-0-name-title")?.left()
    );
    ensure!(b("template-preview-actions")?.bottom() <= b("template-preview-hero")?.top());
    ensure!(b("template-detail-size-title")?.bottom() <= b("template-detail-size-value")?.top());
    let target = root.join("destination");
    let tree_key = Location::Local(target.clone()).stable_key();
    click(handle, format!("tree-toggle-{pane}-{tree_key}"), cx)?;
    wait(handle, entity, cx, "template tree child", |this| {
        this.tab()
            .pane()
            .list_position(&aether_core::EntryKey(Location::Local(
                target.join("child.txt"),
            )))
            .is_some()
    })
    .await?;
    polish::frames(handle, cx, 8).await?;
    let child = Location::Local(target.join("child.txt")).stable_key();
    ensure!(
        b(&format!("template-list-{pane}-{child}-name"))?.right()
            <= b(&format!("template-list-{pane}-{child}-icon"))?.left()
    );
    capture(handle, "surfaces-tree", cx).await?;
    entity.update(cx, |this, cx| this.set_view(ViewMode::Columns, cx));
    polish::frames(handle, cx, 14).await?;
    ensure!(entity.read_with(cx, |this, _| this.row_pitch()) == 48.);
    capture(handle, "surfaces-columns", cx).await?;
    entity.update(cx, |this, cx| this.set_view(ViewMode::Grid, cx));
    polish::frames(handle, cx, 14).await?;
    ensure!(entity.read_with(cx, |this, _| this.grid_geometry()) == (176., 208.));
    capture(handle, "surfaces-grid", cx).await?;
    completed.push("file-surfaces-row-heading-tree-columns-grid-preview");
    entity.update(cx, |this, cx| {
        this.tab_mut().browser_mut().query = "no-match-in-surface-fixture".into();
        this.reproject(cx);
    });
    polish::frames(handle, cx, 12).await?;
    ensure!(b("template-state-0-title").is_ok());
    capture(handle, "surfaces-empty", cx).await?;
    // 用确定的异步状态快照验收模板，再让真实读取入口恢复文件。
    entity.update(cx, |this, cx| {
        this.tab_mut().pane_mut().loading = LoadState::Loading;
        cx.notify();
    });
    polish::frames(handle, cx, 8).await?;
    ensure!(b("template-state-0-icon").is_ok());
    capture(handle, "surfaces-loading", cx).await?;
    entity.update(cx, |this, cx| {
        this.tab_mut().pane_mut().loading = LoadState::Failed("Surface fixture read failed".into());
        cx.notify();
    });
    polish::frames(handle, cx, 8).await?;
    ensure!(b("template-state-0-detail").is_ok());
    capture(handle, "surfaces-error", cx).await?;
    click(handle, ("retry-directory", 0usize), cx)?;
    wait(
        handle,
        entity,
        cx,
        "surface retry uses real loader",
        |this| this.tab().pane().loading == LoadState::Ready,
    )
    .await?;
    entity.update(cx, |this, cx| {
        this.tab_mut().browser_mut().query.clear();
        this.reproject(cx);
        this.show_preview = original_preview;
        this.set_view(ViewMode::List, cx);
    });
    wait(handle, entity, cx, "restore surface query", |this| {
        this.tab().pane().projected.indices.len() > 1
    })
    .await?;
    if entity.read_with(cx, |this, _| {
        this.tab().pane().selection.selected != original_selection
    }) {
        click(
            handle,
            list_columns::check_id(handle, entity, 0, Some("alpha.txt"), cx)?,
            cx,
        )?;
    }
    click(handle, "skin-trial-cancel", cx)?;
    polish::frames(handle, cx, 12).await?;
    completed.push("file-surfaces-empty-loading-error-retry-and-cancel");
    Ok(())
}
