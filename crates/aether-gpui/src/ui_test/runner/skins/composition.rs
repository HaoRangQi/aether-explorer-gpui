//! 测试数据来自已构建宿主之外，名称和 ID 不属于宿主协议。
use super::*;
use aether_core::skin_plugins::SkinPackage;

pub(super) async fn exercise(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    external: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let sample = external.join("composition.json");
    let bytes = std::fs::read(&sample)?;
    let package = SkinPackage::parse(&bytes)?;
    let draft = scene_drafts(entity, cx).join("live-draft.json");
    std::fs::write(&draft, &bytes)?;
    let snapshot = |this: &Explorer| {
        (
            this.tab().id,
            this.tab().pane().location.clone(),
            this.tab().pane().selection.selected.clone(),
            this.tab().browser().navigation.history.clone(),
            this.settings.bool("verticalTabs"),
        )
    };
    let before = entity.read_with(cx, |this, _| snapshot(this));
    let previous = current(handle, entity, cx)?;
    entity.update(cx, |this, cx| {
        this.show_preview = true;
        this.start_skin_trial(draft.clone(), cx);
    });
    wait(handle, entity, cx, "external live preview", |this| {
        this.appearance.skin.as_ref() == &package.contributes.skin
    })
    .await?;
    polish::frames(handle, cx, 22).await?;
    let bounds = |id: &'static str| settings_controls::bounds(handle, id);
    capture(handle, "external-wide", cx).await?;
    ensure!(
        bounds("dock-tabs")?.top() >= bounds("dock-status")?.bottom()
            && bounds("dock-sidebar")?.left() >= bounds("dock-files")?.right()
            && bounds("dock-preview")?.right() <= bounds("dock-files")?.left()
            && bounds("dock-toolbar")?.bottom() <= bounds("dock-files")?.top()
            && bounds("dock-files")?.size.width > px(400.),
        "Unexpected wide docks"
    );
    handle.update(cx, |_, window, _| window.resize(size(px(1000.), px(700.))))?;
    polish::frames(handle, cx, 12).await?;
    capture(handle, "external-compact", cx).await?;
    ensure!(
        bounds("dock-tabs")?.bottom() <= bounds("dock-files")?.top()
            && bounds("dock-sidebar")?.right() <= bounds("dock-files")?.left()
            && bounds("dock-preview")?.left() >= bounds("dock-files")?.right()
            && bounds("dock-files")?.size.width > px(340.),
        "Unexpected narrow docks"
    );
    completed.push("external-composition-wide-and-compact");
    handle.update(cx, |_, window, _| window.resize(size(px(1280.), px(800.))))?;
    let mut changed: serde_json::Value = serde_json::from_slice(&bytes)?;
    changed["contributes"]["skin"]["layout"]["composition"]["regions"][0] = json!({"tabs":"left"});
    std::fs::write(&draft, serde_json::to_vec(&changed)?)?;
    // 隐藏窗口只在 draw 后派生当前宽度的标签轴，先等协议变化，再验收真实几何。
    wait(handle, entity, cx, "live tab axis change", |this| {
        this.appearance
            .skin
            .layout
            .composition
            .is_some_and(|plan| plan.regions[0].edge().side())
            || this
                .skin_trial
                .as_ref()
                .is_none_or(|trial| trial.error.is_some())
    })
    .await?;
    ensure!(
        entity.read_with(cx, |this, _| this.vertical_tabs()),
        "Live layout was not applied: {:?}",
        entity.read_with(cx, |this, _| this
            .skin_trial
            .as_ref()
            .map(|t| t.error.clone()))
    );
    polish::frames(handle, cx, 12).await?;
    capture(handle, "external-revised", cx).await?;
    ensure!(bounds("dock-tabs")?.right() <= bounds("dock-preview")?.left());
    std::fs::write(&draft, b"{")?;
    wait(handle, entity, cx, "ignore incomplete package", |this| {
        this.skin_trial.as_ref().is_some_and(|t| t.error.is_some())
    })
    .await?;
    ensure!(
        current(handle, entity, cx)? == previous
            && entity.read_with(cx, |this, _| this.vertical_tabs()
                && snapshot(this) == before)
    );
    click(handle, "skin-trial-cancel", cx)?;
    polish::frames(handle, cx, 8).await?;
    ensure!(entity.read_with(cx, |this, _| this.skin_trial.is_none()
        && this.appearance.skin.as_ref() == &default_package().contributes.skin
        && snapshot(this) == before));
    completed.push("live-reload-invalid-retains-layout-and-cancel");
    entity.update(cx, |this, cx| this.start_skin_trial(sample, cx));
    wait(handle, entity, cx, "second preview", |this| {
        this.appearance.skin.as_ref() == &package.contributes.skin
    })
    .await?;
    click(handle, "skin-trial-apply", cx)?;
    settled(handle, entity, cx).await?;
    ensure!(
        current(handle, entity, cx)? == package.id
            && entity.read_with(cx, |this, _| this.skin_trial.is_none()
                && snapshot(this) == before)
    );
    capture(handle, "external-installed", cx).await?;
    entity.update(cx, |this, cx| {
        this.show_preview = false;
        cx.notify();
    });
    completed.push("external-apply-preserves-browser");
    Ok(())
}
