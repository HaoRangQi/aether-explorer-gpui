use super::*;
use aether_core::{
    TaskState,
    history::HistoryQuery,
    plugins::{PluginChange, PluginSource},
};

const ZIP: &str = "independent.stored-zip";
const CHECKSUM: &str = "independent.checksum-marker";

async fn settled(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(45);
    while inspect(handle, entity, cx, |this, _, _| {
        this.plugin_workbench.busy || this.dialog_busy
    })? {
        ensure!(Instant::now() < deadline, "plugin review timed out");
        cx.background_executor()
            .timer(Duration::from_millis(40))
            .await;
        draw(handle, cx)?;
    }
    draw(handle, cx)
}

async fn review(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    id: impl Into<ElementId>,
    cx: &mut AsyncApp,
) -> Result<()> {
    plugin_platform::press(handle, id, cx)?;
    settled(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog
            == Some(Dialog::PluginReview)
            && this.plugin_workbench.review.is_some())?,
        "action did not produce a review"
    );
    Ok(())
}

async fn confirm_review(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "dialog-confirm", cx)?;
    settled(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog.is_none())?,
        "review did not apply: {:?}",
        inspect(handle, entity, cx, |this, _, _| this.dialog_error.clone())?
    );
    Ok(())
}

async fn install(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    path: &Path,
    cx: &mut AsyncApp,
) -> Result<()> {
    let path = path.to_owned();
    entity.update(cx, |this, cx| {
        this.install_code_plugin_path(path, PluginSource::Local, cx)
    });
    settled(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog
            == Some(Dialog::PluginReview))?,
        "install did not require review"
    );
    confirm_review(handle, entity, cx).await?;
    click(handle, "dismiss-notice", cx)
}

async fn file_task(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    output: &Path,
    cx: &mut AsyncApp,
) -> Result<aether_core::transfer::TaskSnapshot> {
    let deadline = Instant::now() + Duration::from_secs(45);
    loop {
        let task = inspect(handle, entity, cx, |this, _, _| {
            this.services
                .tasks
                .snapshot()
                .into_iter()
                .find(|task| task.paths.iter().any(|path| path == output))
        })?;
        if let Some(task) = task
            && task.state.is_terminal()
        {
            return Ok(task);
        }
        ensure!(
            Instant::now() < deadline,
            "archive file task timed out: {:?}",
            inspect(handle, entity, cx, |this, _, _| (
                this.dialog_error.clone(),
                this.error.clone()
            ))?
        );
        cx.background_executor()
            .timer(Duration::from_millis(40))
            .await;
        draw(handle, cx)?;
    }
}

async fn compress(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    name: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.show_dialog(Dialog::Compress, window, cx);
            this.form["name"].update(cx, |input, cx| input.set_value(name, window, cx));
        })
    })?;
    draw(handle, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .archive_ui
            .manual
            .is_some())?,
        "archive provider was not frozen"
    );
    click(handle, "dialog-confirm", cx)
}

fn history_has_provider(store: &aether_core::Store, source: &str, output: &Path) -> Result<bool> {
    Ok(store
        .history_page(&HistoryQuery {
            limit: 100,
            ..Default::default()
        })?
        .records
        .iter()
        .any(|record| {
            record.source == source
                && record.plugin_provenance.as_ref().is_some_and(|provider| {
                    provider.plugin_id == ZIP
                        && provider.contribution_id == "stored-zip"
                        && provider.version == "0.1.0"
                })
                && record.effects.iter().any(|effect| {
                    effect
                        .actual_destination
                        .as_ref()
                        .and_then(|path| path.canonicalize().ok())
                        == output.canonicalize().ok()
                })
        }))
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "archive catalog", |this| {
        this.plugin_workbench
            .available
            .iter()
            .any(|package| package.manifest.id == "example.zip-archive")
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(850.))))?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    let before = inspect(handle, entity, cx, |this, _, _| {
        this.services.store.load_code_plugins()
    })??;
    review(handle, entity, "code-install:example.zip-archive", cx).await?;
    polish::capture(handle, "archive-install-review", cx)?;
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .services
            .store
            .load_code_plugins())??
            == before,
        "cancelled installation mutated registry"
    );
    completed.push("installation-impact-review-cancel-leaves-registry-identical");
    for id in ["example.zip-archive", "example.checksum"] {
        review(handle, entity, format!("code-install:{id}"), cx).await?;
        confirm_review(handle, entity, cx).await?;
        click(handle, "dismiss-notice", cx)?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .plugin_workbench
                .registry
                .installed
                .iter()
                .any(|package| package.manifest.id == id
                    && !package.enabled
                    && package.granted.is_empty()))?,
            "install granted execution authority"
        );
        review(handle, entity, format!("code-enable:{id}"), cx).await?;
        confirm_review(handle, entity, cx).await?;
    }
    review(handle, entity, "code-zip:example.zip-archive:zip", cx).await?;
    let service = inspect(handle, entity, cx, |this, _, _| {
        this.services.plugins.clone()
    })?;
    let concurrent = service.review_change(
        vec![PluginChange::SelectZipProvider { contribution: None }],
        vec![],
    )?;
    service.apply_reviewed_change(&concurrent)?;
    click(handle, "dialog-confirm", cx)?;
    settled(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.dialog_error.is_some()
            && this.plugin_workbench.review.is_none())?,
        "stale review was silently refreshed or applied"
    );
    ensure!(
        service.store.load_code_plugins()?.zip_provider.is_none(),
        "stale review selected a provider"
    );
    polish::capture(handle, "archive-stale-review", cx)?;
    click(handle, "dialog-cancel", cx)?;
    completed.push("stale-confirmation-rejected-with-re-review-guidance");

    let packages = PathBuf::from(
        std::env::var_os("AETHER_ARCHIVE_EXTERNAL_PACKAGES")
            .context("AETHER_ARCHIVE_EXTERNAL_PACKAGES is required")?,
    );
    plugin_platform::press(handle, "plugin-category:mine", cx)?;
    install(
        handle,
        entity,
        &packages.join("independent-stored-zip.aether-plugin"),
        cx,
    )
    .await?;
    review(handle, entity, format!("code-enable:{ZIP}"), cx).await?;
    confirm_review(handle, entity, cx).await?;
    review(handle, entity, format!("code-zip:{ZIP}:stored-zip"), cx).await?;
    confirm_review(handle, entity, cx).await?;
    polish::capture(handle, "archive-selected-provider", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.show_dialog(Dialog::Compress, window, cx)
        })
    })?;
    draw(handle, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .archive_ui
            .manual
            .as_ref()
            .is_some_and(|encoder| encoder.provenance().plugin_id == ZIP))?,
        "compression dialog did not show/freeze selected identity"
    );
    polish::capture(handle, "archive-name-provider", cx)?;
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        !root.join("alpha.txt.zip").exists(),
        "cancelled name dialog wrote an archive"
    );
    compress(handle, entity, "MANUAL.ZIP", cx).await?;
    let manual = file_task(handle, entity, &root.join("MANUAL.ZIP"), cx).await?;
    ensure!(
        manual.state == TaskState::Succeeded,
        "manual ZIP failed: {:?}",
        manual.result
    );
    ensure!(
        manual.plugin_id.is_none() && manual.plugin_result.is_none(),
        "archive was incorrectly registered as a table task"
    );
    ensure!(
        manual.title.contains(ZIP) && manual.title.contains("0.1.0"),
        "file task does not display its frozen provider"
    );
    ensure!(
        manual.paths == [root.join("alpha.txt"), root.join("MANUAL.ZIP")],
        "archive task omitted source/output paths"
    );
    ensure!(
        !root.join("MANUAL.ZIP.zip").exists(),
        "uppercase ZIP extension duplicated"
    );
    let entries = aether_core::archive::list_zip(&root.join("MANUAL.ZIP"), Default::default())?;
    ensure!(
        entries.len() == 1 && entries[0].name == "alpha.txt" && entries[0].size == 14,
        "independent ZIP was not readable by Core decoder"
    );
    ensure!(
        history_has_provider(&service.store, "manual", &root.join("MANUAL.ZIP"))?,
        "manual history lost source/provider provenance"
    );
    completed
        .push("manual-independent-wasm-zip-uppercase-name-file-task-paths-and-history-provenance");
    entity.update(cx, |this, cx| {
        this.page = Page::History;
        this.refresh_history(cx);
    });
    wait(handle, entity, cx, "archive history", |this| {
        !this.history_loading && !this.history_records.is_empty()
    })
    .await?;
    draw(handle, cx)?;
    theme_menus::bounds(handle, ("history-provider", 0usize))?;
    polish::capture(handle, "archive-history-provider", cx)?;
    entity.update(cx, |this, cx| {
        this.page = Page::Files;
        cx.notify();
    });
    draw(handle, cx)?;

    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.show_dialog(Dialog::Compress, window, cx);
            this.form["name"].update(cx, |input, cx| input.set_value("STALE.zip", window, cx));
        })
    })?;
    draw(handle, cx)?;
    let clear = service.review_change(
        vec![PluginChange::SelectZipProvider { contribution: None }],
        vec![],
    )?;
    service.apply_reviewed_change(&clear)?;
    click(handle, "dialog-confirm", cx)?;
    let stale = file_task(handle, entity, &root.join("STALE.zip"), cx).await?;
    ensure!(
        stale.state == TaskState::Failed && !root.join("STALE.zip").exists(),
        "compression silently reselected a provider after the name review"
    );
    let restore = service.review_change(
        vec![PluginChange::SelectZipProvider {
            contribution: Some(aether_plugin_protocol::ContributionRef {
                kind: aether_plugin_protocol::ContributionKind::ArchiveEncoder,
                plugin_id: ZIP.into(),
                contribution_id: "stored-zip".into(),
            }),
        }],
        vec![],
    )?;
    service.apply_reviewed_change(&restore)?;
    completed.push("frozen-manual-provider-rejects-selection-changed-after-name-review");

    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    handle.update(cx, |_, window, cx| entity.update(cx, |this, cx| {
        this.show_dialog(Dialog::AI, window, cx);
        let inputs = aether_core::ai::ApprovedInputs::capture(&[root.join("alpha.txt")], &[root.to_owned()]).unwrap();
        let plan = aether_core::ai::parse_plan(r#"{"schemaVersion":1,"summary":"AI ZIP provider review","operations":[{"type":"compress","id":"zip","sources":["input:0"],"destination":"dir:0","name":"AI.zip"}]}"#, &inputs).unwrap();
        this.archive_ui.ai = Some(std::sync::Arc::new(this.services.plugins.archive_encoder().unwrap()));
        this.ai_plan = Some(plan);
    }))?;
    draw(handle, cx)?;
    polish::capture(handle, "archive-ai-provider-review", cx)?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "AI ZIP task", |this| {
        this.services
            .tasks
            .snapshot()
            .iter()
            .any(|task| task.id.starts_with("ai:") && task.state.is_terminal())
    })
    .await?;
    ensure!(
        root.join("AI.zip").is_file()
            && history_has_provider(&service.store, "ai", &root.join("AI.zip"))?,
        "AI did not retain frozen provider/manual-independent provenance"
    );
    completed.push("ai-review-freezes-provider-and-keeps-ai-history-provenance");

    // 大输入保证取消发生在真实文件任务仍处于 Running 时，终态仍由 cleanup 完成后发布。
    std::fs::File::create(root.join("cancel-large.bin"))?.set_len(32 << 20)?;
    go(handle, entity, root, cx).await?;
    wait(handle, entity, cx, "cancellation input listed", |this| {
        this.tab().pane().loading == LoadState::Ready
            && this
                .tab()
                .pane()
                .entries
                .iter()
                .any(|entry| entry.display_name == "cancel-large.bin")
    })
    .await?;
    row(
        handle,
        entity,
        "cancel-large.bin",
        Modifiers::default(),
        1,
        cx,
    )?;
    compress(handle, entity, "CANCEL.zip", cx).await?;
    wait(handle, entity, cx, "running archive", |this| {
        this.services.tasks.snapshot().iter().any(|task| {
            task.paths.iter().any(|path| path.ends_with("CANCEL.zip"))
                && task.state == TaskState::Running
        })
    })
    .await?;
    let running = inspect(handle, entity, cx, |this, _, _| {
        this.services
            .tasks
            .snapshot()
            .into_iter()
            .find(|task| task.paths.iter().any(|path| path.ends_with("CANCEL.zip")))
    })?
    .context("running archive task")?;
    click(handle, "transfer-manager", cx)?;
    draw(handle, cx)?;
    polish::capture(handle, "archive-running-task-provider", cx)?;
    click(handle, format!("stop-task:{}", running.id), cx)?;
    let cancelled = file_task(handle, entity, &root.join("CANCEL.zip"), cx).await?;
    ensure!(
        cancelled.state == TaskState::Cancelled && !root.join("CANCEL.zip").exists(),
        "cancelled archive committed output"
    );
    key(handle, "escape", cx)?;
    completed.push("running-archive-cancel-waits-for-cleanup-and-never-commits-output");

    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    plugin_platform::press(handle, "plugin-category:mine", cx)?;
    install(
        handle,
        entity,
        &packages.join("independent-checksum-marker.aether-plugin"),
        cx,
    )
    .await?;
    let before = service.store.load_code_plugins()?;
    review(handle, entity, format!("code-enable:{CHECKSUM}"), cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .review
            .as_ref()
            .is_some_and(|review| review.plan().disable_plugins() == [ZIP]))?,
        "symmetric conflict review omitted ZIP package"
    );
    polish::capture(handle, "archive-mutual-exclusion-review", cx)?;
    handle.update(cx, |_, window, cx| {
        window.resize(size(px(780.), px(680.)));
        entity.update(cx, |this, cx| this.set_setting("mode", json!("dark"), cx));
    })?;
    polish::frames(handle, cx, 12).await?;
    polish::capture(handle, "archive-narrow-dark-impact-review", cx)?;
    entity.update(cx, |this, cx| this.set_setting("mode", json!("light"), cx));
    polish::frames(handle, cx, 12).await?;
    polish::capture(handle, "archive-narrow-light-impact-review", cx)?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(850.))))?;
    draw(handle, cx)?;
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        service.store.load_code_plugins()? == before,
        "cancelled conflict disabled the ZIP package"
    );
    review(handle, entity, format!("code-enable:{CHECKSUM}"), cx).await?;
    confirm_review(handle, entity, cx).await?;
    ensure!(
        service
            .store
            .load_code_plugins()?
            .resolve_zip_provider()
            .is_err(),
        "mutual exclusion silently chose another ZIP provider"
    );
    review(
        handle,
        entity,
        format!("code-bind:{CHECKSUM}:fingerprint:example.checksum:calculate"),
        cx,
    )
    .await?;
    confirm_review(handle, entity, cx).await?;
    click(handle, "settings-back-to-files", cx)?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    click(handle, "plugin-commands", cx)?;
    polish::capture(handle, "archive-exact-command-provider", cx)?;
    click(handle, "plugin-command:example.checksum:calculate", cx)?;
    plugin_platform::result(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .table
            .as_ref()
            .is_some_and(|table| table
                .columns
                .iter()
                .any(|column| column.title.contains("FNV"))))?,
        "original contribution did not route to independent FNV provider"
    );
    click(handle, "plugin-back", cx)?;
    completed
        .push("symmetric-conflict-cancel-confirm-and-exact-original-command-routes-to-replacement");
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.show_dialog(Dialog::Compress, window, cx)
        })
    })?;
    draw(handle, cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .archive_ui
            .manual
            .is_none()
            && this.dialog_error.is_some())?,
        "unavailable selection did not explain missing provider"
    );
    polish::capture(handle, "archive-missing-provider", cx)?;
    click(handle, "archive-manage-provider", cx)?;
    settled(handle, entity, cx).await?;
    plugin_platform::press(handle, "plugin-category:mine", cx)?;
    review(handle, entity, "code-unbind:example.checksum:calculate", cx).await?;
    confirm_review(handle, entity, cx).await?;
    ensure!(
        service.store.load_code_plugins()?.overrides.is_empty(),
        "remove override left a binding"
    );
    review(handle, entity, format!("code-enable:{ZIP}"), cx).await?;
    confirm_review(handle, entity, cx).await?;
    ensure!(
        !service
            .store
            .load_code_plugins()?
            .installed
            .iter()
            .find(|package| package.manifest.id == CHECKSUM)
            .unwrap()
            .enabled,
        "reverse conflict enabled both packages"
    );
    review(handle, entity, format!("code-zip:{ZIP}:stored-zip"), cx).await?;
    confirm_review(handle, entity, cx).await?;
    install(
        handle,
        entity,
        &packages.join("independent-stored-zip-probes.aether-plugin"),
        cx,
    )
    .await?;
    let updated = service.store.load_code_plugins()?;
    let package = updated
        .installed
        .iter()
        .find(|package| package.manifest.id == ZIP)
        .unwrap();
    ensure!(
        package.manifest.version == "0.1.1"
            && !package.enabled
            && package.granted.is_empty()
            && updated.resolve_zip_provider().is_err(),
        "update inherited authority"
    );
    review(handle, entity, format!("code-rollback:{ZIP}"), cx).await?;
    confirm_review(handle, entity, cx).await?;
    let rolled_back = service.store.load_code_plugins()?;
    let package = rolled_back
        .installed
        .iter()
        .find(|package| package.manifest.id == ZIP)
        .unwrap();
    ensure!(
        package.manifest.version == "0.1.0" && !package.enabled && package.granted.is_empty(),
        "rollback inherited authority or wrong version"
    );
    for id in [ZIP, CHECKSUM] {
        review(handle, entity, format!("code-uninstall:{id}"), cx).await?;
        confirm_review(handle, entity, cx).await?;
    }
    ensure!(
        !service
            .store
            .load_code_plugins()?
            .installed
            .iter()
            .any(|package| [ZIP, CHECKSUM].contains(&package.manifest.id.as_str())),
        "uninstall left external package state"
    );
    completed.push(
        "missing-selection-manage-link-remove-override-reverse-conflict-update-rollback-uninstall",
    );
    // 为第二个独立进程保留一组有效配置；前面的卸载语义已逐项验收。
    install(
        handle,
        entity,
        &packages.join("independent-checksum-marker.aether-plugin"),
        cx,
    )
    .await?;
    review(handle, entity, format!("code-enable:{CHECKSUM}"), cx).await?;
    confirm_review(handle, entity, cx).await?;
    review(
        handle,
        entity,
        format!("code-bind:{CHECKSUM}:fingerprint:example.checksum:calculate"),
        cx,
    )
    .await?;
    confirm_review(handle, entity, cx).await?;
    review(handle, entity, "code-zip:example.zip-archive:zip", cx).await?;
    confirm_review(handle, entity, cx).await?;
    completed.push("restart-fixture-persists-explicit-zip-selection-and-exact-command-binding");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "persisted archive registry", |this| {
        this.plugin_workbench
            .registry
            .resolve_zip_provider()
            .is_ok()
    })
    .await?;
    let registry = inspect(handle, entity, cx, |this, _, _| {
        this.plugin_workbench.registry.clone()
    })?;
    ensure!(
        registry.resolve_zip_provider()?.plugin.manifest.id == "example.zip-archive",
        "restart changed explicit ZIP selection"
    );
    let reference = aether_plugin_protocol::ContributionRef {
        kind: aether_plugin_protocol::ContributionKind::Command,
        plugin_id: "example.checksum".into(),
        contribution_id: "calculate".into(),
    };
    ensure!(
        registry
            .effective_contribution(&reference)?
            .plugin
            .manifest
            .id
            == CHECKSUM,
        "restart dropped exact contribution override"
    );
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(850.))))?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    polish::capture(handle, "archive-restart-persisted-providers", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    row(handle, entity, "alpha.txt", Modifiers::default(), 1, cx)?;
    click(handle, "plugin-commands", cx)?;
    click(handle, "plugin-command:example.checksum:calculate", cx)?;
    plugin_platform::result(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .table
            .as_ref()
            .is_some_and(|table| table
                .rows
                .iter()
                .any(|row| row.cells.iter().any(|cell| cell == CHECKSUM))))?,
        "restart persisted metadata but failed actual replacement execution"
    );
    click(handle, "plugin-back", cx)?;
    compress(handle, entity, "RESTART.zip", cx).await?;
    let task = file_task(handle, entity, &root.join("RESTART.zip"), cx).await?;
    ensure!(
        task.state == TaskState::Succeeded,
        "restart persisted selection but failed actual ZIP execution"
    );
    completed
        .push("independent-process-reload-preserves-and-executes-selected-zip-and-exact-override");
    Ok(())
}
