use super::{
    plugin_rows::present,
    polish::{capture, frames},
    settings_controls::bounds,
    *,
};
use crate::views::dialogs::RemoteEditor;
use aether_core::{
    Location,
    remote::{RemoteConnection, RemoteProtocol::*},
    secrets::SecretChange,
};
use std::io::{Read, Write};

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "remote fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    handle.update(cx, |_, window, cx| {
        window.resize(size(px(900.), px(600.)));
        entity.update(cx, |this, cx| {
            this.dismiss_notice(cx);
            this.set_setting("mode", json!("light"), cx);
            this.show_dialog(Dialog::Remote, window, cx);
        });
    })?;
    frames(handle, cx, 12).await?;
    ensure!(present(handle, "remote-host", cx)? && !present(handle, "remote-search", cx)?);
    capture(handle, "server-form", cx)?;
    let group = bounds(handle, "remote-protocol")?;
    pointer(
        handle,
        point(group.left() + group.size.width * 0.25, group.center().y),
        Modifiers::default(),
        1,
        cx,
    )?;
    frames(handle, cx, 6).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this.remote_protocol(cx)
            == Smb)?
            && !present(handle, "test-remote", cx)?,
        "SMB selector"
    );
    click(handle, "remote-host", cx)?;
    text(handle, "https://files.local:8443/shared", cx)?;
    frames(handle, cx, 6).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this.remote_protocol(cx)
            == WebDavHttps)?
            && present(handle, "test-remote", cx)?,
        "recognize pasted WebDAV address"
    );
    capture(handle, "server-paste", cx)?;
    ensure!(
        !present(handle, "remote-port", cx)?
            && bounds(handle, "remote-host")?.bottom() < group.top()
    );
    click(handle, "remote-advanced", cx)?;
    frames(handle, cx, 4).await?;
    ensure!(present(handle, "remote-port", cx)?);
    capture(handle, "server-advanced", cx)?;
    click(handle, "remote-advanced", cx)?;
    frames(handle, cx, 4).await?;
    ensure!(inspect(handle, entity, cx, |this, _, cx| this
        .input("host", cx)
        == "https://files.local:8443/shared")?);
    click(handle, "dialog-cancel", cx)?;
    completed.push("first-open-protocol-picker-and-pasted-scheme-at-900x600");

    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let mut web = RemoteConnection::new("团队资料", WebDavHttp, "127.0.0.1");
    web.port = listener.local_addr()?.port();
    web.base_path = "/team".into();
    let service = entity.read_with(cx, |this, _| this.services.remote.clone());
    let web = service.save(web, SecretChange::Keep)?;
    for (name, protocol, host, username, path) in [
        ("资料交换", Ftp, "files.example.org", "guest", "/incoming"),
        (
            "设计归档与年度交付物备份（只读）",
            WebDavHttps,
            "files.example.org",
            "mei",
            "/archive/2026/shared",
        ),
        ("工作室", Sftp, "lab.example.org", "lin", "/projects"),
        ("工作室", Smb, "studio.local", "mei", "/视频素材"),
    ] {
        cx.background_executor()
            .timer(Duration::from_millis(8))
            .await;
        let mut config = RemoteConnection::new(name, protocol, host);
        config.username = username.into();
        config.base_path = path.into();
        service.save(config, SecretChange::Keep)?;
    }
    entity.update(cx, |this, cx| this.bootstrap_connections(cx));
    wait(handle, entity, cx, "load connection history", |this| {
        this.remote_connections.len() == 5
    })
    .await?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.show_dialog(Dialog::Remote, window, cx))
    })?;
    frames(handle, cx, 12).await?;
    ensure!(entity.read_with(cx, |this, _| this.remote_connections[0].protocol == Smb));
    capture(handle, "servers-light", cx)?;
    let search = bounds(handle, "remote-search")?;
    ensure!(
        entity.read_with(cx, |this, _| this
            .assets
            .remote_history_scroll
            .max_offset()
            .y
            > px(0.)),
        "long histories must scroll independently"
    );
    text(handle, "工作室", cx)?;
    key(handle, "enter", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, cx| this
            .input("remote-search", cx)
            == "工作室"
            && matches!(this.remote_editor, RemoteEditor::List)
            && this.dialog == Some(Dialog::Remote))?,
        "ambiguous query should stay on list"
    );
    text(handle, " missing", cx)?;
    ensure!(present(handle, "remote-no-matches", cx)?);
    ensure!(
        bounds(handle, "remote-search")? == search,
        "empty results moved the search field"
    );
    click(handle, "remote-search-clear", cx)?;
    frames(handle, cx, 6).await?;
    ensure!(!present(handle, "remote-no-matches", cx)?);
    text(handle, "lin sftp", cx)?;
    frames(handle, cx, 6).await?;
    click(handle, ("edit-remote", 0usize), cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, cx| this
        .input("host", cx)
        == "lab.example.org"
        && this.input("password", cx).is_empty())?);
    click(handle, "dialog-cancel", cx)?;
    frames(handle, cx, 6).await?;
    ensure!(inspect(handle, entity, cx, |this, _, cx| this
        .input("remote-search", cx)
        == "lin sftp")?);
    click(handle, "dialog-confirm", cx)?;
    frames(handle, cx, 6).await?;
    ensure!(inspect(handle, entity, cx, |this, _, cx| this
        .input("host", cx)
        .is_empty()
        && matches!(this.remote_editor, RemoteEditor::New))?);
    click(handle, "dialog-cancel", cx)?;
    frames(handle, cx, 6).await?;
    click(handle, "remote-search-clear", cx)?;
    completed.push("ambiguous-search-empty-clear-filtered-edit-and-back-preserve-query");
    entity.update(cx, |this, cx| this.set_setting("mode", json!("dark"), cx));
    frames(handle, cx, 12).await?;
    capture(handle, "servers-dark", cx)?;
    text(handle, "webdav team", cx)?;
    frames(handle, cx, 6).await?;
    capture(handle, "servers-filtered", cx)?;
    ensure!(
        bounds(handle, "remote-search")? == search,
        "filtering moved the search field"
    );
    // 只对回环地址派发请求，不依赖可用的外部服务。
    let server = std::thread::spawn(move || -> std::io::Result<bool> {
        let (mut stream, _) = listener.accept()?;
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        let mut request = [0; 4096];
        let n = stream.read(&mut request)?;
        let body = "<?xml version=\"1.0\"?><d:multistatus xmlns:d=\"DAV:\"/>";
        write!(
            stream,
            "HTTP/1.1 207 Multi-Status\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )?;
        Ok(request[..n].starts_with(b"PROPFIND /team/ "))
    });
    key(handle, "enter", cx)?;
    wait(handle,entity,cx,"WebDAV history Enter",|this| {
        this.dialog.is_none() && this.tab().pane().loading==LoadState::Ready
            && matches!(&this.tab().pane().location, Location::Remote{connection,path} if connection.0==web.id && path=="/team")
            && this.remote_connections.first().is_some_and(|c|c.id==web.id)
    }).await?;
    ensure!(server.join().expect("loopback WebDAV")?);
    let rows = service.connections()?;
    ensure!(
        rows.len() == 5
            && rows
                .iter()
                .max_by_key(|row| row.activity_at_ms)
                .is_some_and(|row| row.id == web.id && row.revision == web.revision)
    );
    completed
        .push("unique-match-enter-opens-webdav-path-and-persists-order-without-editing-config");
    Ok(())
}
