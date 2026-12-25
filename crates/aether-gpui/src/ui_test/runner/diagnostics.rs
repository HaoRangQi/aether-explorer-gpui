//! 三次独立启动：空记录和性能开关、未读提示及主动确认、已读后不再打扰。
use super::*;
use aether_platform::{diagnostics as logs, workspace::testing};
use std::{io::Write, os::unix::fs::OpenOptionsExt};

fn copied(handle: AnyWindowHandle, entity: &Entity<Explorer>, cx: &mut AsyncApp) -> Result<String> {
    inspect(handle, entity, cx, |this, _, _| {
        this.native_clipboard.borrow().read_text()
    })??
    .context("diagnostics text was not copied")
}

async fn profile(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<AppPaths> {
    wait(handle, entity, cx, "diagnostics fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let paths = inspect(handle, entity, cx, |this, _, _| this.paths.clone())?;
    ensure!(
        std::env::var_os("AETHER_GPUI_DATA_DIR").as_deref() == Some(paths.data.as_os_str())
            && paths.logs == paths.data.join("logs")
            && paths.logs.symlink_metadata()?.is_dir(),
        "requires an isolated log directory"
    );
    Ok(paths)
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let paths = profile(handle, entity, cx).await?;
    ensure!(
        logs::read_latest_crash(&paths)?.is_none()
            && !plugin_rows::present(handle, "acknowledge-crash", cx)?,
        "requires a fresh profile"
    );
    ensure!(!plugin_rows::present(handle, "performance-status", cx)?);
    for enabled in [true, false] {
        click(handle, "settings", cx)?;
        category_settings::select_section(handle, entity, 5, cx).await?;
        category_settings::reveal_setting(handle, 5, "enableDevTools", cx)?;
        click(handle, "enableDevTools", cx)?;
        settings_controls::saved(handle, entity, cx).await?;
        click(handle, "settings-back-to-files", cx)?;
        ensure!(
            plugin_rows::present(handle, "performance-status", cx)? == enabled,
            "performance status ignored its setting"
        );
        if enabled {
            polish::capture(handle, "performance-status", cx)?;
        }
    }
    completed.push("performance-switch-controls-live-file-status");
    click(handle, "settings", cx)?;
    category_settings::select_section(handle, entity, 5, cx).await?;
    category_settings::reveal_setting(handle, 5, "enableDevTools", cx)?;
    click(handle, "read-latest-crash", cx)?;
    let deadline = Instant::now() + Duration::from_secs(6);
    while !plugin_rows::present(handle, "no-crash-record", cx)? {
        ensure!(
            Instant::now() < deadline,
            "missing empty crash record state"
        );
        polish::frames(handle, cx, 1).await?;
    }
    ensure!(!plugin_rows::present(handle, "copy-crash", cx)?);
    polish::capture(handle, "diagnostics-empty", cx)?;
    completed.push("no-startup-notice-and-explicit-empty-state");

    testing::capture_open();
    for (index, id) in ["open-logs", "open-profile"].into_iter().enumerate() {
        click(handle, id, cx)?;
        wait(handle, entity, cx, id, |_| {
            testing::open_launches().len() == index + 1
        })
        .await?;
    }
    let opened = testing::open_launches();
    testing::stop_open_capture();
    ensure!(
        opened == [paths.logs.clone(), paths.data.clone()],
        "opened the wrong profile folders"
    );
    click(handle, "copy-diagnostics", cx)?;
    let report = copied(handle, entity, cx)?;
    ensure!(
        report.contains(&format!(
            "Database schema: {}",
            aether_core::storage::DATABASE_SCHEMA_VERSION
        )) && !report.contains('/')
            && !report.contains("panic"),
        "unexpected support report fields"
    );
    completed
        .push("profile-directories-captured-at-workspace-boundary-and-support-report-read-back");

    // 不覆盖既有文件，不制造真实崩溃；平台子进程测试另行覆盖 panic hook。
    let mut log = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(paths.logs.join("panic.log"))?;
    writeln!(
        log,
        "{}",
        json!({"record_id":"4b1c0278-17c8-48a9-b1fd-941ab36c4e82", "occurred_at_unix_seconds":1766000000_u64, "version":env!("CARGO_PKG_VERSION"),"source":"fixture.rs","line":27,"column":1})
    )?;
    ensure!(logs::take_previous_crash(&paths)?.is_some());
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    seen: bool,
    cx: &mut AsyncApp,
) -> Result<()> {
    let paths = profile(handle, entity, cx).await?;
    let record = logs::read_latest_crash(&paths)?.context("run diagnostics first")?;
    ensure!(record.message.contains("fixture.rs:27:1"));
    if seen {
        ensure!(
            logs::take_previous_crash(&paths)?.is_none()
                && !plugin_rows::present(handle, "acknowledge-crash", cx)?
        );
        completed.push("acknowledged-crash-does-not-repeat-on-next-launch");
        return Ok(());
    }
    polish::capture(handle, "diagnostics-unread", cx)?;
    click(handle, "view-startup-crash", cx)?;
    polish::frames(handle, cx, 12).await?;
    ensure!(inspect(handle, entity, cx, |this, _, _| this.page
        == Page::Settings
        && this.settings_section == 5)?);
    polish::capture(handle, "diagnostics-crash", cx)?;
    click(handle, "copy-crash", cx)?;
    let text = copied(handle, entity, cx)?;
    ensure!(text == record.message && !text.contains(&record.record_id) && !text.contains('/'));
    ensure!(
        logs::take_previous_crash(&paths)?.is_some(),
        "opening the report marked it read"
    );
    click(handle, "acknowledge-crash", cx)?;
    wait(handle, entity, cx, "explicit acknowledgement", |_| {
        logs::take_previous_crash(&paths).is_ok_and(|notice| notice.is_none())
    })
    .await?;
    completed.push("startup-crash-opens-copyable-sanitized-report-and-requires-acknowledgement");
    Ok(())
}
