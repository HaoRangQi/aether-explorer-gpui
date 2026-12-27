use super::*;
use aether_core::ai::ProviderKind;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};

fn fill(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    field: &'static str,
    value: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.form[field].focus_handle(cx).focus(window, cx)
        })
    })?;
    key(handle, "cmd-a", cx)?;
    text(handle, value, cx)
}

async fn refresh(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "provider-model-refresh", cx)?;
    wait(handle, entity, cx, "provider models", |this| {
        !this.provider_picker.loading
    })
    .await?;
    polish::frames(handle, cx, 6).await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let server = ai_settings::Server::start()?;
    *server.image.lock().unwrap() = br#"{"models":[{"name":"qwen:8b"},{"name":"llama:latest"},{"name":"qwen:32b"},{"name":"qwen:8b"}]}"#.to_vec();
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.show_dialog(Dialog::Provider, window, cx)
        })
    })?;
    polish::frames(handle, cx, 8).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .provider_kind
        == ProviderKind::Ollama)?);
    let ollama = theme_menus::bounds(handle, "provider-kind-ollama")?;
    let openai = theme_menus::bounds(handle, "provider-kind-openai")?;
    let claude = theme_menus::bounds(handle, "provider-kind-claude")?;
    ensure!(ollama.left() < openai.left() && openai.left() < claude.left());
    for kind in ["provider-kind-openai", "provider-kind-ollama"] {
        let local = kind == "provider-kind-ollama";
        click(handle, kind, cx)?;
        polish::frames(handle, cx, 3).await?;
        ensure!(inspect(handle, entity, cx, |this, _, cx| {
            this.input("provider-name", cx) == if local { "Ollama" } else { "" }
                && this.input("provider-url", cx)
                    == if local { "http://localhost:11434" } else { "" }
                && this.input("provider-key", cx).is_empty()
        })?);
    }
    polish::capture(handle, "provider-defaults", cx)?;
    completed.push("ollama-prefills-editable-name-and-local-url-only");
    fill(handle, entity, "provider-name", "Local models", cx)?;
    fill(handle, entity, "provider-url", &server.address, cx)?;
    refresh(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .provider_picker
            .models
            .len()
            == 3
            && this.provider_picker.loaded)?,
        "models were not loaded and deduplicated"
    );
    polish::capture(handle, "provider-models-light", cx)?;
    click(handle, "provider-model-search-field", cx)?;
    text(handle, "QWEN:32", cx)?;
    polish::frames(handle, cx, 6).await?;
    let rows = handle.update(cx, |_, window, cx| {
        window.render_frame(cx);
        window
            .find_all_by_role(Role::MenuItem)
            .into_iter()
            .filter(|row| row.path().contains(&ElementId::from("provider-model-menu")))
            .collect::<Vec<_>>()
    })?;
    ensure!(
        rows.len() == 1,
        "model search did not narrow to one result: {}",
        rows.len()
    );
    polish::capture(handle, "provider-model-search", cx)?;
    pointer(
        handle,
        rows[0].bounds().center(),
        Modifiers::default(),
        1,
        cx,
    )?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .provider_picker
        .selected
        == "qwen:32b"
        && !this.provider_picker.open)?);
    completed.push("ollama-first-refresh-deduplicates-and-search-selects-one-model");
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "provider saved", |this| {
        this.dialog.is_none() && !this.ai_providers.is_empty()
    })
    .await?;
    let provider = inspect(handle, entity, cx, |this, _, _| {
        this.ai_providers[0].clone()
    })?;
    ensure!(provider.model == "qwen:32b");
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.set_setting("mode", json!("dark"), cx);
            this.edit_provider(provider.clone(), window, cx);
        })
    })?;
    polish::frames(handle, cx, 8).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .provider_picker
        .selected
        == "qwen:32b")?);
    polish::capture(handle, "provider-saved-model-dark", cx)?;
    completed.push("single-model-persists-and-edit-restores-it");

    *server.image.lock().unwrap() = br#"{"models":[]}"#.to_vec();
    refresh(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .provider_picker
        .loaded
        && this.provider_picker.models.is_empty())?);
    polish::capture(handle, "provider-empty-models", cx)?;
    key(handle, "escape", cx)?;
    // 空菜单的 Escape 只关闭菜单；如弹窗也关闭则重新打开草稿。
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            if this.dialog.is_none() {
                this.edit_provider(provider.clone(), window, cx);
            }
        })
    })?;
    *server.image.lock().unwrap() = b"invalid-json".to_vec();
    refresh(handle, entity, cx).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .provider_picker
        .error
        .is_some())?);
    polish::capture(handle, "provider-model-error", cx)?;
    completed.push("empty-list-and-invalid-response-have-visible-localized-feedback");
    fill(handle, entity, "provider-url", "http://127.0.0.1:1", cx)?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .provider_picker
        .selected
        .is_empty()
        && this.provider_picker.models.is_empty())?);
    click(handle, "provider-model-refresh", cx)?;
    click(handle, "dialog-cancel", cx)?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.show_dialog(Dialog::Provider, window, cx)
        })
    })?;
    polish::frames(handle, cx, 20).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .provider_kind
        == ProviderKind::Ollama
        && !this.provider_picker.loading
        && this.provider_picker.error.is_none()
        && this.provider_picker.selected.is_empty())?);
    completed
        .push("changed-service-clears-selection-and-closed-request-cannot-overwrite-new-draft");
    *server.image.lock().unwrap() = br#"{"models":[{"name":"local:only"}]}"#.to_vec();
    fill(handle, entity, "provider-url", &server.address, cx)?;
    refresh(handle, entity, cx).await?;
    ensure!(entity.read_with(cx, |this, _| this.provider_picker.selected == "local:only"));
    click(handle, "dialog-cancel", cx)?;
    completed.push("new-ollama-draft-selects-the-only-available-model");
    Ok(())
}

pub(super) async fn magpie(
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
    polish::frames(handle, cx, 6).await?;
    click(handle, "provider-magpie", cx)?;
    wait(handle, entity, cx, "Magpie discovery and models", |this| {
        !this.provider_picker.loading
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.provider_picker.loaded
            && !this.provider_picker.models.is_empty())?,
        "Magpie models were not loaded"
    );
    polish::capture(handle, "magpie-local-models", cx)?;
    click(handle, "dialog-cancel", cx)?;
    completed.push(
        "magpie-recommended-entry-discovers-local-gateway-and-reads-models-without-inference",
    );
    Ok(())
}
