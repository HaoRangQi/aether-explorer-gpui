//! 数据项必须来自同一个真实模型，不允许把样包 ID 写成渲染分支。
use super::*;
use aether_core::skin_plugins::SkinPackage;

fn field_id(
    entity: &Entity<Explorer>,
    kind: &str,
    name: &str,
    field: &str,
    cx: &AsyncApp,
) -> Result<String> {
    entity.read_with(cx, |this, _| {
        let pane = this.tab().pane();
        let entry = pane
            .entries
            .iter()
            .find(|e| e.display_name == name)
            .context("Missing template item")?;
        Ok(format!(
            "template-{kind}-{}-{}-{field}",
            pane.id,
            entry.key.0.stable_key()
        ))
    })
}

async fn events(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let root = entity
        .read_with(cx, |this, _| this.local_directory())
        .context("Template test requires a local directory")?;
    let source_bytes = std::fs::read(root.join("alpha.txt"))?;
    let conflict = root.join("destination/alpha.txt");
    std::fs::write(&conflict, "Existing destination")?;
    let before = entity.read_with(cx, |this, _| {
        (this.tabs.len(), this.tab().id, this.active_tab)
    });
    click(handle, "new-tab", cx)?;
    polish::frames(handle, cx, 18).await?;
    let added = entity.read_with(cx, |this, _| this.tab().id);
    ensure!(
        entity.read_with(cx, |this, _| this.tabs.len() == before.0 + 1
            && this.tab().id != before.1)
    );
    click(handle, ("tab", before.2), cx)?;
    polish::frames(handle, cx, 8).await?;
    ensure!(entity.read_with(cx, |this, _| this.tab().id == before.1));
    click(handle, ("close-tab", added), cx)?;
    polish::frames(handle, cx, 10).await?;
    ensure!(
        entity.read_with(cx, |this, _| (this.tabs.len(), this.tab().id)
            == (before.0, before.1))
    );
    for (index, kind) in [(0usize, "list"), (1usize, "grid")] {
        click(handle, ("view", index), cx)?;
        polish::frames(handle, cx, 14).await?;
        let source =
            settings_controls::bounds(handle, field_id(entity, kind, "alpha.txt", "name", cx)?)?
                .center();
        let target =
            settings_controls::bounds(handle, field_id(entity, kind, "destination", "name", cx)?)?
                .center();
        settings_controls::drag_start(handle, source, target, cx)?;
        ensure!(
            cx.update(|cx| cx.has_active_drag()),
            "Template item did not start a native file drag"
        );
        settings_controls::drag_release(handle, target, cx)?;
        ensure!(
            !cx.update(|cx| cx.has_active_drag()),
            "Template drop was not consumed"
        );
        wait(handle, entity, cx, "template drop conflict", |this| {
            this.dialog == Some(Dialog::Transfer) && !this.dialog_busy && this.operation_conflict
        })
        .await?;
        key(handle, "escape", cx)?;
        polish::frames(handle, cx, 8).await?;
        ensure!(
            std::fs::read(root.join("alpha.txt"))? == source_bytes
                && std::fs::read_to_string(&conflict)? == "Existing destination",
            "Template bypassed conflict confirmation"
        );
    }
    std::fs::remove_file(&conflict)?;
    completed.push("external-item-layout-and-native-events");
    Ok(())
}

pub(super) async fn exercise(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    external: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let root = entity
        .read_with(cx, |this, _| this.local_directory())
        .context("Template test requires a local folder")?;
    let media = root.join("a-preview.png");
    image::RgbaImage::from_fn(160, 100, |x, y| {
        image::Rgba([40 + x as u8, 75 + y as u8, 150, 255])
    })
    .save(&media)?;
    entity.update(cx, |this, cx| this.load_active(cx));
    wait(handle, entity, cx, "template media entry", |this| {
        this.tab().pane().loading == LoadState::Ready
            && this.tab().pane().entries.iter().any(|e| e.path == media)
    })
    .await?;
    polish::frames(handle, cx, 14).await?;
    let (tab, item) = entity.read_with(cx, |this, _| {
        let pane = this.tab().pane();
        (
            this.tab().id,
            format!(
                "{}-{}",
                pane.id,
                pane.selection
                    .selected
                    .iter()
                    .next()
                    .unwrap()
                    .0
                    .stable_key()
            ),
        )
    });
    ensure!(
        settings_controls::bounds(handle, format!("template-tab-{tab}-title"))?
            .size
            .width
            > px(0.)
            && settings_controls::bounds(handle, format!("template-list-{item}-name"))?
                .size
                .width
                > px(0.),
        "Default tab and file name must use the shared item renderer"
    );
    completed.push("default-uses-shared-item-templates");
    capture(handle, "items-default-list", cx).await?;
    click(handle, ("view", 1usize), cx)?;
    polish::frames(handle, cx, 14).await?;
    ensure!(
        settings_controls::bounds(handle, field_id(entity, "grid", "alpha.txt", "name", cx)?)?
            .size
            .width
            > px(0.)
    );
    capture(handle, "items-default-grid", cx).await?;
    click(handle, ("view", 0usize), cx)?;
    polish::frames(handle, cx, 10).await?;
    let snapshot = |this: &Explorer| {
        (
            this.tab().id,
            this.local_directory(),
            this.tab().pane().selection.selected.clone(),
        )
    };
    let initial = entity.read_with(cx, |this, _| snapshot(this));
    let original = current(handle, entity, cx)?;
    let bytes = std::fs::read(external.join("items.json"))?;
    let sample = SkinPackage::parse(&bytes)?;
    let draft = external.join("items-draft.json");
    std::fs::write(&draft, &bytes)?;
    entity.update(cx, |this, cx| this.start_skin_trial(draft.clone(), cx));
    wait(handle, entity, cx, "item templates", |this| {
        this.appearance.skin.as_ref() == &sample.contributes.skin
    })
    .await?;
    polish::frames(handle, cx, 14).await?;
    let bounds = |kind, name, field, cx: &AsyncApp| {
        settings_controls::bounds(handle, field_id(entity, kind, name, field, cx)?)
    };
    let title = settings_controls::bounds(handle, format!("template-tab-{tab}-title"))?;
    ensure!(
        settings_controls::bounds(handle, format!("template-tab-{tab}-close"))?.right()
            <= title.left()
            && title.right()
                <= settings_controls::bounds(handle, format!("template-tab-{tab}-icon"))?.left()
            && bounds("list", "alpha.txt", "name", cx)?.bottom()
                <= bounds("list", "alpha.txt", "kind", cx)?.top()
            && bounds("list", "alpha.txt", "name", cx)?.right()
                <= bounds("list", "alpha.txt", "icon", cx)?.left()
    );
    capture(handle, "items-list", cx).await?;
    click(
        handle,
        field_id(entity, "list", "alpha.txt", "name", cx)?,
        cx,
    )?;
    ensure!(
        entity.read_with(cx, |this, _| this.tab().pane().selection.focused.as_ref()
            == this.tab().pane().selection.selected.iter().next())
    );
    events(handle, entity, completed, cx).await?;
    ensure!(entity.read_with(cx, |this, _| snapshot(this) == initial));
    ensure!(
        bounds("grid", "alpha.txt", "name", cx)?.bottom()
            <= bounds("grid", "alpha.txt", "icon", cx)?.top()
            && bounds("grid", "alpha.txt", "icon", cx)?.bottom()
                <= bounds("grid", "alpha.txt", "kind", cx)?.top()
    );
    let check = list_columns::check_id(handle, entity, 0, Some("开发环境配置.json"), cx)?;
    ensure!(
        bounds("grid", "开发环境配置.json", "name", cx)?.top()
            >= settings_controls::bounds(handle, check)?.bottom(),
        "Template content overlaps the host checkbox"
    );
    ensure!(bounds("grid", "a-preview.png", "icon", cx)?.size.height >= px(24.));
    capture(handle, "items-grid", cx).await?;
    entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
    settled(handle, entity, cx).await?;
    capture(handle, "items-dark", cx).await?;
    entity.update(cx, |this, cx| this.set_setting("mode", "light".into(), cx));
    let mut changed: serde_json::Value = serde_json::from_slice(&bytes)?;
    for name in ["tab", "listName", "grid"] {
        changed["contributes"]["skin"]["templates"][name]["children"]
            .as_array_mut()
            .unwrap()
            .swap(0, 2);
    }
    let revised = serde_json::to_vec(&changed)?;
    let package = SkinPackage::parse(&revised)?;
    std::fs::write(&draft, &revised)?;
    wait(handle, entity, cx, "live item reorder", |this| {
        this.appearance.skin.as_ref() == &package.contributes.skin
    })
    .await?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        bounds("grid", "alpha.txt", "kind", cx)?.bottom()
            <= bounds("grid", "alpha.txt", "name", cx)?.top()
    );
    capture(handle, "items-revised", cx).await?;
    changed["contributes"]["skin"]["templates"]["tab"]["onClick"] = json!("runScript");
    std::fs::write(&draft, serde_json::to_vec(&changed)?)?;
    wait(handle, entity, cx, "reject item action", |this| {
        this.skin_trial.as_ref().is_some_and(|t| t.error.is_some())
    })
    .await?;
    click(handle, "skin-trial-apply", cx)?;
    ensure!(
        current(handle, entity, cx)? == original
            && entity.read_with(cx, |this, _| this.appearance.skin.as_ref()
                == &package.contributes.skin
                && snapshot(this) == initial)
    );
    click(handle, "skin-trial-cancel", cx)?;
    polish::frames(handle, cx, 10).await?;
    ensure!(entity.read_with(cx, |this, _| this.appearance.skin.as_ref()
        == &default_package().contributes.skin
        && snapshot(this) == initial));
    std::fs::write(&draft, &revised)?;
    entity.update(cx, |this, cx| this.start_skin_trial(draft.clone(), cx));
    wait(handle, entity, cx, "recover item templates", |this| {
        this.appearance.skin.as_ref() == &package.contributes.skin
    })
    .await?;
    click(handle, "skin-trial-apply", cx)?;
    settled(handle, entity, cx).await?;
    ensure!(current(handle, entity, cx)? == package.id);
    apply(handle, entity, original.as_str(), cx).await?;
    click(handle, ("view", 0usize), cx)?;
    polish::frames(handle, cx, 12).await?;
    completed.push("item-live-edit-invalid-and-cancel");
    std::fs::remove_file(&media)?;
    entity.update(cx, |this, cx| this.load_active(cx));
    wait(
        handle,
        entity,
        cx,
        "remove template media fixture",
        |this| this.tab().pane().loading == LoadState::Ready,
    )
    .await?;
    Ok(())
}
