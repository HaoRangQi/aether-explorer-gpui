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
];

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "seven official packages", |this| {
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
    for id in IDS {
        press(handle, format!("code-install:{id}"), cx)?;
        idle(handle, entity, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| {
                this.plugin_workbench
                    .registry
                    .installed
                    .iter()
                    .any(|p| p.manifest.id == *id && !p.enabled && p.granted.is_empty())
            })?,
            "official source implicitly granted access to {id}"
        );
        click(handle, "dismiss-notice", cx)?;
        press(handle, format!("code-enable:{id}"), cx)?;
        idle(handle, entity, cx).await?;
    }
    completed.push("seven-catalog-packages-install-with-explicit-enable-and-permissions");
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
        press(handle, "code-enable:example.data-preview", cx)?;
        idle(handle, entity, cx).await?;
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
                        && p.manifest.version == "0.1.1"
                        && p.source == aether_core::plugins::PluginSource::Official
                        && !p.enabled
                        && p.granted.is_empty()
                        && p.previous
                            .as_ref()
                            .is_some_and(|old| old.manifest.version == "0.1.0")
                })
            })?,
            "bundled replacement must clear enablement and permissions and retain rollback"
        );
        click(handle, "dismiss-notice", cx)?;
        press(handle, "code-enable:example.data-preview", cx)?;
        idle(handle, entity, cx).await?;
        completed.push("older-local-package-has-manual-bundled-replacement-and-requires-new-grant");
    }
    polish::capture(handle, "official-plugin-catalog", cx)?;
    click(handle, "settings-back-to-files", cx)?;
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
        row(handle, entity, file, Modifiers::default(), 1, cx)?;
        click(handle, "plugin-commands", cx)?;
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
        click(handle, "plugin-back", cx)?;
    }
    completed.push("seven-single-file-runs-include-image-headers-and-excel-bom-csv");
    row(handle, entity, "bad-image.png", Modifiers::default(), 1, cx)?;
    row(
        handle,
        entity,
        "sample.png",
        Modifiers {
            platform: true,
            ..Default::default()
        },
        1,
        cx,
    )?;
    click(handle, "plugin-commands", cx)?;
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
    click(handle, "plugin-back", cx)?;
    row(handle, entity, "sample.png", Modifiers::default(), 1, cx)?;
    if !inspect(handle, entity, cx, |this, _, _| this.show_preview)? {
        key(handle, "cmd-i", cx)?;
    }
    click(handle, "plugin-prefer:example.image-info:image-details", cx)?;
    idle(handle, entity, cx).await?;
    wait(handle, entity, cx, "image preview preference", |this| {
        this.plugin_workbench.registry.preferred_preview("png")
            == Some("example.image-info:image-details")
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
    click(handle, "plugin-back", cx)?;
    row(handle, entity, "compare-a.bin", Modifiers::default(), 1, cx)?;
    row(
        handle,
        entity,
        "compare-b.bin",
        Modifiers {
            platform: true,
            ..Default::default()
        },
        1,
        cx,
    )?;
    click(handle, "plugin-commands", cx)?;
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
    click(handle, "plugin-back", cx)?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 8usize), cx)?;
    for id in IDS {
        press(handle, format!("code-disable:{id}"), cx)?;
        idle(handle, entity, cx).await?;
        press(handle, format!("code-uninstall:{id}"), cx)?;
        idle(handle, entity, cx).await?;
    }
    ensure!(inspect(handle, entity, cx, |this, _, _| this
        .plugin_workbench
        .registry
        .installed
        .is_empty())?);
    click(handle, "settings-back-to-files", cx)?;
    click(handle, "plugin-commands", cx)?;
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
    completed.push("all-code-plugins-disable-uninstall-and-browsing-remains-usable");
    Ok(())
}
