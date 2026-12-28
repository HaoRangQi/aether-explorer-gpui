use super::*;
use aether_core::Location;

pub(super) async fn open_commands(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    use aether_core::settings::toolbar::{ToolbarItem, ToolbarLayout};
    let overflow = inspect(handle, entity, cx, |this, _, _| {
        ToolbarLayout::from_settings(&this.settings)
            .overflow()
            .contains(&ToolbarItem::Plugins)
    })?;
    if overflow {
        toolbar_layout::overflow_item(handle, entity, "plugins", cx).await?;
    } else {
        click(handle, "plugin-commands", cx)?;
    }
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .commands_open
            && !this.more_menu)?,
        "Plugin workbench did not open (overflow={overflow})"
    );
    Ok(())
}

pub(super) async fn back_to_files(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    // 弹层会挡住返回按钮。只有确认工作台已关闭，才能继续点击文件复选框。
    if inspect(handle, entity, cx, |this, _, _| this.task_panel_open)? {
        eprintln!("AETHER_UI_SMOKE closing task panel before leaving plugin results");
        click(handle, "close-tasks", cx)?;
        polish::frames(handle, cx, 16).await?;
    }
    click(handle, "plugin-back", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this.task_panel_open
            && !this.plugin_workbench.result_open
            && !this.plugin_workbench.commands_open)?,
        "Back did not return from the plugin workbench to files"
    );
    Ok(())
}

pub(super) fn press(
    handle: AnyWindowHandle,
    id: impl Into<ElementId>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let id = id.into();
    click(handle, ("settings-section", 8usize), cx)?;
    category_settings::reveal_setting(handle, 8, id.clone(), cx)?;
    click(handle, id, cx)
}

pub(super) async fn idle(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    // 冷启动激活允许 30 秒；不要用普通控件的 6 秒等待提前判失败。
    let mut deadline = Instant::now() + Duration::from_secs(40);
    while inspect(handle, entity, cx, |this, _, _| this.plugin_workbench.busy)? {
        ensure!(Instant::now() < deadline, "plugin install/grant timed out");
        cx.background_executor()
            .timer(Duration::from_millis(40))
            .await;
        draw(handle, cx)?;
    }
    if inspect(handle, entity, cx, |this, _, _| {
        this.dialog == Some(Dialog::PluginReview)
    })? {
        // 批量首次安装逐包预检：每包的宿主启动上限 30 秒，关闭上限 2 秒。
        let installs = inspect(handle, entity, cx, |this, _, _| {
            this.plugin_workbench.review.as_ref().map_or(0, |review| {
                review
                    .plan()
                    .actions()
                    .iter()
                    .filter(|action| {
                        matches!(action, aether_core::plugins::PluginChange::Install { .. })
                    })
                    .count()
            })
        })?;
        deadline = Instant::now() + Duration::from_secs(40 + 32 * installs as u64);
        draw(handle, cx)?;
        click(handle, "dialog-confirm", cx)?;
        while inspect(handle, entity, cx, |this, _, _| this.plugin_workbench.busy)? {
            ensure!(
                Instant::now() < deadline,
                "reviewed plugin update timed out"
            );
            cx.background_executor()
                .timer(Duration::from_millis(40))
                .await;
            draw(handle, cx)?;
        }
    }
    draw(handle, cx)
}

pub(super) async fn install_local(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    path: PathBuf,
    cx: &mut AsyncApp,
) -> Result<()> {
    aether_platform::dialogs::testing::select_files_on_next_open(vec![path]);
    press(handle, "plugin-install", cx)?;
    let deadline = Instant::now() + Duration::from_secs(40);
    // 文件选择器异步返回后才开始激活审阅，不能把调用当帧的空闲当成安装完成。
    while inspect(handle, entity, cx, |this, _, _| {
        this.dialog != Some(Dialog::PluginReview)
    })? {
        ensure!(
            Instant::now() < deadline,
            "local plugin install review timed out"
        );
        cx.background_executor()
            .timer(Duration::from_millis(40))
            .await;
        draw(handle, cx)?;
    }
    idle(handle, entity, cx).await
}

pub(super) async fn result(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(40);
    loop {
        if inspect(handle, entity, cx, |this, _, _| {
            this.plugin_workbench.table.is_some() || this.plugin_workbench.task_error.is_some()
        })? {
            break;
        }
        ensure!(Instant::now() < deadline, "plugin task timed out");
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
        draw(handle, cx)?;
    }
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .task_error
            .clone())?
        .is_none(),
        "plugin task failed: {:?}",
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .task_error
            .clone())?
    );
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "plugin fixtures", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(850.))))?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    for id in ["example.checksum", "example.data-preview"] {
        press(handle, format!("code-install:{id}"), cx)?;
        idle(handle, entity, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .plugin_workbench
                .registry
                .installed
                .iter()
                .any(|p| p.manifest.id == id
                    && p.enabled
                    && p.granted == p.manifest.capabilities))?,
            "confirmed installation must enable with the reviewed permissions"
        );
        click(handle, "dismiss-notice", cx)?;
    }
    polish::capture(handle, "plugin-management", cx)?;
    completed.push("two-real-wasm-packages-install-and-enable-in-one-reviewed-step");
    let external = std::env::var_os("AETHER_EXTERNAL_PLUGIN_PACKAGE")
        .context("set AETHER_EXTERNAL_PLUGIN_PACKAGE to the clean-room package")?;
    press(handle, "plugin-category:mine", cx)?;
    install_local(handle, entity, PathBuf::from(external), cx).await?;
    wait(handle, entity, cx, "external package installed", |this| {
        this.plugin_workbench.registry.installed.len() == 3
    })
    .await?;
    click(handle, "dismiss-notice", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    entity.update(cx, |this, cx| {
        this.set_setting("shortcutOverrides", json!({"refresh":["cmd-alt-p"]}), cx)
    });
    settings_controls::saved(handle, entity, cx).await?;
    let generation = inspect(handle, entity, cx, |this, _, _| {
        this.tab().pane().generation
    })?;
    key(handle, "cmd-alt-p", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .generation
            > generation
            && !this.plugin_workbench.commands_open)?,
        "plugin shortcut shadowed an existing refresh override"
    );
    entity.update(cx, |this, cx| {
        this.set_setting(
            "shortcutOverrides",
            json!({"pluginWorkbench":["cmd-alt-p"]}),
            cx,
        )
    });
    settings_controls::saved(handle, entity, cx).await?;
    key(handle, "cmd-alt-p", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .commands_open)?,
        "configured plugin workbench shortcut did not dispatch"
    );
    back_to_files(handle, entity, cx).await?;
    completed.push("configurable-plugin-shortcut-preserves-existing-overrides");
    check_files(handle, entity, &["alpha.txt", "beta.txt"], cx)?;
    open_commands(handle, entity, cx).await?;
    click(handle, "plugin-command:example.checksum:calculate", cx)?;
    result(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .table
            .as_ref()
            .unwrap()
            .rows
            .len())?
            == 2,
        "checksum silently dropped multiple selected files"
    );
    click(handle, "plugin-copy-all", cx)?;
    polish::capture(handle, "plugin-checksum-result", cx)?;
    completed.push("multiselect-checksum-real-helper-broker-task-table-copy");
    let checksum_task = inspect(handle, entity, cx, |this, _, _| {
        this.plugin_workbench.task.clone().unwrap()
    })?;
    go(handle, entity, &root.join("destination"), cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this
            .plugin_workbench
            .result_open
            && !this.plugin_workbench.commands_open)?,
        "navigation left old plugin results over the new directory"
    );
    row(handle, entity, "child.txt", Modifiers::default(), 1, cx)?;
    completed.push("navigation-restores-files-and-does-not-reopen-stale-plugin-result");
    go(handle, entity, root, cx).await?;
    open_commands(handle, entity, cx).await?;
    click(handle, format!("plugin-task:{checksum_task}"), cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .table
            .as_ref()
            .is_some_and(|t| t.rows.len() == 2))?,
        "completed plugin results are not reachable after returning to files"
    );
    back_to_files(handle, entity, cx).await?;
    let large = root.join("late-checksum.bin");
    // 8 MiB 留在既有 invocation fuel 内，仍足以跨过导航，验证迟到成功结果。
    std::fs::File::create(&large)?.set_len(8 * 1024 * 1024)?;
    go(handle, entity, root, cx).await?;
    row(
        handle,
        entity,
        "late-checksum.bin",
        Modifiers::default(),
        1,
        cx,
    )?;
    open_commands(handle, entity, cx).await?;
    click(handle, "plugin-command:example.checksum:calculate", cx)?;
    let late_task = inspect(handle, entity, cx, |this, _, _| {
        this.plugin_workbench.task.clone().unwrap()
    })?;
    ensure!(
        late_task != checksum_task,
        "late checksum did not start a new task"
    );
    let late_started = Instant::now();
    go(handle, entity, &root.join("destination"), cx).await?;
    let mut reported_slow = false;
    loop {
        let task = inspect(handle, entity, cx, |this, _, _| {
            this.services.tasks.task(&late_task)
        })?
        .context("late checksum task disappeared")?;
        if task.state.is_terminal() {
            ensure!(
                task.state == aether_core::TaskState::Succeeded,
                "late checksum failed: {task:?}"
            );
            eprintln!(
                "late checksum completed after {:?}: {task:?}",
                late_started.elapsed()
            );
            break;
        }
        if !reported_slow && late_started.elapsed() >= Duration::from_secs(6) {
            eprintln!("late checksum after six seconds: {task:?}");
            reported_slow = true;
        }
        ensure!(
            late_started.elapsed() < Duration::from_secs(40),
            "late checksum timed out: {task:?}"
        );
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
        draw(handle, cx)?;
    }
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this
            .plugin_workbench
            .result_open
            && !this.plugin_workbench.commands_open)?,
        "late helper completion reopened a result over the new directory"
    );
    row(handle, entity, "child.txt", Modifiers::default(), 1, cx)?;
    completed.push("late-real-helper-result-does-not-reopen-navigated-files");
    let csv = root.join("sample.csv");
    let mut text = String::from("id,name\n");
    for index in 0..10000 {
        text.push_str(&format!("{index},Item {index}\n"));
    }
    std::fs::write(&csv, text)?;
    go(handle, entity, root, cx).await?;
    row(handle, entity, "sample.csv", Modifiers::default(), 1, cx)?;
    open_commands(handle, entity, cx).await?;
    click(handle, "plugin-command:example.data-preview:data-table", cx)?;
    result(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .table
            .as_ref()
            .unwrap()
            .rows
            .len())?
            == 10000,
        "10k preview truncated"
    );
    click(handle, "plugin-row:0", cx)?;
    key(handle, "end", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .selected_row)?
            == Some(9999),
        "keyboard could not reach final virtual row"
    );
    polish::capture(handle, "plugin-preview-10000", cx)?;
    click(handle, "plugin-filter", cx)?;
    text_input(handle, "Item 9999", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .visible
            .len())?
            == 1,
        "preview filter did not apply"
    );
    polish::capture(handle, "plugin-preview-filtered", cx)?;
    completed.push("real-csv-10000-rows-virtual-scroll-keyboard-filter");
    back_to_files(handle, entity, cx).await?;
    std::fs::write(root.join("external.json"), br#"{"answer":42}"#)?;
    go(handle, entity, root, cx).await?;
    row(handle, entity, "external.json", Modifiers::default(), 1, cx)?;
    open_commands(handle, entity, cx).await?;
    click(
        handle,
        "plugin-command:cleanroom.data-preview:data-table",
        cx,
    )?;
    result(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .table
            .as_ref()
            .unwrap()
            .columns[1]
            .title
            .clone())?
            == "Cleanroom value",
        "external guest modification did not reach the actual app"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .visible
            .len()
            == 1
            && this.plugin_workbench.filter.is_empty())?,
        "a new preview inherited the previous result filter and hid its data"
    );
    polish::capture(handle, "plugin-cleanroom-result", cx)?;
    completed.push("external-sdk-only-developer-package-installs-and-modified-behavior-runs");
    back_to_files(handle, entity, cx).await?;
    if !inspect(handle, entity, cx, |this, _, _| this.show_preview)? {
        key(handle, "cmd-i", cx)?;
    }
    click(
        handle,
        "plugin-prefer:cleanroom.data-preview:data-table",
        cx,
    )?;
    idle(handle, entity, cx).await?;
    wait(handle, entity, cx, "preferred preview broadcast", |this| {
        this.plugin_workbench.registry.preferred_preview("json")
            == Some("cleanroom.data-preview:data-table")
    })
    .await?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    row(handle, entity, "external.json", Modifiers::default(), 1, cx)?;
    click(handle, "plugin-preview-open", cx)?;
    result(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .table
            .as_ref()
            .unwrap()
            .columns[1]
            .title
            .clone())?
            == "Cleanroom value",
        "data preview ignored its preferred external provider"
    );
    completed.push("preferred-preview-consumed-by-real-action-after-selection-change");
    back_to_files(handle, entity, cx).await?;
    click(
        handle,
        "plugin-prefer:cleanroom.data-preview:data-table",
        cx,
    )?;
    idle(handle, entity, cx).await?;
    wait(handle, entity, cx, "built-in preview preference", |this| {
        this.plugin_workbench
            .registry
            .preferred_preview("json")
            .is_none()
    })
    .await?;
    let task_count = inspect(handle, entity, cx, |this, _, _| {
        this.plugin_workbench.owned_tasks.len()
    })?;
    click(handle, "plugin-preview-open", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.show_preview
            && !this.plugin_workbench.result_open
            && this.plugin_workbench.owned_tasks.len() == task_count)?,
        "built-in preview fallback launched a plugin or obscured file info"
    );
    click(
        handle,
        "plugin-prefer:cleanroom.data-preview:data-table",
        cx,
    )?;
    idle(handle, entity, cx).await?;
    wait(handle, entity, cx, "restore preferred preview", |this| {
        this.plugin_workbench
            .registry
            .preferred_preview("json")
            .is_some()
    })
    .await?;
    click(handle, "plugin-preview-open", cx)?;
    result(handle, entity, cx).await?;
    completed.push("built-in-preview-fallback-preserves-file-info-and-system-quick-look");
    click(handle, "plugin-manage", cx)?;
    press(handle, "plugin-category:official", cx)?;
    press(handle, "code-disable:example.checksum", cx)?;
    idle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .services
            .store
            .load_code_plugins()
            .unwrap()
            .installed
            .iter()
            .any(|p| p.manifest.id == "example.checksum"
                && !p.enabled
                && p.granted.is_empty()))?,
        "revoke did not persist"
    );
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            let other = this
                .plugin_workbench
                .registry
                .installed
                .iter_mut()
                .find(|p| p.manifest.id == "cleanroom.data-preview")
                .unwrap();
            other.manifest.contributes.commands[0].handler = "calculate".into();
            this.calculate_selected_hash(window, cx);
        })
    })?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.page == Page::Settings)?,
        "the SHA-256 compatibility entry ran an unrelated local calculate handler"
    );
    click(handle, "dismiss-notice", cx)?;
    entity.update(cx, |this, cx| this.set_setting("mode", json!("dark"), cx));
    settings_controls::saved(handle, entity, cx).await?;
    press(
        handle,
        "plugin-install-bundled:aether.sidebar-customizer",
        cx,
    )?;
    settings_controls::saved(handle, entity, cx).await?;
    click(handle, "dismiss-notice", cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, "plugin-group:devices", cx)?;
    click(handle, "plugin-group:devices", cx)?;
    category_settings::reveal_setting(handle, 0, "plugin-group-up", cx)?;
    click(handle, "plugin-group-up", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .sidebar_keys_for_test()[0]
            .0
            == aether_core::plugins::sidebar::Section::Devices)?,
        "layout A did not reach sidebar projection"
    );
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.form["workbench-name"].update(cx, |input, cx| {
                input.set_value("Dark data desk", window, cx)
            })
        })
    })?;
    press(handle, "workbench-save", cx)?;
    idle(handle, entity, cx).await?;
    let id = inspect(handle, entity, cx, |this, _, _| {
        this.plugin_workbench.profiles.profiles[0].id.clone()
    })?;
    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, "plugin-group-down", cx)?;
    click(handle, "plugin-group-down", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .sidebar_keys_for_test()[0]
            .0
            != aether_core::plugins::sidebar::Section::Devices)?,
        "layout B did not differ from saved layout A"
    );
    let (services, paths) = inspect(handle, entity, cx, |this, _, _| {
        (this.services.clone(), this.paths.clone())
    })?;
    cx.update(|cx| {
        crate::app::open_window(services.clone(), paths, Location::Local(root.into()), cx)
    })?;
    let (second, other) = tab_windows::windows(cx)
        .into_iter()
        .find(|(_, e)| e.entity_id() != entity.entity_id())
        .context("second plugin window not registered")?;
    wait(
        second,
        &other,
        cx,
        "second window plugin registry",
        |this| this.plugin_workbench.registry.installed.len() == 3,
    )
    .await?;
    let stale = inspect(second, &other, cx, |this, _, _| this.settings.clone())?;
    other.update(cx, |this, _| this.settings_saving = true);
    press(handle, "workbench-default", cx)?;
    idle(handle, entity, cx).await?;
    wait(
        second,
        &other,
        cx,
        "profile broadcast pending behind save",
        |this| {
            this.plugin_workbench.profiles.active.is_none() && this.ai_settings.pending.is_some()
        },
    )
    .await?;
    ensure!(
        inspect(second, &other, cx, |this, _, _| this.settings.revision
            == stale.revision)?,
        "broadcast overwrote an in-flight settings edit"
    );
    let conflict = services
        .store
        .save_settings(&stale, stale.revision)
        .map_err(crate::i18n::display_error);
    ensure!(
        conflict.is_err(),
        "stale settings save unexpectedly replaced the profile"
    );
    other.update(cx, |this, cx| this.finish_settings_save(conflict, cx));
    ensure!(
        inspect(second, &other, cx, |this, _, _| this
            .ai_settings
            .pending
            .is_none()
            && this.settings.revision
                == services.store.load_settings().unwrap().revision
            && this.settings.string("mode") == "auto")?,
        "a conflicted save lost the pending workbench settings"
    );
    other.update(cx, |this, _| this.error = None);
    press(handle, format!("workbench-apply:{id}"), cx)?;
    idle(handle, entity, cx).await?;
    wait(
        second,
        &other,
        cx,
        "second window consumes reapplied profile",
        |this| {
            this.settings.string("mode") == "dark"
                && this.plugin_workbench.profiles.active.is_some()
        },
    )
    .await?;
    ensure!(
        inspect(second, &other, cx, |this, _, _| this
            .sidebar_keys_for_test()[0]
            .0
            == aether_core::plugins::sidebar::Section::Devices)?,
        "profile restored only the sidebar ID, not layout A"
    );
    completed.push("two-windows-profile-broadcast-defers-and-settles-after-save-conflict");
    completed.push("saved-sidebar-layout-survives-edit-default-apply-and-two-window-projection");
    let cancel_a = aether_core::CancelToken::new();
    let cancel_b = aether_core::CancelToken::new();
    let foreign = aether_core::CancelToken::new();
    let owned_a = uuid::Uuid::new_v4().to_string();
    let owned_b = uuid::Uuid::new_v4().to_string();
    let foreign_id = uuid::Uuid::new_v4().to_string();
    for (id, token) in [
        (&owned_a, &cancel_a),
        (&owned_b, &cancel_b),
        (&foreign_id, &foreign),
    ] {
        ensure!(
            services.tasks.register_plugin(
                id,
                "Window ownership fixture",
                "example.data-preview",
                vec![],
                token.clone()
            ),
            "task fixture registration failed"
        );
    }
    other.update(cx, |this, _| {
        this.plugin_workbench
            .owned_tasks
            .extend([owned_a.clone(), owned_b.clone()]);
        this.plugin_workbench.task = Some(owned_b.clone());
    });
    second.update(cx, |_, window, _| window.remove_window())?;
    drop(other);
    wait(
        handle,
        entity,
        cx,
        "closed window plugin task cleanup",
        |_| cancel_a.check().is_err() && cancel_b.check().is_err(),
    )
    .await?;
    ensure!(
        foreign.check().is_ok(),
        "closing one window cancelled another window's task"
    );
    services.cancel_task(&foreign_id)?;
    completed.push("window-release-cancels-all-owned-tasks-without-touching-other-window");
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("mode")
            == "dark"
            && this.services.store.load_settings().unwrap().string("mode")
                == "dark")?,
        "profile did not atomically apply settings"
    );
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(700.))))?;
    polish::capture(handle, "plugin-workbench-dark", cx)?;
    completed.push("revoke-permission-and-persist-composed-workbench-default-restore");
    Ok(())
}

fn text_input(handle: AnyWindowHandle, value: &str, cx: &mut AsyncApp) -> Result<()> {
    text(handle, value, cx)
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "reloaded code registry", |this| {
        this.plugin_workbench.registry.installed.len() == 3
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .registry
            .installed
            .iter()
            .any(|p| p.manifest.id == "example.checksum"
                && !p.enabled
                && p.granted.is_empty())
            && this.plugin_workbench.registry.installed.iter().any(|p| p
                .manifest
                .id
                == "example.data-preview"
                && p.enabled)
            && this.settings.string("mode") == "dark"
            && this.plugin_workbench.profiles.active.is_some()
            && this.plugin_workbench.registry.preferred_preview("json")
                == Some("cleanroom.data-preview:data-table"))?,
        "restart lost code permissions, preview preference or workbench"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .sidebar_keys_for_test()[0]
            .0
            == aether_core::plugins::sidebar::Section::Devices)?,
        "restart lost the profile sidebar snapshot"
    );
    std::fs::write(root_json(entity, cx)?, br#"{"answer":42}"#)?;
    let root = inspect(handle, entity, cx, |this, _, _| {
        this.local_directory().unwrap()
    })?;
    go(handle, entity, &root, cx).await?;
    row(handle, entity, "restart.json", Modifiers::default(), 1, cx)?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.run_file_action(
                crate::views::file_actions::FileAction::DataPreview,
                window,
                cx,
            )
        })
    })?;
    result(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .table
            .as_ref()
            .unwrap()
            .columns[1]
            .title
            .clone())?
            == "Cleanroom value",
        "restarted data preview did not use the saved provider"
    );
    completed.push("independent-process-reload-package-permission-and-workbench");
    Ok(())
}

fn root_json(entity: &Entity<Explorer>, cx: &mut AsyncApp) -> Result<PathBuf> {
    Ok(entity.read_with(cx, |this, _| {
        this.local_directory().unwrap().join("restart.json")
    }))
}
