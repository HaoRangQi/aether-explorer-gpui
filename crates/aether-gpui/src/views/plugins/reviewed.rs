use super::*;
use aether_core::plugins::{CodePluginRegistry, PluginChange, PluginChangePlan};
use aether_plugin_protocol::{Capability, ContributionRef};
use aether_plugin_runtime::reviewed::PreparedPluginInstall;
use std::sync::Arc;

#[derive(Clone)]
pub(crate) enum ReviewedPluginChange {
    Install(Arc<PreparedPluginInstall>),
    Change(Box<PluginChangePlan>),
    Official(Arc<aether_plugin_runtime::reviewed::PreparedOfficialPlugins>),
}

impl ReviewedPluginChange {
    pub(crate) fn plan(&self) -> &PluginChangePlan {
        match self {
            Self::Install(prepared) => prepared.plan(),
            Self::Change(plan) => plan,
            Self::Official(plan) => plan.plan().code_plan(),
        }
    }
}

pub(super) fn enable_conflicts(registry: &CodePluginRegistry, id: &str) -> Vec<String> {
    use aether_plugin_protocol::behavior::Mode;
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
                    || package.manifest.conflicts.iter().any(|other| other == id)
                    || candidate.manifest.contributes.behaviors.iter().any(|hook| {
                        hook.mode == Mode::Replace
                            && package.manifest.contributes.behaviors.iter().any(|other| {
                                other.mode == Mode::Replace && other.target == hook.target
                            })
                    })
                    || (candidate.manifest.contributes.ai_codec.is_some()
                        && package.manifest.contributes.ai_codec.is_some()))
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
            Capability::AiRequestsAdapt => "ai.requests.adapt",
            Capability::RemoteNamesFilter => "remote.names.filter",
            Capability::RenamePropose => "rename.propose",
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

fn selection_line(
    impact: &aether_core::plugins::PluginSelectionImpact,
    language: crate::i18n::Language,
) -> String {
    use aether_core::plugins::PluginSource;
    let tr = |zh, en| language.text(zh, en);
    let source = match impact.key.source {
        PluginSource::Official => tr("官方", "Official"),
        PluginSource::Local => tr("本地", "Local"),
    };
    let kind = match impact.key.kind {
        PluginKind::Sidebar => tr("侧栏", "Sidebar"),
        PluginKind::Theme => tr("主题", "Theme"),
        PluginKind::Material => tr("材质", "Material"),
        PluginKind::Menu => tr("菜单", "Menu"),
        PluginKind::Language => tr("语言", "Language"),
        PluginKind::Skin => tr("皮肤", "Skin"),
        PluginKind::Icon => tr("图标", "Icon"),
        PluginKind::Code => tr("功能", "Code"),
    };
    let state = |active| {
        if active {
            tr("已启用", "Enabled")
        } else {
            tr("已禁用", "Disabled")
        }
    };
    let before = impact
        .before
        .map(state)
        .unwrap_or_else(|| tr("未安装（将安装）", "Not installed (will install)"));
    format!(
        "{source} · {kind} · {} · {before} → {}",
        impact.key.id,
        state(impact.after)
    )
}

pub(super) fn review_details(
    plan: &PluginChangePlan,
    language: crate::i18n::Language,
) -> Vec<String> {
    let tr = |zh, en| language.text(zh, en);
    let mut lines = Vec::new();
    let reviews = |capability| {
        plan.affected_packages().iter().any(|impact| {
            [&impact.before, &impact.after]
                .into_iter()
                .flatten()
                .any(|state| state.granted.contains(&capability))
        }) || plan.actions().iter().any(|action| {
            matches!(action,
        PluginChange::Install { manifest, .. } if manifest.capabilities.contains(&capability))
        })
    };
    if reviews(Capability::RenamePropose) {
        lines.push(tr(
            "仅向插件提供所选文件的名称。插件不能读取文件内容或写盘。你可以修改建议，确认后由 Aether 逐项改名。",
            "Only selected file names are shared. The plugin cannot read contents or write files. Edit suggestions before confirming each batch in Aether."
        ));
    }
    if reviews(Capability::RemoteNamesFilter) {
        lines.push(tr(
            "插件可读取 SFTP、FTP 和 WebDAV 目录中的文件名并决定哪些项可见，不接收父路径、连接凭据或文件内容。打开“显示隐藏项”将跳过筛选。筛选失败时不显示部分结果。",
            "The plugin reads SFTP, FTP and WebDAV entry names and decides which entries to show. It receives no parent paths, credentials or file contents. Show hidden items bypasses filtering. A failed filter returns no partial listing."
        ));
    }
    if reviews(Capability::AiRequestsAdapt) {
        lines.push(tr(
            "AI 格式适配可读取本次已审阅的模型、提示词和成功响应，不接收密钥或服务地址。启用后用于所有 AI 操作；同时只能启用一个。停用或换包会中止旧会话；运行失败不会回退到宿主格式适配。",
            "AI codecs can read the reviewed model, prompts and successful responses, but receive no keys or endpoint. An enabled codec serves all AI operations; only one may be enabled. Disabling or updating stops old sessions. Failures do not fall back to host formatting."
        ));
    }
    for impact in plan.affected_packages() {
        lines.push(impact.plugin_id.clone());
        for (label, state) in [
            (tr("当前", "Before"), &impact.before),
            (tr("变更后", "After"), &impact.after),
        ] {
            lines.push(match state {
                Some(state) => format!(
                    "{label} · {} · {} · {}\n{}",
                    state.version,
                    if state.enabled {
                        tr("已启用", "Enabled")
                    } else {
                        tr("已停用", "Disabled")
                    },
                    if state.granted.is_empty() {
                        tr("未授予文件权限", "No file permissions granted")
                    } else {
                        capability_names(&state.granted)
                    },
                    state.package_hash,
                ),
                None => format!("{label} · {}", tr("未安装", "Not installed")),
            });
        }
    }
    for action in plan.actions() {
        if let PluginChange::Install { manifest, .. } = action {
            for hook in &manifest.contributes.behaviors {
                use aether_plugin_protocol::behavior::Mode;
                let mode = match hook.mode {
                    Mode::Around => tr("环绕", "Around"),
                    Mode::Proxy => tr("动态代理，可提前返回", "Proxy, may short-circuit"),
                    Mode::Replace => tr("替代默认实现", "Replace default"),
                };
                lines.push(format!(
                    "{} · {} · {} {}",
                    hook.target.id(),
                    mode,
                    tr("优先级", "Priority"),
                    hook.priority
                ));
            }
            if let Some(field) = &manifest.contributes.surface_field {
                lines.push(format!(
                    "{} · {} / {}",
                    tr(
                        "几何服务，仅接收尺寸与参数",
                        "Surface service, geometry and parameters only"
                    ),
                    manifest.id,
                    field.id
                ));
            }
            lines.push(format!(
                "{} · {}\n{}\n{}: {}",
                manifest.name,
                manifest.version,
                manifest.description,
                tr("声明权限", "Declared permissions"),
                if manifest.capabilities.is_empty() {
                    tr("无", "None")
                } else {
                    capability_names(&manifest.capabilities)
                }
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
                .unwrap_or_else(|| tr("无", "None")),
            change
                .after
                .as_ref()
                .map(|binding| reference_label(&binding.contribution))
                .unwrap_or_else(|| tr("无", "None"))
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
                .unwrap_or_else(|| tr("恢复原贡献", "Restore original"))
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
            .map(|view| {
                let ReviewedPluginChange::Official(prepared) = review else {
                    return view;
                };
                let impacts = prepared.plan().impacts();
                view.when_some(prepared.collection_name(), |view,name|{
                    view.child(div().font_weight(FontWeight::SEMIBOLD).child(name.to_owned())).child(self.t(
                        "本地组合将整组安装并启用。不会切换皮肤或图标。",
                        "Install and enable this local collection together. Your current skin and icons stay selected.",
                    ))
                }).when(prepared.collection_name().is_none() && impacts.iter().any(|impact| impact.before.is_none()), |view| {
                    view.child(self.t(
                        "缺失的官方插件将安装并启用；已有包不自动更新。",
                        "Missing official plugins will be installed and enabled; existing packages will not update automatically.",
                    ))
                })
                .children(impacts.iter().map(|impact| {
                    div().min_w_0().whitespace_normal().text_size(px(13.)).child(selection_line(impact, self.language))
                }))
            })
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
        let installed = matches!(review, ReviewedPluginChange::Install(_))
            || matches!(&review, ReviewedPluginChange::Official(p) if p.collection_name().is_some());
        let service = self.services.plugins.clone();
        self.job(move || {
            let (registry,settings) = match review {
                ReviewedPluginChange::Install(prepared) => (service.install_reviewed(&prepared)?, None),
                ReviewedPluginChange::Change(plan) => (service.apply_reviewed_change(&plan)?, None),
                ReviewedPluginChange::Official(plan) => {
                    let (registry,settings) = service.apply_official_plugins(&plan)?;
                    (registry,Some(settings))
                }
            };
            Ok((service.browser_catalog(&registry),registry,settings))
        }, move |this, result, cx| {
            this.plugin_workbench.busy = false;
            this.dialog_busy = false;
            this.plugin_workbench.review = None;
            match result {
                Ok((catalog,registry, settings)) => {
                    this.receive_code_plugins(registry,catalog,cx);
                    if let Some(settings) = settings {
                        this.broadcast_settings(settings.clone(), cx);
                        this.receive_workbench_settings(settings, cx);
                    }
                    this.dialog = None;
                    let _ = this.services.plugin_events.send(());
                    if installed { this.show_notice(this.t("插件已安装并启用。", "Plugin installed and enabled."), cx); }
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
    fn selected_review_names_each_kind_and_source_even_with_identical_ids() {
        use aether_core::plugins::PluginSelectionImpact;
        let language = crate::i18n::Language::English;
        let local = PluginSelectionImpact {
            key: PluginKey::declarative(PluginKind::Language, false, "same"),
            before: Some(true),
            after: false,
        };
        let official = PluginSelectionImpact {
            key: PluginKey::official(PluginKind::Menu, "same"),
            before: None,
            after: true,
        };
        let local = selection_line(&local, language);
        let official = selection_line(&official, language);
        assert!(
            local.contains("Local")
                && local.contains("Language")
                && local.contains("Enabled → Disabled")
        );
        assert!(
            official.contains("Official")
                && official.contains("Menu")
                && official.contains("Not installed")
        );
        assert!(local.contains("same") && official.contains("same"));
    }

    #[::core::prelude::v1::test]
    fn remote_review_discloses_leaf_names_and_only_conflicts_with_replacements() {
        use aether_core::plugins::PluginSource;
        use aether_plugin_protocol::behavior::Mode;
        let manifest = aether_plugin_protocol::PluginManifest::parse_json(include_bytes!(
            "../../../../../examples/plugin-remote-visibility/aether-plugin.json"
        ))
        .unwrap();
        let mut registry = CodePluginRegistry::default();
        for (id, mode, hash) in [
            ("other.replace", Mode::Replace, "b"),
            ("other.proxy", Mode::Proxy, "c"),
        ] {
            let mut other = manifest.clone();
            other.id = id.into();
            other.contributes.behaviors[0].mode = mode;
            registry
                .install(other.clone(), hash.repeat(64), PluginSource::Local)
                .unwrap();
            registry.grant(id, other.capabilities).unwrap();
            registry.set_enabled(id, true).unwrap();
        }
        registry
            .install(manifest.clone(), "a".repeat(64), PluginSource::Local)
            .unwrap();
        assert_eq!(enable_conflicts(&registry, &manifest.id), ["other.replace"]);
        let plan = CodePluginRegistry::default()
            .plan_change(
                vec![PluginChange::Install {
                    manifest,
                    package_hash: "a".repeat(64),
                    source: PluginSource::Local,
                }],
                vec![],
            )
            .unwrap();
        let details = review_details(&plan, crate::i18n::Language::Chinese).join("\n");
        for field in [
            "remote.names.filter",
            "文件名",
            "路径",
            "凭据",
            "显示隐藏项",
            "失败",
        ] {
            assert!(details.contains(field), "missing {field}");
        }
    }

    #[::core::prelude::v1::test]
    fn codec_review_discloses_host_owned_data_access_and_global_exclusivity() {
        let manifest = aether_plugin_protocol::PluginManifest::parse_json(include_bytes!(
            "../../../../../examples/plugin-ai-codec/aether-plugin.json"
        ))
        .unwrap();
        let mut registry = CodePluginRegistry::default();
        let mut other = manifest.clone();
        other.id = "independent.codec".into();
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
        registry
            .install(
                manifest.clone(),
                "a".repeat(64),
                aether_core::plugins::PluginSource::Local,
            )
            .unwrap();
        assert_eq!(enable_conflicts(&registry, &manifest.id), [other.id]);
        let plan = CodePluginRegistry::default()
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
            details.contains("提示词") && details.contains("成功响应") && details.contains("密钥")
        );
        assert!(
            details.contains("所有 AI") && details.contains("一个") && details.contains("回退")
        );
    }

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
