use super::*;
use aether_core::ai::ProviderKind;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    go(handle, entity, root, cx).await?;
    for (language, expected) in [("zh", "文件名已存在"), ("en", "File name already exists")] {
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| {
                this.set_setting("language", json!(language), cx);
                this.prepare(
                    aether_core::operations::FileOperation::Copy {
                        sources: vec![root.join("alpha.txt")],
                        target_dir: root.into(),
                    },
                    window,
                    cx,
                );
            })
        })?;
        wait(handle, entity, cx, "copy conflict", |this| {
            !this.dialog_busy && this.operation_conflict
        })
        .await?;
        let tree = handle
            .update(cx, |_, window, _| window.debug_a11y_tree_json())?
            .context("AX tree")?;
        ensure!(
            tree.contains(expected),
            "unlocalized copy conflict: missing {expected}"
        );
        polish::capture(handle, &format!("copy-conflict-{language}"), cx)?;
        click(handle, "dialog-cancel", cx)?;
        ensure!(std::fs::read_to_string(root.join("alpha.txt"))? == "alpha fixture\n");
    }
    completed.push("real-copy-conflict-follows-current-language-and-keeps-original-file");
    Ok(())
}

pub(super) async fn providers(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.show_dialog(Dialog::Provider, window, cx)
        })
    })?;
    polish::frames(handle, cx, 12).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.provider_kind
            == ProviderKind::Ollama)?,
        "new provider does not default to Ollama"
    );
    polish::capture(handle, "provider-ollama-default", cx)?;
    click(handle, "dialog-cancel", cx)?;
    completed.push("new-provider-defaults-to-ollama");
    Ok(())
}
