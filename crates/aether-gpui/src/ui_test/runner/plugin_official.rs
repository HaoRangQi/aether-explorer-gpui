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
];

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "six official packages", |this| {
        this.plugin_workbench.available.len() == 6
    })
    .await?;
    std::fs::write(root.join("stats.txt"), "你好 世界\r\nRust 🦀\n末行")?;
    std::fs::write(root.join("sample.json"), br#"{"answer":42}"#)?;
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
    completed.push("six-catalog-packages-install-with-explicit-enable-and-permissions");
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
    completed.push("five-official-guest-features-return-real-native-result-tables");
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
