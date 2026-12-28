use super::{
    plugin_platform::{idle, press, result},
    *,
};

const IDS: &[&str] = &[
    "example.checksum",
    "example.data-preview",
    "example.selection-report",
    "example.text-analysis",
    "example.file-compare",
    "example.archive-preview",
    "example.image-info",
    "example.zip-archive",
    "example.refraction",
    "example.ai-codec",
    "example.remote-visibility",
];

pub(super) async fn codec(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let path = PathBuf::from(
        std::env::var_os("AETHER_AI_CODEC_PACKAGE").context("Set AETHER_AI_CODEC_PACKAGE")?,
    );
    wait(handle, entity, cx, "AI codec fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1100.), px(800.))))?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    press(handle, "plugin-category:mine", cx)?;
    aether_platform::dialogs::testing::select_files_on_next_open(vec![path.clone()]);
    press(handle, "plugin-install", cx)?;
    wait(handle, entity, cx, "AI data access review", |this| {
        this.dialog == Some(Dialog::PluginReview)
    })
    .await?;
    polish::capture(handle, "ai-codec-data-access-review", cx)?;
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .registry
            .installed
            .is_empty())?,
        "Cancelled codec review changed the registry"
    );
    completed.push("cancelled-ai-codec-review-keeps-registry-unchanged");
    plugin_platform::install_local(handle, entity, path, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .registry
            .installed
            .iter()
            .any(|p| p.manifest.id == "example.ai-codec"
                && p.enabled
                && p.granted
                    == [
                        aether_plugin_protocol::Capability::AiRequestsAdapt
                    ]))?,
        "Reviewed codec did not enable with exact data access"
    );
    completed.push("reviewed-ai-codec-installs-and-enables-with-exact-permission");
    click(handle, "dismiss-notice", cx)?;
    press(handle, "plugin-category:mine", cx)?;
    press(handle, "code-disable:example.ai-codec", cx)?;
    idle(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this
            .plugin_workbench
            .registry
            .installed[0]
            .enabled)?,
        "Codec disable did not apply"
    );
    completed.push("reviewed-ai-codec-disable-is-applied-through-plugin-workbench");
    polish::capture(handle, "ai-codec-disabled", cx)?;
    Ok(())
}

pub(super) fn select_files(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    files: &[&str],
    cx: &mut AsyncApp,
) -> Result<()> {
    let selected = |cx: &mut AsyncApp| {
        inspect(handle, entity, cx, |this, _, _| {
            this.selected()
                .into_iter()
                .map(|entry| entry.display_name)
                .collect::<Vec<_>>()
        })
    };
    let before = selected(cx)?;
    let pane = inspect(handle, entity, cx, |this, _, _| this.tab().active_pane())?;
    // 普通单击只移动焦点；只切换有差异的复选框，保留重复运行时的选区。
    for name in before
        .iter()
        .map(String::as_str)
        .filter(|s| !files.contains(s))
        .chain(
            files
                .iter()
                .copied()
                .filter(|s| !before.iter().any(|n| n == s)),
        )
    {
        let id = list_columns::check_id(handle, entity, pane, Some(name), cx)?;
        ensure!(
            plugin_rows::present(handle, &id, cx)?,
            "Checkbox not rendered for {name}"
        );
        click(handle, id, cx)?;
    }
    let actual = selected(cx)?;
    ensure!(
        actual.len() == files.len() && actual.iter().all(|s| files.contains(&s.as_str())),
        "Expected plugin input {files:?}, got {actual:?}"
    );
    Ok(())
}

pub(super) async fn open_material_menu(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    // 只向隐藏窗口内的 Material 菜单派发事件，绝不打开系统弹出菜单。
    let bounds = inspect(handle, entity, cx, |this, _, _| {
        if this.settings.bool("useSystemContextMenu") {
            return None;
        }
        let entry = this.selected().pop()?;
        this.pointer
            .rows
            .borrow()
            .get(&(this.tab().pane().id, entry.key))
            .copied()
    })?
    .context("Expected a rendered file row with the Material menu enabled")?;
    open_with::right_click_at(handle, bounds, cx).await
}

async fn run_from_file_menu(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let before = inspect(handle, entity, cx, |this, _, _| {
        this.plugin_workbench.owned_tasks.len()
    })?;
    select_files(handle, entity, &["alpha.txt"], cx)?;
    open_material_menu(handle, entity, cx).await?;
    ensure!(
        !plugin_rows::present(
            handle,
            "file-plugin-command:example.data-preview:preview-data",
            cx
        )?,
        "CSV command leaked onto TXT"
    );
    let id = "file-plugin-command:example.selection-report:selection-report";
    ensure!(
        plugin_rows::present(handle, id, cx)?,
        "Missing selection report in file menu"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .plugin_workbench
            .owned_tasks
            .len()
            == before)?,
        "Opening the file menu submitted a plugin task"
    );
    polish::capture(handle, "official-file-menu", cx)?;
    click(handle, id, cx)?;
    result(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let state = &this.plugin_workbench;
            state.result_open
                && state.owned_tasks.len() == before + 1
                && state.table.as_ref().is_some_and(|table| {
                    table.complete
                        && table.rows.len() == 2
                        && table.rows[0]
                            .cells
                            .first()
                            .is_some_and(|name| name == "alpha.txt")
                        && table.rows[1].cells.get(3).is_some_and(|count| count == "1")
                })
        })?,
        "File menu did not run one selection report for alpha.txt"
    );
    plugin_platform::back_to_files(handle, entity, cx).await
}

pub(super) async fn install_packages(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    ids: &[&str],
    cx: &mut AsyncApp,
) -> Result<()> {
    for id in ids {
        press(handle, format!("code-install:{id}"), cx)?;
        idle(handle, entity, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| {
                this.plugin_workbench.registry.installed.iter().any(|p| {
                    p.manifest.id == *id && p.enabled && p.granted == p.manifest.capabilities
                })
            })?,
            "confirmed installation did not enable {id} with reviewed permissions"
        );
        click(handle, "dismiss-notice", cx)?;
    }
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "official package catalog", |this| {
        this.plugin_workbench.available.len() == IDS.len()
    })
    .await?;
    std::fs::write(root.join("stats.txt"), "你好 世界\r\nRust 🦀\n末行")?;
    std::fs::write(root.join("sample.json"), br#"{"answer":42}"#)?;
    std::fs::write(
        root.join("Excel.csv"),
        "\u{feff}\"名称\",\"value\"\r\n\"甲\",\"a,b\"\r\n",
    )?;
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(13, 7).write_to(&mut png, image::ImageFormat::Png)?;
    std::fs::write(root.join("sample.png"), png.into_inner())?;
    std::fs::write(root.join("bad-image.png"), b"not a PNG")?;
    std::fs::write(root.join("compare-a.bin"), [1, 2])?;
    std::fs::write(root.join("compare-b.bin"), [1, 9, 3])?;
    let zip_hex = "504b03041400000000007556865d86a6103605000000050000000900000068656c6c6f2e74787468656c6c6f504b010214031400000000007556865d86a61036050000000500000009000000000000000000000080010000000068656c6c6f2e747874504b05060000000001000100370000002c0000000000";
    let zip = (0..zip_hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&zip_hex[i..i + 2], 16).unwrap())
        .collect::<Vec<_>>();
    std::fs::write(root.join("sample.zip"), &zip)?;
    go(handle, entity, root, cx).await?;
    handle.update(cx, |_, window, _| window.resize(size(px(1250.), px(850.))))?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    install_packages(handle, entity, IDS, cx).await?;
    completed.push("eleven-catalog-packages-install-and-enable-in-one-permission-review");
    if let Some(previous) = std::env::var_os("AETHER_PREVIOUS_DATA_PREVIEW_PACKAGE") {
        entity.update(cx, |this, cx| {
            this.install_code_plugin_path(
                PathBuf::from(previous),
                aether_core::plugins::PluginSource::Local,
                cx,
            );
        });
        idle(handle, entity, cx).await?;
        click(handle, "dismiss-notice", cx)?;
        press(handle, "plugin-category:mine", cx)?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| {
                this.plugin_workbench.registry.installed.iter().any(|p| {
                    p.manifest.id == "example.data-preview"
                        && p.manifest.version == "0.1.0"
                        && p.enabled
                        && !p.granted.is_empty()
                })
            })?,
            "previous package fixture did not enable version 0.1.0"
        );
        press(handle, "plugin-category:official", cx)?;
        category_settings::reveal_setting(handle, 8, "code-install:example.data-preview", cx)?;
        polish::capture(handle, "official-bundled-version-offer", cx)?;
        click(handle, "code-install:example.data-preview", cx)?;
        idle(handle, entity, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| {
                this.plugin_workbench.registry.installed.iter().any(|p| {
                    p.manifest.id == "example.data-preview"
                        && p.manifest.version == "0.1.2"
                        && p.source == aether_core::plugins::PluginSource::Official
                        && p.enabled
                        && p.granted == p.manifest.capabilities
                        && p.previous
                            .as_ref()
                            .is_some_and(|old| old.manifest.version == "0.1.0")
                })
            })?,
            "bundled replacement must use newly reviewed permissions and retain rollback"
        );
        click(handle, "dismiss-notice", cx)?;
        completed.push("older-local-package-has-manual-bundled-replacement-and-requires-new-grant");
    }
    polish::capture(handle, "official-plugin-catalog", cx)?;
    click(handle, "settings-back-to-files", cx)?;
    run_from_file_menu(handle, entity, cx).await?;
    completed.push("file-menu-runs-selection-report-only-on-click");
    for (file, command, title) in [
        ("alpha.txt", "example.checksum:calculate", "SHA-256"),
        (
            "alpha.txt",
            "example.selection-report:selection-report",
            "选区报告",
        ),
        (
            "stats.txt",
            "example.text-analysis:analyze-text",
            "Text statistics",
        ),
        (
            "sample.json",
            "example.data-preview:preview-data",
            "数据预览",
        ),
        (
            "sample.zip",
            "example.archive-preview:list-archive",
            "ZIP 目录预览",
        ),
        (
            "sample.png",
            "example.image-info:inspect-images",
            "Image information",
        ),
        ("Excel.csv", "example.data-preview:preview-data", "BOM CSV"),
    ] {
        select_files(handle, entity, &[file], cx)?;
        plugin_platform::open_commands(handle, entity, cx).await?;
        if file == "alpha.txt" {
            for id in [
                "example.data-preview:preview-data",
                "example.file-compare:compare-files",
                "example.archive-preview:list-archive",
            ] {
                ensure!(
                    !plugin_rows::present(handle, &format!("plugin-command:{id}"), cx)?,
                    "{id} was offered for one TXT file"
                );
            }
        }
        click(handle, format!("plugin-command:{command}"), cx)?;
        result(handle, entity, cx).await?;
        let table = inspect(handle, entity, cx, |this, _, _| {
            this.plugin_workbench.table.clone()
        })?
        .context("plugin result table missing")?;
        ensure!(
            table.complete && !table.rows.is_empty(),
            "{title} returned no complete rows"
        );
        match file {
            "stats.txt" => {
                ensure!(table.rows[0].cells[1..] == ["31", "16", "5", "3", "1", "1", "OK"])
            }
            "sample.zip" => {
                ensure!(table.rows[0].cells[0] == "hello.txt" && table.rows[0].cells[2] == "5")
            }
            "sample.png" => {
                ensure!(table.rows[0].cells[1..5] == ["PNG", "13", "7", "91"]);
                ensure!(table.rows[0].cells[6] == "OK");
                for column in 0..7 {
                    let heading = theme_menus::bounds(handle, format!("plugin-heading:{column}"))?;
                    ensure!(
                        heading.size.width >= px(70.),
                        "image header {column} leaves too little label space: {:?}",
                        heading.size.width
                    );
                }
                polish::capture(handle, "official-image-information", cx)?;
            }
            "Excel.csv" => {
                ensure!(table.columns[0].title == "名称" && table.rows[0].cells == ["甲", "a,b"]);
                polish::capture(handle, "official-bom-csv", cx)?;
            }
            _ => {}
        }
        if file == "stats.txt" {
            polish::capture(handle, "official-text-statistics", cx)?;
            let first = theme_menus::bounds(handle, "plugin-cell:0:0")?;
            zoom::scroll(
                handle,
                first.center(),
                ScrollDelta::Pixels(point(px(-10000.), px(0.))),
                false,
                cx,
            )?;
            polish::frames(handle, cx, 3).await?;
            let last = theme_menus::bounds(handle, "plugin-cell:0:7")?;
            let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
            ensure!(
                last.right() <= viewport.width,
                "horizontal scrolling cannot reveal the final text-statistics column"
            );
            polish::capture(handle, "official-text-statistics-last-column", cx)?;
        }
        if file == "sample.zip" {
            polish::capture(handle, "official-zip-preview", cx)?;
        }
        plugin_platform::back_to_files(handle, entity, cx).await?;
    }
    completed.push("seven-single-file-runs-include-image-headers-and-excel-bom-csv");
    select_files(handle, entity, &["bad-image.png", "sample.png"], cx)?;
    plugin_platform::open_commands(handle, entity, cx).await?;
    click(
        handle,
        "plugin-command:example.image-info:inspect-images",
        cx,
    )?;
    result(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let table = this.plugin_workbench.table.as_ref().unwrap();
            table.rows.len() == 2
                && table.rows.iter().any(|r| r.cells[6] == "OK")
                && table.rows.iter().any(|r| r.cells[6].contains("Failed:"))
        })?,
        "invalid image suppressed the valid selected image"
    );
    completed.push("mixed-invalid-and-valid-images-retain-independent-row-results");
    plugin_platform::back_to_files(handle, entity, cx).await?;
    select_files(handle, entity, &["sample.png"], cx)?;
    if !inspect(handle, entity, cx, |this, _, _| this.show_preview)? {
        key(handle, "cmd-i", cx)?;
    }
    click(handle, "plugin-prefer:example.image-info:image-details", cx)?;
    idle(handle, entity, cx).await?;
    wait(handle, entity, cx, "image preview preference", |this| {
        let state = &this.plugin_workbench;
        let choice = match state.profiles.active_profile() {
            Some(profile) => profile
                .preferences
                .previews
                .get("png")
                .and_then(Option::as_deref),
            None => state.registry.preferred_preview("png"),
        };
        choice == Some("example.image-info:image-details")
    })
    .await?;
    click(handle, "plugin-preview-open", cx)?;
    result(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.plugin_workbench
                .table
                .as_ref()
                .is_some_and(|t| t.rows.len() == 1 && t.rows[0].cells[6] == "OK")
        })?,
        "image preview preference did not consume the SDK guest"
    );
    completed.push("image-preview-provider-runs-again-after-invalid-input");
    plugin_platform::back_to_files(handle, entity, cx).await?;
    select_files(handle, entity, &["compare-a.bin", "compare-b.bin"], cx)?;
    plugin_platform::open_commands(handle, entity, cx).await?;
    click(
        handle,
        "plugin-command:example.file-compare:compare-files",
        cx,
    )?;
    result(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let table = this.plugin_workbench.table.as_ref().unwrap();
            table.rows[0].cells[2..] == ["2", "3", "Different", "1"]
        })?,
        "two-file compare did not report the first difference"
    );
    polish::capture(handle, "official-file-comparison", cx)?;
    let last = theme_menus::bounds(handle, "plugin-cell:0:5")?;
    let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
    ensure!(
        last.right() <= viewport.width,
        "comparison result is hidden outside the initial viewport"
    );
    completed.push("two-selected-files-run-independent-byte-comparison");
    plugin_platform::back_to_files(handle, entity, cx).await?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    for id in IDS {
        press(handle, format!("code-disable:{id}"), cx)?;
        idle(handle, entity, cx).await?;
        ensure!(!super::plugin_rows::present(
            handle,
            &format!("code-uninstall:{id}"),
            cx
        )?);
    }
    ensure!(inspect(handle, entity, cx, |this, _, _| {
        let installed = &this.plugin_workbench.registry.installed;
        installed.len() == IDS.len() && installed.iter().all(|p| !p.enabled && p.granted.is_empty())
    })?);
    click(handle, "settings-back-to-files", cx)?;
    plugin_platform::open_commands(handle, entity, cx).await?;
    draw(handle, cx)?;
    let enabled = inspect(handle, entity, cx, |this, _, _| {
        this.plugin_workbench
            .registry
            .installed
            .iter()
            .filter(|p| p.enabled)
            .count()
    })?;
    ensure!(enabled == 0 && std::fs::read(root.join("sample.zip"))? == zip);
    completed.push(
        "all-official-code-plugins-disable-revoke-and-retain-installation-with-browsing-usable",
    );
    Ok(())
}
