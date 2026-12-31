//! 信息栏须在分配的高度内滚动，而不是被工作区裁掉。
use super::*;
use settings_controls::bounds;

pub(in crate::ui_test::runner) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    toolbar_layout::resize_to(handle, 1200., 600., cx).await?;
    entity.update(cx, |this, cx| {
        this.set_setting("mode", "light".into(), cx);
        this.set_setting("showPreviewPanel", true.into(), cx);
    });
    settled(handle, entity, cx).await?;
    let folder = list_columns::check_id(handle, entity, 0, Some("destination"), cx)?;
    click(handle, folder, cx)?;
    for id in [
        "aether.default",
        "new.qingyu",
        "new.mulan",
        "new.yehang",
        "new.zhuxu",
    ] {
        entity.update(cx, |this, cx| this.change_skins(|r| r.select(id), cx));
        settled(handle, entity, cx).await?;
        ensure!(current(handle, entity, cx)? == id);
        let viewport = bounds(handle, "preview-scroll")?;
        let title = bounds(handle, "preview-name")?;
        let before = bounds(handle, "template-preview-actions")?;
        let scroll = entity.read_with(cx, |this, _| this.assets.preview_scroll.clone());
        capture(handle, &format!("inspector-{id}-top"), cx).await?;
        ensure!(
            viewport.bottom() <= px(600.)
                && before.bottom() > viewport.bottom()
                && scroll.max_offset().y > px(0.),
            "{id}: viewport={viewport:?}, actions={before:?}, max={:?}",
            scroll.max_offset()
        );
        for delta in [-2000., 2000.] {
            zoom::scroll(
                handle,
                viewport.center(),
                ScrollDelta::Pixels(point(px(0.), px(delta))),
                false,
                cx,
            )?;
            polish::frames(handle, cx, 4).await?;
            let actions = bounds(handle, "template-preview-actions")?;
            ensure!(bounds(handle, "preview-name")? == title, "{id}: name moved");
            if delta < 0. {
                ensure!(
                    actions.bottom() <= viewport.bottom() && actions.bottom() > viewport.top(),
                    "{id}: bottom actions unreachable: {actions:?}, viewport={viewport:?}"
                );
                capture(handle, &format!("inspector-{id}-bottom"), cx).await?;
            } else {
                ensure!(
                    scroll.offset().y == px(0.)
                        && bounds(handle, "template-preview-hero")?.top() >= viewport.top(),
                    "{id}: could not return to preview top"
                );
            }
        }
    }
    completed.push("inspector-wheel-reaches-last-action-and-returns-with-pinned-title");
    Ok(())
}
