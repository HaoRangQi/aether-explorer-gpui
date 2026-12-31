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
    for code in ["fr", "ru", "ja", "ko", "de"] {
        plugin_platform::press(
            handle,
            format!("language-install:official.language-{code}"),
            cx,
        )?;
        settings_controls::saved(handle, entity, cx).await?;
    }
    click(handle, "settings-back-to-files", cx)?;
    go(handle, entity, root, cx).await?;
    // 注入激活时读到的首选语言，不修改测试机的系统设置。
    for (locale, expected) in [
        ("de-DE", "Diesen Ordner durchsuchen"),
        ("zh-Hans", "搜索当前目录"),
    ] {
        entity.update(cx, |this, cx| {
            this.settings
                .set("followSystemLanguage", json!(true))
                .unwrap();
            this.refresh_system_language(locale.into(), cx);
        });
        polish::frames(handle, cx, 6).await?;
        ensure!(
            entity.read_with(cx, |this, cx| this
                .search_input
                .read(cx)
                .presentation()
                .placeholder()
                .as_ref()
                == expected),
            "live locale did not reach the search input: {locale}"
        );
    }
    entity.update(cx, |this, cx| {
        this.settings
            .set("followSystemLanguage", json!(false))
            .unwrap();
        this.refresh_system_language("de-DE".into(), cx);
    });
    ensure!(crate::i18n::tr("设置") == "设置");
    completed.push("simulated-system-language-refresh-respects-follow-setting");
    for (language, expected) in [
        ("zh", "复制时遇到同名项目"),
        ("en", "Name conflicts while copying"),
        ("fr", "Conflits de noms lors de la copie"),
        ("ja", "コピー時の名前の競合"),
        ("ko", "복사 중 이름 충돌"),
        ("de", "Namenskonflikte beim Kopieren"),
        ("ru", "Совпадения имён при копировании"),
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
        polish::capture(handle, &format!("copy-conflict-{language}"), cx)?;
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
            "de" => ("Diesen Ordner durchsuchen", "Beide behalten", "Ordner"),
            "ru" => ("Поиск в этой папке", "Сохранить оба", "Папка"),
            "ja" => ("現在のディレクトリを検索", "両方保持", "フォルダ"),
            "ko" => ("현재 디렉토리 검색", "둘 다 유지", "폴더"),
            "en" => ("Search this folder", "Keep both", "Folders"),
            _ => ("搜索当前目录", "保留两者", "文件夹"),
        };
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .t("保留两者", "Keep both"))?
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
    key(handle, "cmd-k", cx)?;
    polish::frames(handle, cx, 5).await?;
    text(handle, "s::Restaurer des fichiers", cx)?;
    polish::frames(handle, cx, 5).await?;
    click(handle, "quick-setting-恢复误删的文件", cx)?;
    polish::frames(handle, cx, 10).await?;
    ensure!(
        entity.read_with(cx, |this, _| this.settings_section == 7
            && this.settings_search.highlighted == Some("恢复误删的文件")
            && this.settings_search.pending.get().is_none())
            && operation_guide::labels(handle, cx)?
                .iter()
                .any(|label| label == "Restaurer des fichiers supprimés"),
        "French query did not reveal the translated guide entry"
    );
    polish::capture(handle, "language-french-guide", cx)?;
    completed.push("localized-quick-search-reveals-the-translated-guide-entry");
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
