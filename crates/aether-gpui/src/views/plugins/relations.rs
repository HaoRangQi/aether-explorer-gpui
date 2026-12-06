use super::reviewed::reference_label;
use super::*;
use aether_core::plugins::{DormantReason, InstalledCodePlugin, PluginChange};
use aether_plugin_protocol::{ContributionKind, ContributionRef};

impl Explorer {
    pub(super) fn render_zip_providers(&self, cx: &mut Context<Self>) -> AnyElement {
        let registry = &self.plugin_workbench.registry;
        let selected = registry.resolve_zip_provider().ok();
        let mut view = div().flex().flex_col().gap_2()
            .child(div().text_size(px(15.)).font_weight(FontWeight::MEDIUM).child(self.t("ZIP 压缩提供方", "ZIP archive provider")))
            .child(div().text_size(px(13.)).child(selected.as_ref().map(|actual| format!("{} · {} · {}", actual.plugin.manifest.name, actual.plugin.manifest.version, actual.contribution.contribution_id))
                .unwrap_or_else(|| self.t("尚未选择有效的提供方。请安装、授权并选择压缩插件。", "No available provider selected. Install, grant and choose an archive plugin."))));
        for package in &registry.installed {
            for encoder in &package.manifest.contributes.archive_encoders {
                let reference = ContributionRef {
                    kind: ContributionKind::ArchiveEncoder,
                    plugin_id: package.manifest.id.clone(),
                    contribution_id: encoder.id.clone(),
                };
                let active = selected
                    .as_ref()
                    .is_some_and(|actual| actual.contribution == reference);
                let key = format!(
                    "code-zip:{}:{}",
                    reference.plugin_id, reference.contribution_id
                );
                view = view.child(
                    MaterialButton::new(key.clone())
                        .variant(if active {
                            ButtonVariant::Tonal
                        } else {
                            ButtonVariant::Text
                        })
                        .disabled(
                            self.plugin_workbench.busy
                                || !package.enabled
                                || registry.effective_contribution(&reference).is_err(),
                        )
                        .child(format!(
                            "{} · {} · {}",
                            encoder.name,
                            package.manifest.name,
                            if active {
                                self.t("已用于 ZIP", "Used for ZIP")
                            } else {
                                self.t("用于 ZIP 压缩", "Use for ZIP")
                            }
                        ))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.review_code_plugins(
                                vec![PluginChange::SelectZipProvider {
                                    contribution: Some(reference.clone()),
                                }],
                                vec![],
                                this.t("使用此 ZIP 提供方", "Use this ZIP provider"),
                                cx,
                            )
                        }))
                        .map(|button| crate::ui_test::probe(key, button)),
                );
            }
        }
        if registry.zip_provider.is_some() {
            view = view.child(
                MaterialButton::new("code-zip-clear")
                    .variant(ButtonVariant::Text)
                    .disabled(self.plugin_workbench.busy)
                    .child(self.t("取消 ZIP 提供方选择", "Clear ZIP provider selection"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.review_code_plugins(
                            vec![PluginChange::SelectZipProvider { contribution: None }],
                            vec![],
                            this.t("取消 ZIP 选择", "Clear ZIP selection"),
                            cx,
                        )
                    }))
                    .map(|button| crate::ui_test::probe("code-zip-clear", button)),
            );
        }
        for diagnostic in registry.relation_diagnostics() {
            let reason = match diagnostic.reason {
                DormantReason::MissingPlugin => self.t("缺少目标插件", "Target plugin is missing"),
                DormantReason::MissingContribution => {
                    self.t("缺少目标贡献", "Target contribution is missing")
                }
                DormantReason::PackageChanged => self.t(
                    "插件内容已变更，请重新审阅",
                    "Package changed; review again",
                ),
                DormantReason::Disabled => self.t("提供方已停用", "Provider is disabled"),
                DormantReason::PermissionRequired => {
                    self.t("提供方尚未获授权", "Provider requires permission")
                }
                DormantReason::UndeclaredReplacement => {
                    self.t("尚未声明此替代关系", "Replacement was not declared")
                }
                DormantReason::IncompatibleReplacement => {
                    self.t("替代贡献不兼容", "Replacement is incompatible")
                }
                DormantReason::Shadowed => self.t(
                    "贡献已被其他替代关系覆盖",
                    "Contribution is already replaced",
                ),
            };
            view = view.child(
                div()
                    .text_size(px(12.))
                    .text_color(color(ColorRole::ERROR))
                    .child(format!(
                        "{} · {}{}",
                        reference_label(&diagnostic.target),
                        reason,
                        diagnostic
                            .replacement
                            .as_ref()
                            .map(|reference| format!(" · {}", reference_label(reference)))
                            .unwrap_or_default()
                    )),
            );
        }
        view.into_any_element()
    }

    pub(super) fn render_plugin_relations(
        &self,
        package: &InstalledCodePlugin,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let registry = &self.plugin_workbench.registry;
        let mut view = div().flex().flex_col().gap_2();
        if !package.manifest.conflicts.is_empty() {
            view = view.child(div().text_size(px(12.)).child(format!(
                "{} {}",
                self.t("与以下包互斥：", "Conflicts with:"),
                package.manifest.conflicts.join(", ")
            )));
        }
        let contributions = package
            .manifest
            .contributes
            .commands
            .iter()
            .map(|item| (ContributionKind::Command, &item.id, &item.replaces))
            .chain(
                package
                    .manifest
                    .contributes
                    .previews
                    .iter()
                    .map(|item| (ContributionKind::Preview, &item.id, &item.replaces)),
            )
            .chain(
                package
                    .manifest
                    .contributes
                    .archive_encoders
                    .iter()
                    .map(|item| (ContributionKind::ArchiveEncoder, &item.id, &item.replaces)),
            );
        for (kind, id, replaces) in contributions {
            for target in replaces {
                let replacement = ContributionRef {
                    kind,
                    plugin_id: package.manifest.id.clone(),
                    contribution_id: id.clone(),
                };
                let bound = registry
                    .overrides
                    .iter()
                    .find(|binding| binding.target.contribution == *target);
                let active =
                    bound.is_some_and(|binding| binding.replacement.contribution == replacement);
                let key = format!(
                    "code-bind:{}:{}:{}:{}",
                    replacement.plugin_id,
                    replacement.contribution_id,
                    target.plugin_id,
                    target.contribution_id
                );
                let target = target.clone();
                let has_binding = bound.is_some();
                view = view.child(
                    MaterialButton::new(key.clone())
                        .variant(ButtonVariant::Text)
                        .disabled(
                            self.plugin_workbench.busy
                                || !package.enabled
                                || registry.effective_contribution(&target).is_err()
                                || active,
                        )
                        .child(format!(
                            "{} {}",
                            if active {
                                self.t("已替代", "Replaces")
                            } else {
                                self.t("替代准确贡献", "Replace contribution")
                            },
                            reference_label(&target)
                        ))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let mut actions = Vec::new();
                            if has_binding {
                                actions.push(PluginChange::RemoveOverride {
                                    target: target.clone(),
                                });
                            }
                            actions.push(PluginChange::BindOverride {
                                target: target.clone(),
                                replacement: replacement.clone(),
                            });
                            this.review_code_plugins(
                                actions,
                                vec![],
                                this.t("应用此精确替代", "Apply this exact override"),
                                cx,
                            );
                        }))
                        .map(|button| crate::ui_test::probe(key, button)),
                );
            }
        }
        for binding in registry
            .overrides
            .iter()
            .filter(|binding| binding.replacement.contribution.plugin_id == package.manifest.id)
        {
            let target = binding.target.contribution.clone();
            let key = format!(
                "code-unbind:{}:{}",
                target.plugin_id, target.contribution_id
            );
            view = view.child(
                MaterialButton::new(key.clone())
                    .variant(ButtonVariant::Text)
                    .disabled(self.plugin_workbench.busy)
                    .child(format!(
                        "{} {}",
                        self.t("解除替代：", "Remove override:"),
                        reference_label(&target)
                    ))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.review_code_plugins(
                            vec![PluginChange::RemoveOverride {
                                target: target.clone(),
                            }],
                            vec![],
                            this.t("解除此替代", "Remove this override"),
                            cx,
                        )
                    }))
                    .map(|button| crate::ui_test::probe(key, button)),
            );
        }
        view.into_any_element()
    }
}
