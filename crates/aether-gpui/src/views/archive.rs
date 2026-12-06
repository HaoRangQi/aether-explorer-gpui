use crate::app::Explorer;
use aether_core::operations::{FileOperation, OperationPlan};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
use std::{path::PathBuf, sync::Arc};

#[derive(Default)]
pub(crate) struct ArchiveUi {
    pub manual: Option<Arc<aether_plugin_runtime::archive::RuntimeArchiveEncoder>>,
    pub ai: Option<Arc<aether_plugin_runtime::archive::RuntimeArchiveEncoder>>,
}

pub(crate) fn zip_name(name: String) -> String {
    if name.to_ascii_lowercase().ends_with(".zip") {
        name
    } else {
        format!("{name}.zip")
    }
}

pub(crate) fn task_paths(plan: &OperationPlan) -> Vec<PathBuf> {
    if let FileOperation::Compress { sources, output } = plan.operation() {
        return sources
            .iter()
            .cloned()
            .chain(std::iter::once(output.clone()))
            .collect();
    }
    plan.items()
        .iter()
        .flat_map(|item| item.source.iter().chain(item.destination.iter()))
        .cloned()
        .collect()
}

pub(crate) fn ai_uses_archive(plan: &aether_core::ai::AiPlan) -> bool {
    plan.operations()
        .iter()
        .any(|operation| matches!(operation, aether_core::ai::AiOperation::Compress { .. }))
}

pub(crate) fn provider_task_title(
    title: &str,
    provider: Option<&aether_core::history::PluginProvenance>,
) -> String {
    provider
        .map(|provider| {
            format!(
                "{title}\n{} · {} · {}",
                provider.plugin_id, provider.version, provider.contribution_id
            )
        })
        .unwrap_or_else(|| title.to_owned())
}

impl Explorer {
    pub(crate) fn render_archive_provider(&self, ai: bool, cx: &mut Context<Self>) -> AnyElement {
        let encoder = if ai {
            &self.archive_ui.ai
        } else {
            &self.archive_ui.manual
        };
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div().text_size(px(13.)).child(
                    encoder
                        .as_ref()
                        .map(|encoder| {
                            let provider = encoder.provenance();
                            format!(
                                "{} {} · {} · {}",
                                self.t("压缩提供方：", "Archive provider:"),
                                provider.plugin_id,
                                provider.version,
                                provider.contribution_id
                            )
                        })
                        .unwrap_or_else(|| {
                            self.t(
                                "请先选择压缩插件，再重新审阅压缩操作。",
                                "Select an archive plugin, then review the compression again.",
                            )
                        }),
                ),
            )
            .child(
                MaterialButton::new("archive-manage-provider")
                    .variant(ButtonVariant::Text)
                    .child(self.t("选择压缩插件", "Choose archive plugin"))
                    .on_click(cx.listener(|this, _, _, cx| this.open_archive_plugins(cx)))
                    .map(|view| crate::ui_test::probe("archive-manage-provider", view)),
            )
            .into_any_element()
    }

    pub(crate) fn open_archive_plugins(&mut self, cx: &mut Context<Self>) {
        self.dialog = None;
        self.archive_ui.manual = None;
        self.invalidate_ai();
        self.page = crate::state::Page::Settings;
        self.settings_section = 8;
        self.plugin_workbench.commands_open = false;
        self.reload_code_plugins(cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn zip_suffix_is_case_insensitive() {
        assert_eq!(zip_name("ARCHIVE.ZIP".into()), "ARCHIVE.ZIP");
        assert_eq!(zip_name("archive".into()), "archive.zip");
    }

    #[::core::prelude::v1::test]
    fn archive_task_paths_include_every_source_and_output() {
        let root = std::env::temp_dir().join(format!("aether-archive-ui-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let sources = vec![root.join("one"), root.join("two")];
        for path in &sources {
            std::fs::write(path, b"hello").unwrap();
        }
        let output = root.join("out.zip");
        let plan = aether_core::operations::prepare_operation(
            FileOperation::Compress {
                sources: sources.clone(),
                output: output.clone(),
            },
            aether_core::ConflictStrategy::Abort,
        )
        .unwrap();
        assert_eq!(
            task_paths(&plan),
            vec![sources[0].clone(), sources[1].clone(), output]
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[::core::prelude::v1::test]
    fn archive_task_title_contains_frozen_provider_identity_and_version() {
        let provider = aether_core::history::PluginProvenance {
            plugin_id: "independent.stored-zip".into(),
            contribution_id: "stored-zip".into(),
            version: "0.1.0".into(),
            package_hash: "a".repeat(64),
            slot: aether_plugin_protocol::ZIP_ARCHIVE_SLOT.into(),
        };
        assert_eq!(
            provider_task_title("压缩", Some(&provider)),
            "压缩\nindependent.stored-zip · 0.1.0 · stored-zip"
        );
        assert_eq!(provider_task_title("复制", None), "复制");
    }
}
