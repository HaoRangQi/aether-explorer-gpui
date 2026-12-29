//! 恢复窗口不创建 AppServices、不读取插件翻译、不启动宿主和历史清理。
use super::*;
use crate::i18n::text;
use aether_core::storage::PluginRepair;
use gpui_kit_material::prelude::*;

enum Recovery {
    Review(PluginRepair),
    Saving,
    Saved(PathBuf),
    Failed(aether_core::AppErrorKind),
}

impl Recovery {
    fn confirm(&mut self, cx: &mut Context<Self>) {
        if !matches!(self, Self::Review(_)) {
            return;
        }
        let Self::Review(plan) = std::mem::replace(self, Self::Saving) else {
            unreachable!()
        };
        cx.notify();
        cx.spawn(async move |entity, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { plan.confirm() })
                .await;
            let _ = entity.update(cx, |this, cx| {
                *this = match result {
                    Ok(path) => Self::Saved(path),
                    Err(error) => Self::Failed(error.kind),
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn message(&self) -> (String, String) {
        match self {
            Self::Review(plan) => {
                let domain = match plan.field() {
                    "menuPlugins" => text(
                        "菜单插件和系统菜单开关",
                        "menu plugins and the system menu switch",
                    ),
                    "languageOptions" => text(
                        "语言包列表和不可用的语言选择",
                        "language packs and unavailable language selections",
                    ),
                    "plugins" => text("侧栏插件和布局", "sidebar plugins and layouts"),
                    "themePlugins" => text("主题插件", "theme plugins"),
                    "materialPlugins" => text("材质插件", "material plugins"),
                    "finderPlugins" => text(
                        "访达插件设置（不更改系统注册）",
                        "Finder preferences (not system registration)",
                    ),
                    "skinPlugins" => text("界面皮肤", "skins"),
                    "iconPlugins" => text("图标插件", "icon plugins"),
                    name => name.to_owned(),
                };
                (
                    text("插件配置阻止了启动", "Plugin settings prevent startup"),
                    text(
                        "将先备份整个数据库，再仅重置{domain}。其他设置和文件不会更改。取消并退出将保留原配置。",
                        "Aether will back up the database, then reset only {domain}. Other settings and files stay unchanged. Cancel to quit without changes.",
                    )
                    .replace("{domain}", &domain),
                )
            }
            Self::Saving => (
                text("正在备份并重置", "Backing up and resetting"),
                text("请稍候…", "Please wait…"),
            ),
            Self::Saved(path) => (
                text(
                    "配置已重置，请重新打开 Aether",
                    "Settings reset. Reopen Aether.",
                ),
                format!(
                    "{}\n{}",
                    text("原数据库已备份至：", "Original database backup:"),
                    path.display()
                ),
            ),
            Self::Failed(kind) => (
                text("无法重置配置", "Could not reset settings"),
                if *kind == aether_core::AppErrorKind::Conflict {
                    text(
                        "配置已变化，请重新打开 Aether 核对后再试。",
                        "Settings changed. Reopen Aether and review them again.",
                    )
                } else {
                    text(
                        "请检查磁盘空间和数据库的读写权限，退出后重试。",
                        "Check free disk space and database permissions, then quit and retry.",
                    )
                },
            ),
        }
    }
}

impl Render for Recovery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (title, detail) = self.message();
        let review = matches!(self, Self::Review(_));
        let exit = if review {
            text("取消并退出", "Cancel and quit")
        } else {
            text("退出", "Quit")
        };
        let reset = text("备份并重置", "Back up and reset");
        div()
            .size_full()
            .flex()
            .flex_col()
            .p_6()
            .gap_3()
            .bg(color(ColorRole::SURFACE))
            .text_color(color(ColorRole::ON_SURFACE))
            .child(div().text_size(px(21.)).child(title))
            .child(
                div()
                    .id("recovery-detail")
                    .flex_1()
                    .overflow_y_scroll()
                    .text_size(px(15.))
                    .line_height(px(23.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(detail),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(crate::ui_test::probe(
                        "recovery-exit",
                        MaterialButton::new("recovery-exit")
                            .variant(ButtonVariant::Text)
                            .accessibility_label(SharedString::from(exit.clone()))
                            .child(exit)
                            .disabled(matches!(self, Self::Saving))
                            .on_click(|_, _, cx| cx.quit()),
                    ))
                    .when(review, |row| {
                        row.child(crate::ui_test::probe(
                            "recovery-reset",
                            MaterialButton::new("recovery-reset")
                                .variant(ButtonVariant::Filled)
                                .accessibility_label(SharedString::from(reset.clone()))
                                .child(reset)
                                .on_click(cx.listener(|this, _, _, cx| this.confirm(cx))),
                        ))
                    }),
            )
    }
}

pub(super) fn run(plan: PluginRepair) -> anyhow::Result<()> {
    #[cfg(feature = "visual-test")]
    if argument_value("--ui-smoke").is_some()
        && !matches!(
            std::env::var("AETHER_UI_SCENARIO").as_deref(),
            Ok("plugin-startup-cancel" | "plugin-startup-repair")
        )
    {
        anyhow::bail!("Startup requires review of {}", plan.field());
    }
    gpui_kit::application()
        .with_assets(Assets::new())
        .run(move |cx| {
            if workspace::preferred_languages()
                .ok()
                .and_then(|v| v.into_iter().next())
                .is_some_and(|lang| !lang.starts_with("zh"))
            {
                crate::i18n::set_language(Language::English);
            }
            gpui_kit::init(cx);
            gpui_kit_material::init(cx);
            theme::init(theme::DEFAULT_SEED, false, None, cx);
            let size = size(px(540.), px(260.));
            let show = !crate::ui_test::is_running_smoke();
            let result = crate::ui_test::open_window(
                WindowOptions {
                    show,
                    focus: show,
                    window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size, cx))),
                    window_min_size: Some(size),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Aether Explorer".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                cx,
                move |_, cx| cx.new(|_| Recovery::Review(plan)),
            );
            match result {
                Err(error) => {
                    eprintln!("Cannot open recovery window: {error}");
                    cx.quit();
                }
                Ok((_handle, _entity)) => {
                    cx.on_window_closed(|cx, _| cx.quit()).detach();
                    if show {
                        cx.activate(true);
                    }
                    #[cfg(all(feature = "visual-test", target_os = "macos"))]
                    if let Some(path) = argument_value("--ui-smoke") {
                        smoke(_handle, _entity, path.into(), cx);
                    }
                }
            }
        });
    Ok(())
}

#[cfg(all(feature = "visual-test", target_os = "macos"))]
fn smoke(handle: AnyWindowHandle, entity: Entity<Recovery>, output: PathBuf, cx: &mut App) {
    cx.spawn(async move |cx| {
        let result = exercise_recovery(handle, entity, &output, cx).await;
        let report = serde_json::json!({
            "passed": result.is_ok(),
            "error": result.err().map(|err| err.to_string()),
        });
        if let Err(error) = std::fs::write(output, report.to_string()) {
            eprintln!("Cannot write recovery test result: {error}");
        }
        cx.update(|cx| cx.quit());
    })
    .detach();
}

#[cfg(all(feature = "visual-test", target_os = "macos"))]
async fn exercise_recovery(
    handle: AnyWindowHandle,
    entity: Entity<Recovery>,
    output: &std::path::Path,
    cx: &mut AsyncApp,
) -> anyhow::Result<()> {
    use crate::ui_test::runner::click;
    use std::time::{Duration, Instant};

    let root = PathBuf::from(std::env::var("AETHER_GPUI_DATA_DIR")?).canonicalize()?;
    anyhow::ensure!(
        root.starts_with(std::env::temp_dir().canonicalize()?)
            && root.file_name() == Some("plugin-startup-fixture".as_ref()),
        "Use an isolated temporary recovery fixture"
    );
    let capture = |cx: &mut AsyncApp, extension: &str| -> anyhow::Result<()> {
        handle
            .update(cx, |_, window, cx| {
                window.draw(cx).clear(cx);
                window.render_to_image()
            })??
            .save(output.with_extension(extension))?;
        Ok(())
    };
    capture(cx, "png")?;
    if std::env::var("AETHER_UI_SCENARIO").as_deref() == Ok("plugin-startup-repair") {
        click(handle, "recovery-reset", cx)?;
        let start = Instant::now();
        while entity.read_with(cx, |state, _| matches!(state, Recovery::Saving)) {
            anyhow::ensure!(start.elapsed().as_secs() < 10, "Recovery timeout");
            cx.background_executor()
                .timer(Duration::from_millis(30))
                .await;
        }
        anyhow::ensure!(
            entity.read_with(cx, |state, _| matches!(state, Recovery::Saved(_))),
            "Recovery failed"
        );
        capture(cx, "saved.png")?;
    }
    click(handle, "recovery-exit", cx)
}
