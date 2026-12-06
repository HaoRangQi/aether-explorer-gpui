use super::*;
use aether_core::plugins::{CodePluginRegistry, PluginChange, PluginChangePlan};
use aether_plugin_protocol::{Capability, ContributionRef};
use aether_plugin_runtime::reviewed::PreparedPluginInstall;
use std::sync::Arc;

#[derive(Clone)]
pub(crate) enum ReviewedPluginChange {
    Install(Arc<PreparedPluginInstall>),
    Change(Box<PluginChangePlan>),
}

impl ReviewedPluginChange {
    pub(crate) fn plan(&self) -> &PluginChangePlan {
        match self {
            Self::Install(prepared) => prepared.plan(),
            Self::Change(plan) => plan,
        }
    }
}

pub(super) fn enable_conflicts(registry: &CodePluginRegistry, id: &str) -> Vec<String> {
    let Some(candidate) = registry
        .installed
        .iter()
        .find(|package| package.manifest.id == id)
    else {
        return Vec::new();
    };
    registry
        .installed
        .iter()
        .filter(|package| {
            package.enabled
                && package.manifest.id != id
                && (candidate.manifest.conflicts.contains(&package.manifest.id)
                    || package.manifest.conflicts.iter().any(|other| other == id))
        })
        .map(|package| package.manifest.id.clone())
        .collect()
}

fn capability_names(capabilities: &[Capability]) -> String {
    capabilities
        .iter()
        .map(|capability| match capability {
            Capability::SelectedFilesRead => "selected-files.read",
            Capability::ArchiveInputRead => "archive-input.read",
            Capability::ArchiveOutputWrite => "archive-output.write",
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub(super) fn reference_label(reference: &ContributionRef) -> String {
    let kind = match reference.kind {
        aether_plugin_protocol::ContributionKind::Command => "command",
        aether_plugin_protocol::ContributionKind::Preview => "preview",
        aether_plugin_protocol::ContributionKind::ArchiveEncoder => "archive-encoder",
    };
    format!(
        "{kind}/{}/{}",
        reference.plugin_id, reference.contribution_id
    )
}

pub(super) fn review_details(
    plan: &PluginChangePlan,
    language: crate::i18n::Language,
) -> Vec<String> {
    let tr = |zh, en| language.text(zh, en);
    let mut lines = Vec::new();
    for impact in plan.affected_packages() {
        lines.push(impact.plugin_id.clone());
        for (label, state) in [
            (tr("当前", "Before"), &impact.before),
            (tr("变更后", "After"), &impact.after),
        ] {
            lines.push(match state {
                Some(state) => format!(
                    "{label} · {} · {} · {}\n{}\n{}",
                    state.version,
                    if state.enabled {
                        tr("已启用", "Enabled")
                    } else {
                        tr("已停用", "Disabled")
                    },
                    capability_names(&state.granted),
                    state.package_hash,
                    if state.granted.is_empty() {
                        tr("无执行授权", "No granted permissions")
                    } else {
                        tr("以上为准确授权范围", "Exact granted permissions")
                    }
                ),
                None => format!("{label} · {}", tr("未安装", "Not installed")),
            });
        }
    }
    for action in plan.actions() {
        if let PluginChange::Install { manifest, .. } = action {
            lines.push(format!(
                "{} · {}\n{}\n{}: {}",
                manifest.name,
                manifest.version,
                manifest.description,
                tr("声明权限", "Declared permissions"),
                capability_names(&manifest.capabilities)
            ));
            if !manifest.conflicts.is_empty() {
                lines.push(format!(
                    "{}: {}",
                    tr("启用前须处理互斥", "Conflicts before enabling"),
                    manifest.conflicts.join(", ")
                ));
            }
            let contributions = manifest
                .contributes
                .commands
                .iter()
                .map(|item| (&item.id, &item.replaces))
                .chain(
                    manifest
                        .contributes
                        .previews
                        .iter()
                        .map(|item| (&item.id, &item.replaces)),
                )
                .chain(
                    manifest
                        .contributes
                        .archive_encoders
                        .iter()
                        .map(|item| (&item.id, &item.replaces)),
                );
            for (id, replaces) in contributions {
                for target in replaces {
                    lines.push(format!(
                        "{}: {id} → {}",
                        tr("声明替代，尚未生效", "Declared replacement, not active"),
                        reference_label(target)
                    ));
                }
            }
        }
    }
    if !plan.disable_plugins().is_empty() {
        lines.push(format!(
            "{}: {}",
            tr("将停用以下互斥插件", "Disable conflicting plugins"),
            plan.disable_plugins().join(", ")
        ));
    }
    for reference in plan.lost_contributions() {
        lines.push(format!(
            "{}: {}",
            tr("以下入口的运行调用将撤销", "Revoke running calls for"),
            reference_label(reference)
        ));
    }
    if let Some(change) = plan.zip_provider_change() {
        lines.push(format!(
            "{}: {} → {}",
            tr("ZIP 提供方", "ZIP provider"),
            change
                .before
                .as_ref()
                .map(|binding| reference_label(&binding.contribution))
                .unwrap_or_else(|| tr("无", "None").into()),
            change
                .after
                .as_ref()
                .map(|binding| reference_label(&binding.contribution))
                .unwrap_or_else(|| tr("无", "None").into())
        ));
    }
    for change in plan.override_changes() {
        lines.push(format!(
            "{}: {} → {}",
            tr("精确替代", "Exact override"),
            reference_label(&change.target),
            change
                .after
                .as_ref()
                .map(|binding| reference_label(&binding.replacement.contribution))
                .unwrap_or_else(|| tr("恢复原贡献", "Restore original").into())
        ));
    }
    lines
}

impl Explorer {
    pub(super) fn review_code_plugins(
        &mut self,
        actions: Vec<PluginChange>,
        disable: Vec<String>,
        label: String,
        cx: &mut Context<Self>,
    ) {
        if self.plugin_workbench.busy {
            return;
        }
        self.plugin_workbench.busy = true;
        let service = self.services.plugins.clone();
        self.job(
            move || {
                service
                    .review_change(actions, disable)
                    .map(|plan| ReviewedPluginChange::Change(Box::new(plan)))
                    .map_err(Into::into)
            },
            move |this, result, cx| {
                this.plugin_workbench.busy = false;
                match result {
                    Ok(review) => this.show_plugin_review(review, label, cx),
                    Err(error) => {
                        this.error = Some(error);
                        this.reload_code_plugins(cx);
                    }
                }
            },
            cx,
        );
    }

    pub(super) fn show_plugin_review(
        &mut self,
        review: ReviewedPluginChange,
        label: String,
        cx: &mut Context<Self>,
    ) {
        self.plugin_workbench.review = Some(review);
        self.plugin_workbench.review_label = label;
        self.dialog = Some(crate::app::Dialog::PluginReview);
        self.dialog_error = None;
        self.dialog_busy = false;
        self.assets.dialog_scroll.set_offset(Point::default());
        cx.notify();
    }

    pub(crate) fn render_plugin_review(&self) -> AnyElement {
        let Some(review) = &self.plugin_workbench.review else {
            return div().into_any_element();
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.t(
                "请核对以下影响。取消将保留当前状态。",
                "Review the following changes. Cancel keeps the current state.",
            ))
            .children(
                review_details(review.plan(), self.language)
                    .into_iter()
                    .map(|line| {
                        div()
                            .w_full()
                            .min_w_0()
                            .whitespace_normal()
                            .text_size(px(13.))
                            .child(line)
                    }),
            )
            .into_any_element()
    }

    pub(crate) fn confirm_plugin_review(&mut self, cx: &mut Context<Self>) {
        let Some(review) = self.plugin_workbench.review.clone() else {
            return;
        };
        if self.plugin_workbench.busy {
            return;
        }
        self.plugin_workbench.busy = true;
        self.dialog_busy = true;
        let installed = matches!(review, ReviewedPluginChange::Install(_));
        let service = self.services.plugins.clone();
        self.job(move || match review {
            ReviewedPluginChange::Install(prepared) => service.install_reviewed(&prepared).map_err(Into::into),
            ReviewedPluginChange::Change(plan) => service.apply_reviewed_change(&plan).map_err(Into::into),
        }, move |this, result, cx| {
            this.plugin_workbench.busy = false;
            this.dialog_busy = false;
            this.plugin_workbench.review = None;
            match result {
                Ok(registry) => {
                    this.plugin_workbench.registry = registry;
                    this.dialog = None;
                    let _ = this.services.plugin_events.send(());
                    if installed { this.show_notice(this.t("插件已安装。检查声明权限后启用。", "Installed. Review the declared permissions before enabling."), cx); }
                }
                Err(error) => {
                    this.dialog_error = Some(format!("{}\n{}", this.t("无法应用本次审阅。插件状态可能已改变，请关闭并重新审阅。", "Could not apply this review. Plugin state may have changed. Close and review again."), error));
                    this.reload_code_plugins(cx);
                }
            }
        }, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn conflict_review_is_symmetric_and_does_not_mutate_registry() {
        let base = aether_plugin_protocol::PluginManifest::parse_json(include_bytes!(
            "../../../../../examples/plugin-data-preview/aether-plugin.json"
        ))
        .unwrap();
        let mut registry = CodePluginRegistry::default();
        let mut other = base.clone();
        other.id = "independent.other".into();
        other.manifest_version = 2;
        other.conflicts = vec![base.id.clone()];
        registry
            .install(
                base.clone(),
                "a".repeat(64),
                aether_core::plugins::PluginSource::Local,
            )
            .unwrap();
        registry
            .install(
                other.clone(),
                "b".repeat(64),
                aether_core::plugins::PluginSource::Local,
            )
            .unwrap();
        registry
            .grant(&other.id, other.capabilities.clone())
            .unwrap();
        registry.set_enabled(&other.id, true).unwrap();
        let before = registry.clone();
        assert_eq!(enable_conflicts(&registry, &base.id), vec![other.id]);
        assert_eq!(registry, before);
    }

    #[::core::prelude::v1::test]
    fn review_details_name_the_version_hash_permissions_and_lost_entries() {
        let manifest = aether_plugin_protocol::PluginManifest::parse_json(include_bytes!(
            "../../../../../examples/plugin-data-preview/aether-plugin.json"
        ))
        .unwrap();
        let mut registry = CodePluginRegistry::default();
        registry
            .install(
                manifest.clone(),
                "a".repeat(64),
                aether_core::plugins::PluginSource::Local,
            )
            .unwrap();
        registry
            .grant(&manifest.id, manifest.capabilities.clone())
            .unwrap();
        registry.set_enabled(&manifest.id, true).unwrap();
        let plan = registry
            .plan_change(
                vec![PluginChange::Uninstall {
                    plugin_id: manifest.id.clone(),
                }],
                vec![],
            )
            .unwrap();
        let details = review_details(&plan, crate::i18n::Language::Chinese).join("\n");
        assert!(details.contains(&manifest.id));
        assert!(details.contains(&manifest.version));
        assert!(details.contains(&"a".repeat(64)));
        assert!(details.contains("selected-files.read"));
        assert!(details.contains("preview-data"));
    }

    #[::core::prelude::v1::test]
    fn install_review_discloses_declared_exact_replacement_before_installing() {
        let mut manifest = aether_plugin_protocol::PluginManifest::parse_json(include_bytes!(
            "../../../../../examples/plugin-data-preview/aether-plugin.json"
        ))
        .unwrap();
        manifest.manifest_version = 2;
        manifest.contributes.commands[0].replaces = vec![ContributionRef {
            kind: aether_plugin_protocol::ContributionKind::Command,
            plugin_id: "target.package".into(),
            contribution_id: "specific-command".into(),
        }];
        let registry = CodePluginRegistry::default();
        let plan = registry
            .plan_change(
                vec![PluginChange::Install {
                    manifest,
                    package_hash: "a".repeat(64),
                    source: aether_core::plugins::PluginSource::Local,
                }],
                vec![],
            )
            .unwrap();
        let details = review_details(&plan, crate::i18n::Language::Chinese).join("\n");
        assert!(details.contains("target.package/specific-command"));
        assert!(registry.installed.is_empty());
    }

    #[::core::prelude::v1::test]
    fn chinese_review_uses_a_single_language_for_explanations() {
        let manifest = aether_plugin_protocol::PluginManifest::parse_json(include_bytes!(
            "../../../../../examples/plugin-data-preview/aether-plugin.json"
        ))
        .unwrap();
        let registry = CodePluginRegistry::default();
        let plan = registry
            .plan_change(
                vec![PluginChange::Install {
                    manifest,
                    package_hash: "a".repeat(64),
                    source: aether_core::plugins::PluginSource::Local,
                }],
                vec![],
            )
            .unwrap();
        let details = review_details(&plan, crate::i18n::Language::Chinese).join("\n");
        assert!(
            !details.contains("Before")
                && !details.contains("After")
                && !details.contains("Declared permissions")
        );
        let english = review_details(&plan, crate::i18n::Language::English).join("\n");
        assert!(english.contains("Before") && english.contains("Declared permissions"));
        assert!(!english.contains("当前") && !english.contains("变更后"));
    }
}
