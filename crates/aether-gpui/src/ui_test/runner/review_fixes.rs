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
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .error
        .is_some())?);
    std::fs::remove_file(&file)?;
    key(handle, "cmd-z", cx)?;
    settled(handle, entity, cx).await?;
    ensure!(
        std::fs::read_to_string(&file)? == "alpha fixture\n",
        "failed restore could not be retried"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.error.is_none())?,
        "resolved conflict left a stale error banner"
    );
    completed.push("failed-restore-shows-zero-success-and-cause-and-can-retry");

    draft_test(handle, entity, completed, cx).await?;
    smb(handle, entity, root, completed, cx).await
}

async fn draft_test(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    use std::io::{Read, Write};
    // 回环夹具只返回空列表，不需要账号或外部服务。
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port().to_string();
    let server = std::thread::spawn(move || -> std::io::Result<()> {
        let (mut stream, _) = listener.accept()?;
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        let mut request = [0; 4096];
        stream.read_exact(&mut request[..8])?;
        let _ = stream.read(&mut request)?;
        let body = "<?xml version=\"1.0\"?><d:multistatus xmlns:d=\"DAV:\"/>";
        write!(
            stream,
            "HTTP/1.1 207 Multi-Status\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    });
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.show_dialog(Dialog::Remote, window, cx);
            for (key, value) in [
                ("remote-name", "Local fixture"),
                ("host", "http://127.0.0.1"),
                ("port", port.as_str()),
            ] {
                this.form[key].update(cx, |input, cx| input.set_value(value, window, cx));
            }
            cx.notify();
        })
    })?;
    polish::frames(handle, cx, 8).await?;
    click(handle, "test-remote", cx)?;
    wait(handle, entity, cx, "unsaved WebDAV draft", |this| {
        this.remote_draft.tested && !this.dialog_busy
    })
    .await?;
    server.join().expect("fixture server")?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .services
            .remote
            .connections())??
        .is_empty()
    );
    polish::capture(handle, "connection-tested-not-saved", cx)?;
    click(handle, "dialog-cancel", cx)?;
    wait(handle, entity, cx, "close tested draft", |this| {
        this.dialog.is_none() && !this.remote_draft.tested
    })
    .await?;
    completed.push("test-only-does-not-save-webdav-draft");
    Ok(())
}

pub(super) async fn smb(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "SMB initial folder", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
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
    aether_platform::smb::testing::start(vec![first.clone(), second.clone()]);
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "SMB mounted shares", |this| {
        this.dialog.is_none()
            && !this.smb_connecting
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let calls = aether_platform::smb::testing::finish();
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

    aether_platform::smb::testing::start(vec![first.clone()]);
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
        aether_platform::smb::testing::finish() == ["smb://fixture.invalid/"],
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
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.show_dialog(Dialog::Remote, window, cx))
    })?;
    polish::frames(handle, cx, 8).await?;
    ensure!(plugin_rows::present(handle, "remote-search", cx)?);
    polish::capture(handle, "saved-connections", cx)?;
    aether_platform::smb::testing::start(vec![first.clone()]);
    click(handle, ("connect-remote", 0usize), cx)?;
    wait(handle, entity, cx, "SMB history reconnect", |this| {
        this.dialog.is_none() && !this.smb_connecting
    })
    .await?;
    ensure!(aether_platform::smb::testing::finish() == ["smb://fixture.invalid/"]);
    ensure!(
        reopened
            .load_remotes::<aether_core::remote::RemoteConnection>()?
            .len()
            == 1
    );
    completed.push("saved-smb-row-connects-directly-without-duplicating-records");
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.show_dialog(Dialog::Remote, window, cx))
    })?;
    polish::frames(handle, cx, 8).await?;
    click(handle, ("edit-remote", 0usize), cx)?;
    polish::frames(handle, cx, 6).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| {
            this.input("password", cx).is_empty() && this.input("remote-name", cx) == "Fixture NAS"
        })?,
        "saved form should restore only non-secret fields"
    );
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.form["remote-name"].update(cx, |input, cx| input.set_value("Archive", window, cx));
            this.form["port"].update(cx, |input, cx| input.set_value("0", window, cx));
        })
    })?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "invalid edit", |this| {
        this.dialog_error.is_some() && !this.dialog_busy
    })
    .await?;
    ensure!(
        reopened.load_remotes::<aether_core::remote::RemoteConnection>()?[0]
            .1
            .name
            == "Fixture NAS"
    );
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.form["port"].update(cx, |input, cx| input.set_value("445", window, cx));
        })
    })?;
    aether_platform::smb::testing::start(vec![first.clone()]);
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "edited connection", |this| {
        this.dialog.is_none() && !this.smb_connecting
    })
    .await?;
    ensure!(aether_platform::smb::testing::finish() == ["smb://fixture.invalid/"]);
    let saved = reopened.load_remotes::<aether_core::remote::RemoteConnection>()?;
    ensure!(
        saved.len() == 1
            && saved[0].1.id == connection.id
            && saved[0].1.name == "Archive"
            && saved[0].1.revision > connection.revision
    );
    completed.push("invalid-edit-keeps-saved-connection-valid-edit-updates-in-place");
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.show_dialog(Dialog::Remote, window, cx))
    })?;
    for confirm in [false, true] {
        polish::frames(handle, cx, 6).await?;
        click(handle, ("remove-remote", 0usize), cx)?;
        polish::frames(handle, cx, 6).await?;
        if !confirm {
            polish::capture(handle, "remove-connection", cx)?;
        }
        click(
            handle,
            if confirm {
                "dialog-confirm"
            } else {
                "dialog-cancel"
            },
            cx,
        )?;
        wait(handle, entity, cx, "remove confirmation", |this| {
            if confirm {
                this.dialog.is_none()
            } else {
                matches!(
                    this.remote_editor,
                    crate::views::dialogs::RemoteEditor::List
                ) && this.dialog == Some(Dialog::Remote)
            }
        })
        .await?;
        ensure!(
            reopened
                .load_remotes::<aether_core::remote::RemoteConnection>()?
                .is_empty()
                == confirm
        );
        ensure!(std::fs::read(first.join("NAS 文件.txt"))? == b"fixture share bytes");
    }
    completed.push("remove-saved-connection-requires-confirmation-preserves-files");
    Ok(())
}
