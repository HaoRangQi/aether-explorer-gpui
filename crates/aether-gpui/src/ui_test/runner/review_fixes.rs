use super::*;
use crate::views::file_actions::FileAction;
use aether_core::{ConnectionId, Location, remote::RemoteProtocol};
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};

async fn settled(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "review file task", |this| {
        !this.dialog_busy
            && !this.undo_pending
            && !crate::views::native::active_tasks(&this.services)
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    polish::frames(handle, cx, 12).await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    click(handle, "more-actions", cx)?;
    polish::frames(handle, cx, 12).await?;
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.render_frame(cx);
        let scope = ElementId::from("file-actions");
        let rows = window.find_all_by_role(Role::MenuItem);
        let rows: Vec<_> = rows
            .iter()
            .filter(|row| row.path().contains(&scope))
            .collect();
        ensure!(!rows.is_empty(), "operation menu has no rows");
        ensure!(
            rows.iter().all(|row| row.bounds().size.height <= px(32.1)),
            "desktop menu did not shrink to 32dp rows"
        );
        Ok(())
    })??;
    polish::capture(handle, "review-compact-menu-and-path-petal", cx)?;
    completed.push("compact-operation-menu-uses-32dp-rows");

    let file = root.join("alpha.txt");
    theme_menus::activate_action(handle, FileAction::Trash, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "Trash requested confirmation"
    );
    settled(handle, entity, cx).await?;
    ensure!(!file.exists(), "Trash did not remove the selected file");
    key(handle, "cmd-z", cx)?;
    settled(handle, entity, cx).await?;
    ensure!(
        std::fs::read_to_string(&file).context("read file after menu Trash and Cmd+Z")?
            == "alpha fixture\n",
        "Trash undo did not restore original bytes"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .notice
            .current
            .as_ref()
            .is_some_and(
                |notice| notice.message == "已撤销 1" && notice.failure.is_none()
            ))?,
        "restore did not report its actual result"
    );
    completed.push("trash-needs-no-confirmation-and-cmd-z-restores-real-bytes");

    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.run_file_action(FileAction::Trash, window, cx)
        })
    })?;
    settled(handle, entity, cx).await?;
    std::fs::write(&file, "foreign occupant")?;
    key(handle, "cmd-z", cx)?;
    settled(handle, entity, cx).await?;
    ensure!(
        std::fs::read_to_string(&file)? == "foreign occupant",
        "undo overwrote an occupied original path"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.notice.current.as_ref().is_some_and(|notice| {
                notice.message == "已撤销 0"
                    && notice.failure.as_ref().is_some_and(|reason| {
                        reason.starts_with("失败 1") && reason.contains("原位置已有同名项目")
                    })
            })
        })?,
        "failed restore falsely reported success or lost its cause"
    );
    polish::capture(handle, "review-failed-undo-reason", cx)?;
    std::fs::remove_file(&file)?;
    key(handle, "cmd-z", cx)?;
    settled(handle, entity, cx).await?;
    ensure!(
        std::fs::read_to_string(&file)? == "alpha fixture\n",
        "failed restore could not be retried"
    );
    completed.push("failed-restore-shows-zero-success-and-cause-and-can-retry");

    smb(handle, entity, root, completed, cx).await
}

async fn smb(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.show_dialog(Dialog::Remote, window, cx);
            for (key, value) in [
                ("remote-name", "Fixture NAS"),
                ("host", "smb://fixture.invalid"),
                ("username", "fixture-user"),
                ("password", ""),
                ("port", ""),
                ("remote-path", ""),
            ] {
                this.form[key].update(cx, |input, cx| input.set_value(value, window, cx));
            }
        })
    })?;
    polish::frames(handle, cx, 12).await?;
    polish::capture(handle, "review-smb-connect-form", cx)?;
    // 隔离夹具只替换系统挂载，不访问任何 NAS；保存与本地浏览使用生产路径。
    let first = root.join("SMB shared folder");
    let second = root.join("SMB second share");
    std::fs::create_dir_all(&first)?;
    std::fs::create_dir_all(&second)?;
    std::fs::write(first.join("NAS 文件.txt"), "fixture share bytes")?;
    aether_platform_macos::smb::testing::start(vec![first.clone(), second.clone()]);
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "SMB mounted shares", |this| {
        this.dialog.is_none()
            && !this.smb_connecting
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let calls = aether_platform_macos::smb::testing::finish();
    ensure!(
        calls == ["smb://fixture.invalid/"],
        "SMB address was not sent to system mount: {calls:?}"
    );
    let connection = inspect(handle, entity, cx, |this, _, _| -> Result<_> {
        ensure!(
            this.local_directory().as_deref() == Some(first.as_path()),
            "SMB did not open inside the application"
        );
        ensure!(
            this.tabs
                .iter()
                .any(|tab| tab.pane().location == Location::Local(second.clone())),
            "second selected share lost"
        );
        ensure!(
            this.tab()
                .pane()
                .entries
                .iter()
                .any(|entry| entry.display_name == "NAS 文件.txt"),
            "mounted share contents not loaded"
        );
        this.remote_connections
            .iter()
            .find(|connection| connection.protocol == RemoteProtocol::Smb)
            .cloned()
            .context("SMB connection not saved")
    })??;
    ensure!(
        connection.secret_id.is_none() && connection.username == "fixture-user",
        "SMB saved unexpected credentials"
    );
    let reopened = inspect(handle, entity, cx, |this, _, _| {
        aether_core::Store::open(this.paths.data.join("aether.sqlite3"))
    })??;
    ensure!(
        reopened
            .load_remotes::<aether_core::remote::RemoteConnection>()?
            .iter()
            .any(|(_, saved)| saved.id == connection.id),
        "SMB did not survive Store reopen"
    );
    polish::capture(handle, "review-smb-mounted-in-app", cx)?;
    completed.push("smb-server-selects-multiple-shares-browses-in-app-and-saves-without-password");

    aether_platform_macos::smb::testing::start(vec![first.clone()]);
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.navigate(
                Location::Remote {
                    connection: ConnectionId(connection.id.clone()),
                    path: "/".into(),
                },
                window,
                cx,
            )
        })
    })?;
    wait(handle, entity, cx, "saved SMB reconnect", |this| {
        this.dialog.is_none() && !this.smb_connecting
    })
    .await?;
    ensure!(
        aether_platform_macos::smb::testing::finish() == ["smb://fixture.invalid/"],
        "saved SMB entry used the old remote browser"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .remote_connections
            .iter()
            .filter(|saved| saved.id == connection.id)
            .count())?
            == 1,
        "reconnect duplicated the saved connection"
    );
    completed.push("saved-smb-entry-reconnects-through-system-mount");
    Ok(())
}
