use super::*;
use aether_core::ai::ProviderKind;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, "settings", cx)?;
    for code in ["fr", "ru", "ja", "ko"] {
        plugin_platform::press(
            handle,
            format!("language-install:official.language-{code}"),
            cx,
        )?;
        settings_controls::saved(handle, entity, cx).await?;
    }
    click(handle, "settings-back-to-files", cx)?;
    go(handle, entity, root, cx).await?;
    for (language, expected) in [
        ("zh", "文件名已存在"),
        ("en", "File name already exists"),
        ("fr", "Ce nom de fichier existe déjà"),
        ("ja", "ファイル名はすでに存在します"),
        ("ko", "파일 이름이 이미 존재합니다."),
        ("ru", "Файл с таким именем уже существует"),
    ] {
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
        let (search, keep_both, folder) = match language {
            "fr" => (
                "Rechercher dans ce dossier",
                "Conserver les deux",
                "Dossier",
            ),
            "ru" => ("Поиск в этой папке", "Сохранить оба", "Папка"),
            "ja" => ("現在のディレクトリを検索", "両方保持", "フォルダ"),
            "ko" => ("현재 디렉토리 검색", "둘 다 유지", "폴더"),
            "en" => ("Search this folder", "Keep both", "Folders"),
            _ => ("搜索当前目录", "同时保留", "文件夹"),
        };
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .t("同时保留", "Keep both"))?
                == keep_both,
            "unlocalized Keep both action in {language}"
        );
        ensure!(
            inspect(handle, entity, cx, |this, _, cx| {
                this.search_input
                    .read(cx)
                    .presentation()
                    .placeholder()
                    .as_ref()
                    == search
                    && this
                        .tab()
                        .pane()
                        .entries
                        .iter()
                        .find(|entry| entry.is_dir)
                        .is_some_and(|entry| crate::state::projection::kind_label(entry) == folder)
            })?,
            "search placeholder or file kind did not follow {language}"
        );
        polish::capture(handle, &format!("copy-conflict-{language}"), cx)?;
        click(handle, "dialog-cancel", cx)?;
        settings_controls::saved(handle, entity, cx).await?;
        ensure!(std::fs::read_to_string(root.join("alpha.txt"))? == "alpha fixture\n");
    }
    completed.push("real-copy-conflict-follows-current-language-and-keeps-original-file");
    click(handle, "settings", cx)?;
    plugin_platform::press(handle, "language-disable:official.language-ru", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("language")
            == "en"
            && crate::i18n::tr("设置") == "Settings")?,
        "disabling active Russian did not return to English: {:?}",
        inspect(handle, entity, cx, |this, _, _| (
            this.settings.string("language").to_owned(),
            crate::i18n::tr("设置"),
            aether_core::language_plugins::options(&this.settings)
                .iter()
                .map(|p| (p["code"].clone(), p["enabled"].clone()))
                .collect::<Vec<_>>()
        ))?
    );
    plugin_platform::press(handle, "language-enable:official.language-ru", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("language")
            == "en")?,
        "enabling a language unexpectedly selected it"
    );
    click(handle, ("settings-section", 0usize), cx)?;
    category_settings::reveal_setting(handle, 0, "language-use:fr", cx)?;
    click(handle, "language-use:fr", cx)?;
    settings_controls::saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("language")
            == "fr"
            && crate::i18n::tr("设置") == "Paramètres")?,
        "French picker did not apply its messages"
    );
    polish::capture(handle, "language-french-appearance", cx)?;
    completed.push("language-plugins-install-enable-select-and-disable-without-changing-files");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .settings
            .string("language")
            == "fr"
            && crate::i18n::tr("设置") == "Paramètres")?,
        "French plugin selection did not survive restart"
    );
    completed.push("independent-process-restores-language-plugin-and-selected-french-messages");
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
