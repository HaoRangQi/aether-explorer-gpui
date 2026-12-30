//! 试用只改变当前窗口；任务由试用会话持有，替换、取消或关闭窗口即停止轮询。
use super::{icon, skin::Appearance};
use crate::{app::Explorer, state::Page, ui_test::probe};
use aether_core::skin_plugins::{MAX_BYTES, SkinPackage, SkinRegistry};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
use std::{
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};

mod studio;
enum Session {
    File { _watch: Task<()> },
    Studio(Box<studio::Draft>),
}
pub(crate) struct SkinTrial {
    base: Option<serde_json::Value>,
    candidate: Option<SkinRegistry>,
    pub(crate) error: Option<String>,
    session: Session,
}

fn read_sample(path: &Path) -> Result<Vec<u8>, String> {
    let metadata = std::fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !metadata.is_file() {
        return Err("Expected a regular JSON file".into());
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take((MAX_BYTES + 1) as u64).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    Ok(bytes)
}

impl Explorer {
    pub(crate) fn current_appearance(&mut self) -> Appearance {
        if let Some(trial) = &self.skin_trial {
            if trial.base.as_ref() != self.settings.values.get("skinPlugins") {
                self.skin_trial = None;
            } else if let Some(registry) = &trial.candidate {
                return Appearance::from_registry(&self.settings, registry);
            }
        }
        Appearance::new(&self.settings)
    }

    pub(super) fn choose_skin_trial(&mut self, cx: &mut Context<Self>) {
        self.native_dialog(
            aether_platform::dialogs::choose_files(false, &["json"]),
            cx,
            |this, result, cx| match result {
                Ok(paths) => {
                    if let Some(path) = paths.into_iter().next() {
                        this.start_skin_trial(path, cx);
                    }
                }
                Err(error) => this.error = Some(crate::i18n::display_error(error)),
            },
        );
    }

    pub(crate) fn start_skin_trial(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.reconcile_settings_draft(cx) {
            return;
        }
        let runtime = self.services.clone();
        let watch = cx.spawn(async move |this, cx| {
            let mut previous = None;
            loop {
                let source = path.clone();
                let sample = runtime
                    .runtime
                    .spawn_blocking(move || read_sample(&source))
                    .await
                    .unwrap_or_else(|e| Err(e.to_string()));
                if previous.as_ref() != Some(&sample) {
                    if this
                        .update(cx, |this, cx| {
                            this.update_skin_trial(&sample, cx);
                        })
                        .is_err()
                    {
                        break;
                    }
                    previous = Some(sample);
                }
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
            }
        });
        self.skin_trial = Some(SkinTrial {
            base: self.settings.values.get("skinPlugins").cloned(),
            candidate: None,
            error: None,
            session: Session::File { _watch: watch },
        });
        if self.page == Page::Settings {
            self.page = if self.tab().home {
                Page::Home
            } else {
                Page::Files
            };
        }
        self.apply_theme(cx);
    }

    fn update_skin_trial(&mut self, sample: &Result<Vec<u8>, String>, cx: &mut Context<Self>) {
        let Some(trial) = self.skin_trial.as_mut() else {
            return;
        };
        let next = (|| {
            let bytes = sample.as_ref().map_err(Clone::clone)?;
            let package = SkinPackage::parse(bytes).map_err(|e| e.detail)?;
            if let Some(last) = &trial.candidate
                && package.id != last.current().id
            {
                return Err("Package ID changed. Start a new preview.".to_owned());
            }
            let mut registry = SkinRegistry::from_settings(&self.settings);
            registry.install(bytes).map_err(|e| e.detail)?;
            registry.select(&package.id).map_err(|e| e.detail)?;
            Ok(registry)
        })();
        match next {
            Ok(next) => {
                trial.error = None;
                trial.candidate = Some(next);
                self.apply_theme(cx);
            }
            Err(error) => {
                trial.error = Some(error);
                cx.notify();
            }
        }
    }

    fn finish_skin_trial(&mut self, apply: bool, cx: &mut Context<Self>) {
        if apply && self.reconcile_settings_draft(cx) {
            return;
        }
        let Some(trial) = self.skin_trial.take() else {
            return;
        };
        if apply
            && trial.error.is_none()
            && trial.base.as_ref() == self.settings.values.get("skinPlugins")
            && let Some(candidate) = trial.candidate
        {
            self.set_setting("skinPlugins", serde_json::json!(candidate), cx);
        } else {
            self.apply_theme(cx);
        }
    }

    pub(super) fn skin_trial_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let trial = self.skin_trial.as_ref()?;
        if let Session::Studio(studio) = &trial.session {
            return Some(self.studio_bar(trial, studio, cx));
        }
        let name = trial.candidate.as_ref().map(|r| r.current());
        let label = match (&trial.error, name) {
            (Some(e), _) => format!(
                "{} · {e}",
                self.t(
                    "更新失败，保留上次外观",
                    "Update failed; keeping previous layout"
                )
            ),
            (None, Some(p)) => format!(
                "{} · {}  ({})",
                self.t("实时预览", "Live preview"),
                p.name,
                p.id
            ),
            _ => self.t("正在读取皮肤…", "Loading skin…"),
        };
        Some(
            div()
                .flex()
                .items_center()
                .gap_2()
                .px_4()
                .h(px(52.))
                .flex_shrink_0()
                .bg(crate::theme::tokens().block)
                .child(icon(if trial.error.is_some() {
                    "error"
                } else {
                    "visibility"
                }))
                .child(div().flex_1().min_w_0().truncate().child(label))
                .child(probe(
                    "skin-trial-cancel",
                    MaterialButton::new("skin-trial-cancel")
                        .variant(ButtonVariant::Text)
                        .child(self.t("取消预览", "Cancel preview"))
                        .on_click(cx.listener(|this, _, _, cx| this.finish_skin_trial(false, cx))),
                ))
                .child(probe(
                    "skin-trial-apply",
                    MaterialButton::new("skin-trial-apply")
                        .variant(ButtonVariant::Tonal)
                        .child(self.t("安装并应用", "Install and apply"))
                        .disabled(
                            name.is_none()
                                || trial.error.is_some()
                                || self.settings_edit_in_progress(),
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.finish_skin_trial(true, cx))),
                ))
                .into_any_element(),
        )
    }
}
