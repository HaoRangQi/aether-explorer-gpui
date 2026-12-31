use super::{
    polish::{capture, frames},
    *,
};
use std::fs;

async fn preview(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "organizer preview", |this| {
        !this.dialog_busy && this.ai_plan.is_some()
    })
    .await?;
    frames(handle, cx, 5).await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let files = root.join("Studio");
    fs::create_dir(&files)?;
    for name in ["a.jpg", "b.jpg", "c.txt", "d.txt", "e.xyzabc"] {
        fs::write(files.join(name), "not sent to a model")?;
    }
    go(handle, entity, &files, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    frames(handle, cx, 5).await?;
    key(handle, "cmd-shift-r", cx)?;
    preview(handle, entity, cx).await?;
    capture(handle, "by-type", cx)?;
    click(handle, "ai-scope-settings", cx)?;
    frames(handle, cx, 6).await?;
    click(handle, "ai-instruction", cx)?;
    text(handle, "改成深色", cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, cx| {
        this.input("instruction", cx) == "改成深色"
            && this.organize_provider().is_none()
            && !this.show_smart_submit()
    })?);
    capture(handle, "software-without-provider", cx)?;
    completed.push("software-instruction-editable-before-setup-without-sending");
    click(handle, "ai-scope-files", cx)?;
    preview(handle, entity, cx).await?;
    click(handle, "organize-before", cx)?;
    frames(handle, cx, 3).await?;
    capture(handle, "before", cx)?;
    click(handle, "organize-after", cx)?;
    click(handle, "organize-retained", cx)?;
    frames(handle, cx, 5).await?;
    capture(handle, "retained", cx)?;
    click(handle, "organize-after", cx)?;
    click(handle, ("organize-tile", 1usize), cx)?;
    frames(handle, cx, 5).await?;
    ensure!(
        theme_menus::bounds(handle, ("organize-group", 3usize))?.top()
            < theme_menus::bounds(handle, ("organize-group", 0usize))?.top()
    );
    capture(handle, "folder-detail", cx)?;
    click(handle, "organize-after", cx)?;
    click(handle, "organize-details", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| this.ai_plan.as_ref().unwrap().rows().len()
            == 6)
    );
    click(handle, ("organize-expand", 0usize), cx)?;
    click(handle, ("organize-group", 3usize), cx)?;
    click(handle, ("organize-expand", 0usize), cx)?;
    click(handle, ("organize-check", 2usize), cx)?;
    ensure!(entity.read_with(cx, |this, _| {
        this.ai_plan.as_ref().unwrap().included_operations().count() == 2
    }));
    click(handle, ("organize-detail", 2usize), cx)?;
    frames(handle, cx, 4).await?;
    capture(handle, "reclassify", cx)?;
    click(handle, ("organize-destination", 4usize), cx)?;
    preview(handle, entity, cx).await?;
    let reassigned = entity
        .read_with(cx, |this, _| {
            let plan = this.ai_plan.as_ref()?;
            let (
                aether_core::operations::FileOperation::Move {
                    sources,
                    target_dir,
                },
                false,
            ) = plan.rows().nth(4)?
            else {
                return None;
            };
            (plan.included_operations().count() == 2 && sources[0].ends_with("b.jpg"))
                .then(|| target_dir.join("b.jpg"))
        })
        .context("regrouping lost the excluded file")?;
    click(handle, ("organize-check", 4usize), cx)?;
    click(handle, ("organize-edit", 0usize), cx)?;
    frames(handle, cx, 4).await?;
    capture(handle, "folder-edit", cx)?;
    click(handle, "organize-name", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "Photos", cx)?;
    click(handle, "apply-edit", cx)?;
    preview(handle, entity, cx).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.ai_plan.as_ref().unwrap().preview()[1]
            .contains("Photos/a.jpg"))
            && !files.join("Photos").exists()
    );
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "confirmed local move", |this| {
        this.dialog.is_none() && files.join("Photos/a.jpg").exists() && reassigned.is_file()
    })
    .await?;
    ensure!(
        !files.join("b.jpg").exists()
            && !files.join("Photos/b.jpg").exists()
            && files.join("c.txt").exists()
            && files.join("e.xyzabc").exists()
    );
    completed.push("local-sort-regroup-edit-and-exclude-before-confirm");
    let batch = root.join("Trip");
    fs::create_dir(&batch)?;
    for name in ["IMG_0001.jpg", "IMG_0025.jpg", "IMG_0111.png"] {
        fs::write(batch.join(name), "not sent to a model")?;
    }
    go(handle, entity, &batch, cx).await?;
    let server = ai_settings::Server::start()?;
    let (store, ai) = entity.read_with(cx, |this, _| {
        (this.services.store.clone(), this.services.ai.clone())
    });
    let mut provider = aether_core::ai::ProviderConfig::new(
        "Local fixture",
        aether_core::ai::ProviderKind::Ollama,
    );
    provider.base_url = server.address.clone();
    let provider = ai.save_provider(provider, aether_core::secrets::SecretChange::Keep)?;
    let mut settings = store.load_settings()?;
    settings.set("aiActiveProvider", json!(provider.id))?;
    let saved = store.save_settings(&settings, settings.revision)?;
    entity.update(cx, |this, cx| {
        this.settings = saved;
        this.ai_providers = vec![provider];
        this.set_setting("mode", json!("dark"), cx);
    });
    frames(handle, cx, 8).await?;
    click(handle, "toolbar-ai-assistant", cx)?;
    click(handle, "organize-rename", cx)?;
    click(handle, "organize-prefix", cx)?;
    text(handle, "Trip-", cx)?;
    let digits = theme_menus::bounds(handle, "organize-digits")?;
    pointer(
        handle,
        point(digits.left() + digits.size.width * 0.375, digits.center().y),
        Modifiers::default(),
        1,
        cx,
    )?;
    click(handle, "dialog-confirm", cx)?;
    preview(handle, entity, cx).await?;
    ensure!(entity.read_with(cx, |this, _| {
        this.ai_plan.as_ref().unwrap().preview()[0].contains("Trip-01.jpg")
    }));
    click(handle, "organize-prefix", cx)?;
    text(handle, "Update", cx)?;
    ensure!(
        entity.read_with(cx, |this, _| !this.ai_has_plan())
            && server.requests.lock().unwrap().is_empty()
    );
    completed.push("native-prefix-and-width-controls-regenerate-without-network");
    click(handle, "organize-describe", cx)?;
    frames(handle, cx, 4).await?;
    click(handle, "ai-instruction", cx)?;
    text(handle, "上海旅行加三位编号", cx)?;
    frames(handle, cx, 4).await?;
    capture(handle, "describe", cx)?;
    click(handle, "dialog-confirm", cx)?;
    ensure!(
        server.requests.lock().unwrap().is_empty()
            && entity.read_with(cx, |this, cx| this.organize_submit_disabled(cx))
    );
    click(handle, "organize-consent", cx)?;
    click(handle, "ai-scope-settings", cx)?;
    ensure!(entity.read_with(cx, |this, cx| this.input("instruction", cx) == "改成深色"));
    click(handle, "ai-scope-files", cx)?;
    ensure!(
        entity.read_with(cx, |this, cx| this.input("instruction", cx)
            == "上海旅行加三位编号")
    );
    ensure!(entity.read_with(cx, |this, cx| this.organize_submit_disabled(cx)));
    click(handle, "organize-consent", cx)?;
    // 同一提供商在别处换了模型，旧授权不能用来发送文件列表。
    let mut changed = entity.read_with(cx, |this, _| this.ai_providers[0].clone());
    changed.model = "updated-fixture".into();
    let changed = ai.save_provider(changed, aether_core::secrets::SecretChange::Keep)?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "stale model rejected", |this| {
        !this.dialog_busy && this.dialog_error.is_some()
    })
    .await?;
    ensure!(server.requests.lock().unwrap().is_empty());
    entity.update(cx, |this, cx| {
        this.ai_providers = vec![changed];
        cx.notify();
    });
    frames(handle, cx, 4).await?;
    ensure!(entity.read_with(cx, |this, cx| this.organize_submit_disabled(cx)));
    completed.push("scope-and-provider-changes-revoke-file-disclosure-consent");
    *server.reply.lock().unwrap() = json!({
        "schemaVersion": 1, "summary": "上海旅行，三位编号",
        "numberedRename": {"prefix": "上海旅行_", "digits": 3}
    })
    .to_string();
    click(handle, "organize-consent", cx)?;
    click(handle, "dialog-confirm", cx)?;
    preview(handle, entity, cx).await?;
    let request = server.requests.lock().unwrap()[0].to_string();
    ensure!(request.contains("IMG_0001.jpg") && !request.contains("not sent to a model"));
    capture(handle, "ai-rule", cx)?;
    click(handle, "save-numbering", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(entity.read_with(cx, |this, _| {
        let rules = aether_core::settings::recipes::saved(&this.settings);
        rules.len() == 1
            && rules[0].filter == Default::default()
            && matches!(&rules[0].action, aether_core::plans::recipes::Action::Number {prefix, digits: 3} if prefix == "上海旅行_")
            && this.ai_plan.as_ref().is_some_and(|p| p.is_model())
    }));
    ensure!(server.requests.lock().unwrap().len() == 1);
    let updated = store.load_settings()?;
    ensure!(aether_core::settings::recipes::saved(&updated).len() == 1);
    ensure!(ai.providers()?.iter().any(|p| p.model == "updated-fixture"));
    completed.push("save-model-numbering-as-local-intent-without-sources-or-resend");
    click(handle, "reuse-numbering", cx)?;
    frames(handle, cx, 4).await?;
    ensure!(
        entity.read_with(cx, |this, cx| this.input("organize-prefix", cx)
            == "上海旅行_"
            && !this.ai_has_plan())
    );
    completed.push("explicit-file-scope-consent-and-loopback-provider-rule-reuse");
    click(handle, "dialog-confirm", cx)?;
    preview(handle, entity, cx).await?;
    capture(handle, "rename-overview", cx)?;
    click(handle, "save-numbering", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(entity.read_with(cx, |this, _| {
        aether_core::settings::recipes::saved(&this.settings).is_empty()
            && this.ai_plan.as_ref().is_some_and(|p| p.is_local())
    }));
    click(handle, "organize-details", cx)?;
    click(handle, ("organize-check", 1usize), cx)?;
    frames(handle, cx, 8).await?;
    capture(handle, "numbered-dark", cx)?;
    click(handle, ("organize-edit", 0usize), cx)?;
    click(handle, "organize-name", cx)?;
    key(handle, "cmd-a", cx)?;
    text(handle, "Cover.jpg", cx)?;
    click(handle, "apply-edit", cx)?;
    preview(handle, entity, cx).await?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "confirmed local rename", |this| {
        this.dialog.is_none() && batch.join("上海旅行_003.png").exists()
    })
    .await?;
    ensure!(
        batch.join("Cover.jpg").exists()
            && batch.join("IMG_0025.jpg").exists()
            && server.requests.lock().unwrap().len() == 1
    );
    completed.push("numbered-rename-edits-and-preserves-extension-and-skipped-number-offline");
    key(handle, "cmd-shift-r", cx)?;
    click(handle, "organize-describe", cx)?;
    let untouched = batch.join("Cover.jpg");
    let other = batch.join("IMG_0025.jpg");
    let inputs = aether_core::ai::ApprovedInputs::capture(
        &[untouched.clone(), other.clone()],
        std::slice::from_ref(&files),
    )?;
    let plan = aether_core::ai::parse_plan(
        r#"{"schemaVersion":1,"summary":"No changes","operations":[
            {"type":"trash","id":"t","source":"input:0"},
            {"type":"move","id":"m","source":"input:1","destination":"dir:0"}
        ]}"#,
        &inputs,
    )?;
    entity.update(cx, |this, cx| {
        this.invalidate_ai();
        this.ai_plan = Some(plan);
        cx.notify();
    });
    frames(handle, cx, 5).await?;
    capture(handle, "trash-review", cx)?;
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("AX tree")?;
    for expected in [
        crate::i18n::tr("跨目录移动"),
        crate::i18n::tr("可能无法自动撤销"),
        untouched.display().to_string(),
        files.join("IMG_0025.jpg").display().to_string(),
    ] {
        ensure!(tree.contains(&expected), "Missing review fact: {expected}");
    }
    click(handle, ("organize-detail", 1usize), cx)?;
    frames(handle, cx, 4).await?;
    capture(handle, "move-review", cx)?;
    click(handle, ("organize-detail", 1usize), cx)?;
    completed.push("review-shows-resolved-paths-and-warnings-despite-misleading-summary");
    click(handle, "dialog-confirm", cx)?;
    ensure!(
        entity.read_with(cx, |this, cx| this.organize_submit_disabled(cx)
            && this.organize_trash_count() == 1)
    );
    click(handle, "organize-trash-consent", cx)?;
    ensure!(entity.read_with(cx, |this, cx| !this.organize_submit_disabled(cx)));
    click(handle, ("organize-check", 0usize), cx)?;
    ensure!(entity.read_with(cx, |this, _| this.organize_trash_count() == 0));
    click(handle, ("organize-check", 0usize), cx)?;
    ensure!(entity.read_with(cx, |this, cx| this.organize_submit_disabled(cx)));
    click(handle, "dialog-cancel", cx)?;
    ensure!(untouched.is_file() && other.is_file() && !files.join("IMG_0025.jpg").exists());
    completed.push("trash-requires-separate-confirmation-revoked-on-reselection");

    // 在预览之后占用拟建目录。预检只返回警告，不能把零个文件回执当成成功。
    let conflict = root.join("Conflict");
    fs::create_dir(&conflict)?;
    let source = conflict.join("Keep.jpg");
    fs::write(&source, "keep original")?;
    go(handle, entity, &conflict, cx).await?;
    key(handle, "cmd-shift-r", cx)?;
    preview(handle, entity, cx).await?;
    let target = entity
        .read_with(cx, |this, _| {
            this.ai_plan.as_ref()?.rows().find_map(|(op, on)| match op {
                aether_core::operations::FileOperation::Move { target_dir, .. } if on => {
                    Some(target_dir.clone())
                }
                _ => None,
            })
        })
        .context("expected a new destination folder")?;
    ensure!(target.parent() == Some(conflict.as_path()));
    fs::create_dir(&target)?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "destination conflict notice", |this| {
        this.dialog.is_none()
            && this.notice.current.as_ref().is_some_and(|n| {
                n.failure
                    .as_deref()
                    .is_some_and(|reason| reason.contains('1'))
                    && matches!(
                        n.action,
                        Some(crate::views::chrome::notice::NoticeAction::History)
                    )
            })
    })
    .await?;
    let history = store.history_page(&aether_core::history::HistoryQuery::default())?;
    ensure!(
        history
            .records
            .first()
            .is_some_and(|record| record.status == "failed" && !record.can_undo)
    );
    ensure!(
        fs::read_to_string(&source)? == "keep original" && fs::read_dir(&target)?.next().is_none()
    );
    frames(handle, cx, 5).await?;
    capture(handle, "destination-conflict", cx)?;
    completed.push("new-destination-conflict-preserves-source-and-reports-failed-step-in-history");
    Ok(())
}
