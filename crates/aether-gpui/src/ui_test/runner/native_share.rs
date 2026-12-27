use super::*;
use crate::views::file_actions::FileAction;
use aether_platform::share::testing as share;

fn toolbar_button(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<()> {
    use aether_platform::window_drag::{self as native, testing::PointerPhase};
    draw(handle, cx)?;
    let bounds = super::super::BOUNDS
        .with(|all| {
            all.borrow()
                .get(&(handle.window_id(), ElementId::from("share-files")))
                .copied()
        })
        .context("share button not rendered")?;
    handle.update(cx, |_, window, _| -> Result<()> {
        let view = crate::views::tabs::ns_view(window).context("missing native view")?;
        let origin = unsafe { native::view_geometry(view) }?.content;
        let point = native::ScreenPoint {
            x: origin.x + f32::from(bounds.center().x),
            y: origin.y + f32::from(bounds.center().y),
        };
        unsafe {
            native::testing::post_pointer(view, point, PointerPhase::Down)?;
            native::testing::post_pointer(view, point, PointerPhase::Up)?;
        }
        Ok(())
    })??;
    Ok(())
}

async fn check_picker(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    expected: &[PathBuf],
    cx: &mut AsyncApp,
) -> Result<()> {
    let mut observed = None;
    for _ in 0..200 {
        let (open, mut paths, services) = share::snapshot();
        if open && !paths.is_empty() && !services.is_empty() {
            paths.sort();
            ensure!(
                paths == expected,
                "the system received the wrong file URLs: {paths:?}"
            );
            observed = Some(services);
            break;
        }
        cx.background_executor()
            .timer(Duration::from_millis(25))
            .await;
    }
    let services =
        observed.context("the system share picker did not offer services for the selected URLs")?;
    // 与真实菜单一样，窗口状态轮询必须能在系统界面打开时继续运行。
    cx.background_executor()
        .timer(Duration::from_millis(400))
        .await;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.share_pending)?,
        "the picker lost its owner"
    );
    if let Some(directory) = std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR") {
        let directory = PathBuf::from(directory);
        std::fs::create_dir_all(&directory)?;
        std::fs::write(
            directory.join("system-share-services.json"),
            serde_json::to_vec_pretty(&json!({
                "paths": expected, "services": services,
                "source": "NSSharingServicePickerDelegate proposed services for actual NSURL items",
            }))?,
        )?;
    }
    ensure!(
        share::delegate_attached(),
        "system share picker released its delegate before dismissal"
    );
    // 外部原生驱动按 Escape 取消；由产品回调判定关闭，不直接操纵 picker 状态。
    let deadline = Instant::now() + Duration::from_secs(60);
    while inspect(handle, entity, cx, |this, _, _| this.share_pending)? {
        ensure!(
            Instant::now() < deadline,
            "external share dismissal timed out"
        );
        cx.background_executor()
            .timer(Duration::from_millis(40))
            .await;
    }
    wait(handle, entity, cx, "share dismissal", |this| {
        !this.share_pending
    })
    .await?;
    handle.update(cx, |_, window, cx| {
        cx.activate(true);
        window.activate_window();
    })?;
    ensure!(
        !share::snapshot().0,
        "share picker remained after dismissal"
    );
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    ensure!(
        std::env::var("AETHER_UI_SHARE_EXTERNAL").as_deref() == Ok("1"),
        "native-share requires AETHER_UI_SHARE_EXTERNAL=1 and an external native driver to cancel each of the three system pickers"
    );
    wait(handle, entity, cx, "share fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    ensure!(
        !inspect(handle, entity, cx, |this, _, _| this
            .file_action_enabled(FileAction::Share))?,
        "Share was enabled for an empty selection"
    );
    toolbar_layout::show_all(handle, entity, cx).await?;
    completed.push("empty selection disables Share");
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    row(
        handle,
        entity,
        "beta.txt",
        Modifiers {
            platform: true,
            ..Modifiers::default()
        },
        1,
        cx,
    )?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().len())? == 2,
        "share fixture did not select both files"
    );
    let mut expected = inspect(handle, entity, cx, |this, _, _| {
        this.selected()
            .into_iter()
            .map(|entry| entry.path)
            .collect::<Vec<_>>()
    })?;
    expected.sort();
    toolbar_button(handle, cx)?;
    check_picker(handle, entity, &expected, cx).await?;
    completed.push("toolbar presents the system services for both exact file URLs and stays live");
    toolbar_button(handle, cx)?;
    check_picker(handle, entity, &expected, cx).await?;
    completed
        .push("cancelling and reopening preserves both files and releases the previous picker");
    native_menus::interact(handle, Some(FileAction::Share as i64), cx, |cx| {
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| this.native_context_menu(window, cx));
        })?;
        Ok(())
    })
    .await?;
    check_picker(handle, entity, &expected, cx).await?;
    completed.push("native file menu uses the same system picker and frozen selection");
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.selected().len())? == 2,
        "sharing changed the selection"
    );
    Ok(())
}
