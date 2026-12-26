use super::*;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

pub(super) struct Server {
    pub(super) address: String,
    stop: Arc<AtomicBool>,
    pub(super) reply: Arc<Mutex<String>>,
    pub(super) requests: Arc<Mutex<Vec<serde_json::Value>>>,
    pub(super) image: Arc<Mutex<Vec<u8>>>,
    image_type: Arc<Mutex<String>>,
}
impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
impl Server {
    pub(super) fn start() -> Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        listener.set_nonblocking(true)?;
        let server = Self {
            address: format!("http://{}", listener.local_addr()?),
            stop: Arc::default(),
            reply: Arc::default(),
            requests: Arc::default(),
            image: Arc::default(),
            image_type: Arc::new(Mutex::new("image/png".into())),
        };
        let stop = server.stop.clone();
        let reply = server.reply.clone();
        let requests = server.requests.clone();
        let image = server.image.clone();
        let image_type = server.image_type.clone();
        std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                let Ok((mut stream, _)) = listener.accept() else {
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                };
                let _ = stream.set_nonblocking(false);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
                let mut bytes = Vec::new();
                let mut buffer = [0; 8192];
                while let Ok(n) = stream.read(&mut buffer) {
                    if n == 0 {
                        break;
                    }
                    bytes.extend_from_slice(&buffer[..n]);
                    if let Some(index) = bytes.windows(4).position(|x| x == b"\r\n\r\n") {
                        let header = String::from_utf8_lossy(&bytes[..index]);
                        let length = header
                            .lines()
                            .find_map(|line| {
                                line.to_lowercase()
                                    .strip_prefix("content-length:")
                                    .and_then(|n| n.trim().parse::<usize>().ok())
                            })
                            .unwrap_or(0);
                        if bytes.len() >= index + 4 + length {
                            if let Ok(request) =
                                serde_json::from_slice(&bytes[index + 4..index + 4 + length])
                            {
                                requests.lock().unwrap().push(request);
                            }
                            break;
                        }
                    }
                }
                if bytes.starts_with(b"GET ") {
                    let body = image.lock().unwrap().clone();
                    let _ = write!(
                        stream,
                        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        image_type.lock().unwrap(),
                        body.len()
                    );
                    let _ = stream.write_all(&body);
                } else {
                    let body =
                        json!({"message":{"content":reply.lock().unwrap().clone()}}).to_string();
                    let _ = write!(
                        stream,
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                }
            }
        });
        Ok(server)
    }
    fn changes(&self, changes: serde_json::Value) {
        *self.reply.lock().unwrap() =
            json!({"schemaVersion":1,"summary":"深色与舒适阅读","changes":changes}).to_string();
    }
}

async fn generate(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "ai-instruction", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "改成深色并加粗", cx)?;
    polish::frames(handle, cx, 3).await?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "AI settings preview", |this| {
        !this.dialog_busy && this.ai_has_plan()
    })
    .await
}

fn active_scope(handle: AnyWindowHandle, active: &str, cx: &mut AsyncApp) -> Result<()> {
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.render_frame(cx);
        let buttons = window.find_all_by_role(Role::Button);
        for (id, name) in [
            ("ai-scope-files", "智能整理"),
            ("ai-scope-find", "智能查找"),
            ("ai-scope-settings", "软件操作"),
            ("ai-settings-history", "设置记录"),
        ] {
            if let Some(button) = buttons
                .iter()
                .find(|button| button.path().contains(&ElementId::from(id)))
            {
                ensure!(
                    button.label() == Some(crate::i18n::tr(name).as_str())
                        && button.selected() == Some(id == active),
                    "{id}: wrong label or selection for {active}: {button:?}"
                );
            } else {
                ensure!(
                    id == "ai-settings-history" && active == "ai-scope-files",
                    "missing AI tab {id}"
                );
            }
        }
        Ok(())
    })?
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, ("place", 0usize), cx)?;
    polish::frames(handle, cx, 6).await?;
    click(handle, "toolbar-ai-assistant", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog
            == Some(Dialog::AI))?,
        "AI app settings cannot be opened from empty Favorites"
    );
    click(handle, "ai-scope-settings", cx)?;
    active_scope(handle, "ai-scope-settings", cx)?;
    click(handle, "ai-settings-history", cx)?;
    active_scope(handle, "ai-settings-history", cx)?;
    click(handle, "ai-scope-files", cx)?;
    active_scope(handle, "ai-scope-files", cx)?;
    click(handle, "ai-scope-settings", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.ai_settings.scope
            == crate::views::ai_settings::Scope::Software)?,
        "AI settings scope requires file selection"
    );
    click(handle, "dialog-cancel", cx)?;
    completed.push("ai-settings-entry-is-available-without-files-or-a-local-directory");
    go(handle, entity, root, cx).await?;
    let server = Server::start()?;
    let (store, ai) = inspect(handle, entity, cx, |this, _, _| {
        (this.services.store.clone(), this.services.ai.clone())
    })?;
    let mut provider = aether_core::ai::ProviderConfig::new(
        "Local fixture",
        aether_core::ai::ProviderKind::Ollama,
    );
    provider.base_url = server.address.clone();
    let provider = ai.save_provider(provider, aether_core::secrets::SecretChange::Keep)?;
    let mut settings = store.load_settings()?;
    settings.set("aiActiveProvider", json!(provider.id))?;
    let initial = store.save_settings(&settings, settings.revision)?;
    entity.update(cx, |this, _| this.settings = initial);
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.show_dialog(Dialog::AI, window, cx))
    })?;
    draw(handle, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.ai_settings.scope
            == crate::views::ai_settings::Scope::Organize
            && !this.ai_file_sources().is_empty())?,
        "AI did not default to current directory files"
    );
    click(handle, "ai-scope-settings", cx)?;
    // 测试通过服务直接添加了提供商，等软件操作页异步加载这个新选择。
    wait(handle, entity, cx, "selected settings provider", |this| {
        this.organize_provider().is_some()
    })
    .await?;
    // 模拟另一窗口换掉相同 ID 的提供商地址，两个端点都不应收到请求。
    let other_server = Server::start()?;
    click(handle, "ai-instruction", cx)?;
    text(handle, "调整字号", cx)?;
    polish::frames(handle, cx, 3).await?;
    let mut replacement = provider.clone();
    replacement.base_url = other_server.address.clone();
    let mut replacement =
        ai.save_provider(replacement, aether_core::secrets::SecretChange::Keep)?;
    click(handle, "dialog-confirm", cx)?;
    wait(
        handle,
        entity,
        cx,
        "stale appearance provider rejected",
        |this| {
            !this.dialog_busy
                && this.dialog_error.as_deref()
                    == Some(
                        crate::i18n::tr("AI 提供商已变更，请重新打开智能操作并核对模型。").as_str(),
                    )
        },
    )
    .await?;
    ensure!(
        server.requests.lock().unwrap().is_empty()
            && other_server.requests.lock().unwrap().is_empty()
    );
    completed.push("changed-provider-endpoint-blocks-appearance-request-before-sending");
    replacement.base_url = server.address.clone();
    let restored = ai.save_provider(replacement, aether_core::secrets::SecretChange::Keep)?;
    let original = store.load_settings()?;
    entity.update(cx, |this, _| this.settings = original.clone());
    click(handle, "dialog-cancel", cx)?;
    click(handle, "toolbar-ai-assistant", cx)?;
    click(handle, "ai-scope-settings", cx)?;
    wait(handle, entity, cx, "refreshed provider", |this| {
        this.organize_provider() == Some(&restored)
    })
    .await?;
    server.changes(json!([{"key":"mode","value":"dark"},{"key":"fontWeight","value":600}]));
    generate(handle, entity, cx).await?;
    ensure!(
        store.load_settings()?.revision == original.revision
            && store.settings_changes(100)?.is_empty(),
        "preview wrote preferences"
    );
    polish::capture(handle, "ai-settings-preview-light", cx)?;
    let sample = theme_menus::bounds(handle, "smart-appearance-sample")?.center();
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.draw(cx).clear(cx);
        let image = window.render_to_image()?;
        let scale = image.width() as f32 / f32::from(window.viewport_size().width);
        let pixel = image.get_pixel(
            (f32::from(sample.x) * scale).round() as u32,
            (f32::from(sample.y) * scale).round() as u32,
        );
        ensure!(
            pixel.0[..3].iter().all(|channel| *channel < 128),
            "dark preview retained the light panel: {pixel:?}"
        );
        Ok(())
    })??;
    completed.push("proposed-dark-palette-is-visible-in-the-sample-before-confirmation");
    let request = server.requests.lock().unwrap()[0].clone();
    let payload: serde_json::Value =
        serde_json::from_str(request["messages"][1]["content"].as_str().unwrap())?;
    ensure!(
        payload["current"].as_object().unwrap().len() == 4 && payload.get("approved").is_none(),
        "software request included file/provider data"
    );
    click(handle, "ai-instruction", cx)?;
    text(handle, "追加", cx)?;
    polish::frames(handle, cx, 3).await?;
    ensure!(
        !inspect(handle, entity, cx, |this, _, _| this.ai_has_plan())?,
        "editing instruction kept the old confirmation"
    );
    generate(handle, entity, cx).await?;
    click(handle, "ai-scope-files", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this.ai_has_plan()
            || this.ai_plan.as_ref().is_some_and(|p| p.is_local()))?,
        "scope switch kept previous plan"
    );
    click(handle, "ai-scope-settings", cx)?;
    generate(handle, entity, cx).await?;
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        store.load_settings()?.revision == original.revision,
        "cancel wrote settings"
    );
    completed.push(
        "real-provider-request-is-scoped-and-preview-input-change-scope-change-cancel-do-not-write",
    );

    let (services, paths) = inspect(handle, entity, cx, |this, _, _| {
        (this.services.clone(), this.paths.clone())
    })?;
    let (second, other) = cx.update(|cx| {
        crate::app::create_window(
            services,
            paths,
            aether_core::Location::Local(root.to_owned()),
            None,
            false,
            cx,
        )
    })?;
    wait(second, &other, cx, "second window settings", |this| {
        this.settings.revision == original.revision
    })
    .await?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.show_dialog(Dialog::AI, window, cx))
    })?;
    draw(handle, cx)?;
    click(handle, "ai-scope-settings", cx)?;
    generate(handle, entity, cx).await?;
    other.update(cx, |this, _| {
        this.ai_settings.drafts.insert("fontSize");
    });
    click(handle, "dialog-confirm", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog_error.is_some()
            && this.ai_has_plan())?
            && store.settings_changes(100)?.is_empty(),
        "AI did not respect another window's settings draft"
    );
    other.update(cx, |this, _| {
        this.ai_settings.drafts.remove("fontSize");
    });
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "committed settings", |this| {
        !this.dialog_busy && this.ai_settings.history && this.ai_settings.records.len() == 1
    })
    .await?;
    wait(second, &other, cx, "settings broadcast", |this| {
        this.settings.string("mode") == "dark" && this.settings.number("fontWeight") == 600.
    })
    .await?;
    ensure!(
        store.settings_changes(100)?.len() == 1,
        "confirmation did not record exactly once"
    );
    polish::frames(handle, cx, 12).await?;
    active_scope(handle, "ai-settings-history", cx)?;
    polish::capture(handle, "ai-settings-history-dark", cx)?;
    let backup = root.join("settings-before.json");
    click(handle, ("ai-settings-backup", 0usize), cx)?;
    polish::frames(handle, cx, 15).await?;
    ensure!(
        aether_platform::dialogs::testing::is_open(),
        "settings backup picker did not open"
    );
    aether_platform::dialogs::testing::cancel();
    polish::frames(handle, cx, 8).await?;
    ensure!(!backup.exists(), "cancel created a backup file");
    aether_platform::dialogs::testing::save_to_on_next_open(backup.clone());
    click(handle, ("ai-settings-backup", 0usize), cx)?;
    wait(handle, entity, cx, "settings backup exported", |_| {
        backup.is_file()
    })
    .await?;
    let exported: serde_json::Value = serde_json::from_slice(&std::fs::read(&backup)?)?;
    ensure!(
        exported["settings"]["mode"] == original.string("mode")
            && exported["settings"]["fontWeight"] == original.values["fontWeight"],
        "exported backup did not contain the previous settings"
    );
    completed.push(
        "confirmed-settings-history-native-backup-export-and-theme-font-broadcast-reach-two-native-windows",
    );

    other.update(cx, |this, cx| this.set_setting("fontSize", json!(18), cx));
    settings_controls::saved(second, &other, cx).await?;
    click(handle, ("ai-settings-undo", 0usize), cx)?;
    wait(handle, entity, cx, "undo preview", |this| {
        !this.dialog_busy && this.ai_has_plan()
    })
    .await?;
    let mut changed = store.load_settings()?;
    changed.set("fontSize", json!(17))?;
    store.save_settings(&changed, changed.revision)?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "stale plan conflict", |this| {
        !this.dialog_busy && this.dialog_error.is_some()
    })
    .await?;
    ensure!(
        store.load_settings()?.string("mode") == "dark" && store.settings_changes(100)?.len() == 1,
        "stale confirmation overwrote current settings"
    );
    click(handle, "ai-settings-history", cx)?;
    wait(handle, entity, cx, "history refreshed", |this| {
        !this.ai_settings.records.is_empty()
    })
    .await?;
    click(handle, ("ai-settings-undo", 0usize), cx)?;
    wait(handle, entity, cx, "current undo preview", |this| {
        !this.dialog_busy && this.ai_has_plan()
    })
    .await?;
    ensure!(entity.read_with(cx, |this, _| !this.uses_ai_instruction()
        && this.organize_submit_label() == crate::i18n::tr("确认撤回")));
    polish::frames(handle, cx, 4).await?;
    polish::capture(handle, "settings-undo-preview", cx)?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "undo committed", |this| {
        !this.dialog_busy && this.ai_settings.records.len() == 2
    })
    .await?;
    ensure!(
        store.load_settings()?.string("mode") == original.string("mode")
            && store.load_settings()?.number("fontSize") == 17.,
        "undo lost unrelated settings"
    );
    ensure!(
        store.settings_change_backup(&store.settings_changes(100)?[1].id)?["settings"]["mode"]
            == original.string("mode"),
        "backup did not capture before state"
    );
    completed.push("stale-preview-conflicts-and-confirmed-field-undo-preserves-later-font-size");
    second.update(cx, |_, window, _| window.remove_window())?;
    history_layout(handle, entity, completed, cx).await?;
    click(handle, "dialog-cancel", cx)?;
    wallpaper(handle, entity, &server, &store, root, completed, cx).await?;
    Ok(())
}

async fn history_layout(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for (mode, width, height) in [("light", 1200., 800.), ("dark", 900., 600.)] {
        entity.update(cx, |this, cx| this.set_setting("mode", json!(mode), cx));
        settings_controls::saved(handle, entity, cx).await?;
        handle.update(cx, |_, window, _| {
            window.resize(size(px(width), px(height)))
        })?;
        polish::frames(handle, cx, 18).await?;
        active_scope(handle, "ai-settings-history", cx)?;
        let first = theme_menus::bounds(handle, ("ai-settings-record", 0usize))?;
        let second = theme_menus::bounds(handle, ("ai-settings-record", 1usize))?;
        let changes = theme_menus::bounds(handle, ("ai-settings-changes", 0usize))?;
        let actions = theme_menus::bounds(handle, ("ai-settings-actions", 0usize))?;
        ensure!(
            second.top() - first.bottom() >= px(15.),
            "history records overlap or lack separation: {first:?}, {second:?}"
        );
        ensure!(
            changes.bottom() + px(8.) <= actions.top()
                && actions.bottom() <= first.bottom() - px(14.),
            "history actions overlap content or escape their record: {changes:?}, {actions:?}, {first:?}"
        );
        ensure!(
            first.left() >= px(0.) && first.right() <= px(width),
            "history record clips at {width}×{height}"
        );
        polish::capture(handle, &format!("ai-history-records-{mode}-{width:.0}"), cx)?;
        zoom::scroll(
            handle,
            point(first.center().x, actions.center().y),
            ScrollDelta::Pixels(point(px(0.), px(-300.))),
            false,
            cx,
        )?;
        polish::frames(handle, cx, 10).await?;
        polish::capture(handle, &format!("ai-history-records-scrolled-{mode}"), cx)?;
    }
    click(handle, "ai-scope-settings", cx)?;
    active_scope(handle, "ai-scope-settings", cx)?;
    click(handle, "ai-settings-history", cx)?;
    active_scope(handle, "ai-settings-history", cx)?;
    click(handle, "ai-scope-files", cx)?;
    active_scope(handle, "ai-scope-files", cx)?;
    entity.update(cx, |this, cx| this.set_setting("mode", json!("light"), cx));
    settings_controls::saved(handle, entity, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    polish::frames(handle, cx, 10).await?;
    completed.push("multiple-settings-records-have-separated-changes-actions-and-one-active-tab-in-light-dark-wide-narrow-layouts");
    Ok(())
}

async fn wallpaper(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    server: &Server,
    store: &aether_core::Store,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let source = root.join("wallpaper-original.png");
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.draw(cx).clear(cx);
        window.render_to_image()?.save(&source)?;
        Ok(())
    })??;
    *server.image.lock().unwrap() = std::fs::read(&source)?;
    let url = format!(
        "{}/wallpaper.png?name=mountains-in-the-morning-with-soft-light-and-a-long-wallpaper-link",
        server.address
    );
    server.changes(json!([{"key":"wallpaperUrl","value":url}]));
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.show_dialog(Dialog::AI, window, cx))
    })?;
    draw(handle, cx)?;
    click(handle, "ai-scope-settings", cx)?;
    *server.image_type.lock().unwrap() = "text/html".into();
    click(handle, "ai-instruction", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "使用壁纸链接", cx)?;
    polish::frames(handle, cx, 3).await?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "wallpaper validation failure", |this| {
        !this.dialog_busy && this.dialog_error.is_some()
    })
    .await?;
    ensure!(
        store.load_settings()?.string("wallpaperUrl").is_empty()
            && store.settings_changes(100)?.len() == 2,
        "invalid wallpaper changed settings"
    );
    *server.image_type.lock().unwrap() = "image/png".into();
    server.changes(json!([
        {"key":"mode","value":"dark"},
        {"key":"fontSize","value":18},
        {"key":"fontWeight","value":500},
        {"key":"wallpaperUrl","value":url}
    ]));
    generate(handle, entity, cx).await?;
    polish::frames(handle, cx, 30).await?;
    polish::capture(handle, "ai-settings-wallpaper-preview", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    polish::frames(handle, cx, 15).await?;
    let confirm = theme_menus::bounds(handle, "dialog-confirm")?;
    let preview = theme_menus::bounds(handle, "ai-settings-preview")?;
    ensure!(
        confirm.top() >= px(0.)
            && confirm.bottom() <= px(600.)
            && preview.left() >= px(0.)
            && preview.right() <= px(900.),
        "AI settings preview clips at 900×600: {preview:?} / {confirm:?}"
    );
    polish::capture(handle, "ai-settings-four-fields-900", cx)?;
    for _ in 0..5 {
        zoom::scroll(
            handle,
            point(px(450.), px(420.)),
            ScrollDelta::Pixels(point(px(0.), px(-240.))),
            false,
            cx,
        )?;
        polish::frames(handle, cx, 3).await?;
    }
    let image = theme_menus::bounds(handle, "ai-settings-wallpaper-image")?;
    ensure!(
        image.size.height >= px(80.) && image.top() >= px(80.) && image.bottom() < confirm.top(),
        "wallpaper cannot be reviewed by scrolling at 900×600: {image:?} / {confirm:?}"
    );
    polish::capture(handle, "ai-settings-four-fields-scrolled-900", cx)?;
    let assets = inspect(handle, entity, cx, |this, _, _| {
        this.paths.data.join("settings-wallpapers")
    })?;
    ensure!(
        std::fs::read_dir(&assets)?.count() == 1,
        "wallpaper was not staged"
    );
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        std::fs::read_dir(&assets)?.count() == 0
            && store.load_settings()?.string("wallpaperUrl").is_empty(),
        "cancel retained staging or changed wallpaper"
    );
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    polish::frames(handle, cx, 10).await?;
    server.changes(json!([{"key":"wallpaperUrl","value":url}]));
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.show_dialog(Dialog::AI, window, cx))
    })?;
    draw(handle, cx)?;
    click(handle, "ai-scope-settings", cx)?;
    generate(handle, entity, cx).await?;
    polish::frames(handle, cx, 30).await?;
    polish::capture(handle, "ai-settings-wallpaper-image", cx)?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "wallpaper committed", |this| {
        !this.dialog_busy
            && this.settings.string("wallpaperUrl") == url
            && this.assets.wallpaper.is_some()
    })
    .await?;
    let retained = store
        .settings_wallpaper(&url)?
        .context("wallpaper asset was not recorded")?;
    ensure!(retained.is_file(), "wallpaper asset not retained");
    server.changes(json!([{"key":"wallpaperUrl","value":""}]));
    click(handle, "ai-scope-settings", cx)?;
    generate(handle, entity, cx).await?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "wallpaper removal", |this| {
        !this.dialog_busy && this.ai_settings.records.len() == 4
    })
    .await?;
    server.stop.store(true, Ordering::Relaxed);
    click(handle, ("ai-settings-undo", 0usize), cx)?;
    wait(
        handle,
        entity,
        cx,
        "offline wallpaper undo preview",
        |this| !this.dialog_busy && this.ai_has_plan(),
    )
    .await?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "offline wallpaper restored", |this| {
        !this.dialog_busy
            && this.settings.string("wallpaperUrl") == url
            && this.assets.wallpaper.is_some()
    })
    .await?;
    ensure!(
        std::fs::read(&source)? == *server.image.lock().unwrap(),
        "source image was modified"
    );
    completed.push("wallpaper-url-is-validated-before-confirm-cancel-cleans-staging-and-offline-undo-retains-original");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "reloaded settings", |this| {
        this.settings.number("fontSize") == 17.
    })
    .await?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| this.open_settings_history(window, cx))
    })?;
    wait(handle, entity, cx, "reloaded journal", |this| {
        this.ai_settings.records.len() >= 2
    })
    .await?;
    wait(
        handle,
        entity,
        cx,
        "offline wallpaper after restart",
        |this| this.assets.wallpaper.is_some(),
    )
    .await?;
    completed.push("settings-backups-and-undo-records-survive-real-process-restart");
    Ok(())
}
