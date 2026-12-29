use super::*;
use gpui_kit::test::TestWindowExt as _;

async fn released_click(handle: AnyWindowHandle, id: &str, cx: &mut AsyncApp) -> Result<()> {
    draw(handle, cx)?;
    let position = settings_controls::bounds(handle, id.to_owned())?.center();
    polish::move_pointer(handle, position, cx)?;
    handle.update(cx, |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
    })?;
    // 真实点击会在抬起前失焦并重绘，不能把两种事件放在同一次 update。
    polish::frames(handle, cx, 6).await?;
    settings_controls::drag_release(handle, position, cx)?;
    polish::frames(handle, cx, 6).await
}

fn dual_container(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<[u8; 3]> {
    let bounds = settings_controls::bounds(handle, "dual-layout")?;
    handle.update(cx, |_, window, cx| -> Result<[u8; 3]> {
        window.render_frame(cx);
        let image = window.render_to_image()?;
        let viewport = window.viewport_size();
        let x = f32::from(bounds.center().x) * image.width() as f32 / f32::from(viewport.width);
        // 根是 48 dp 命中区；在可见底色内取样，避开上缘空白和中央图标。
        let y = f32::from(bounds.center().y - crate::theme::text_size(12.)) * image.height() as f32
            / f32::from(viewport.height);
        let [r, g, b, _] = image.get_pixel(x as u32, y as u32).0;
        Ok([r, g, b])
    })?
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let mut failures = Vec::new();
    for width in [1200., 900.] {
        handle.update(cx, |_, window, _| window.resize(size(px(width), px(800.))))?;
        polish::frames(handle, cx, 6).await?;
        click(handle, "skin-search", cx)?;
        polish::frames(handle, cx, 6).await?;
        ensure!(plugin_rows::present(handle, "directory-search", cx)?);
        released_click(handle, "skin-search", cx).await?;
        if plugin_rows::present(handle, "directory-search", cx)? {
            failures.push(format!(
                "empty search reopened after mouse release at width {width}"
            ));
        }
        // 继续独立核对双栏；Esc 也恢复下一个宽度用例的初始状态。
        key(handle, "escape", cx)?;
    }
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    for mode in ["light", "dark"] {
        entity.update(cx, |this, cx| this.set_setting("mode", mode.into(), cx));
        settled(handle, entity, cx).await?;
        ensure!(!inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .is_dual())?);
        polish::move_pointer(handle, point(px(12.), px(12.)), cx)?;
        polish::frames(handle, cx, 24).await?;
        let inactive = dual_container(handle, cx)?;
        released_click(handle, "dual-layout", cx).await?;
        ensure!(inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .is_dual())?);
        capture(handle, &format!("skin-dual-{mode}"), cx).await?;
        polish::frames(handle, cx, 24).await?;
        let active = dual_container(handle, cx)?;
        if !inactive
            .iter()
            .zip(active)
            .any(|(a, b)| a.abs_diff(b) >= 32)
        {
            failures.push(format!(
                "dual pane has no visible {mode} indicator: {inactive:?} -> {active:?}"
            ));
        }
        released_click(handle, "dual-layout", cx).await?;
        ensure!(!inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .is_dual())?);
    }
    entity.update(cx, |this, cx| this.set_setting("mode", "light".into(), cx));
    settled(handle, entity, cx).await?;
    ensure!(
        failures.is_empty(),
        "Mulan controls: {}",
        failures.join("; ")
    );
    completed.push("mulan-search-pointer-release-and-dual-indicator");
    Ok(())
}
