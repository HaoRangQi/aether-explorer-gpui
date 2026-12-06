use super::*;
use aether_core::{
    plugins::{CodePluginRegistry, PluginChange, PluginSource},
    workbench::WorkbenchProfiles,
};
use aether_plugin_protocol::{
    Capability, ContributionRef,
    catalog::{BundledCatalog, BundledPackage, MAX_CATALOG_BYTES},
    ipc::TableUpdate,
};
use aether_plugin_runtime::invocation::FileGrant;
use std::{io::Read, path::PathBuf};

#[derive(Default)]
pub(crate) struct PluginWorkbench {
    pub registry: CodePluginRegistry,
    pub profiles: WorkbenchProfiles,
    pub busy: bool,
    pub commands_open: bool,
    pub result_open: bool,
    pub task: Option<String>,
    pub owned_tasks: Vec<String>,
    pub history_open: bool,
    pub reload_generation: u64,
    pub table: Option<TableUpdate>,
    pub task_error: Option<String>,
    pub filter: String,
    pub visible: Vec<usize>,
    pub sort: Option<(usize, bool)>,
    pub widths: Vec<f32>,
    pub selected_row: Option<usize>,
    pub scroll: UniformListScrollHandle,
    pub diagnostics: Vec<String>,
    pub available: Vec<BundledPackage>,
    pub available_theme: Option<aether_core::theme_plugins::ThemePackage>,
    pub review: Option<super::reviewed::ReviewedPluginChange>,
    pub review_label: String,
}

impl PluginWorkbench {
    fn offers_bundled_install(&self, manifest: &aether_plugin_protocol::PluginManifest) -> bool {
        !self
            .registry
            .installed
            .iter()
            .any(|p| p.manifest.id == manifest.id && p.manifest.version == manifest.version)
    }

    fn update_catalog(
        &mut self,
        available: Result<Vec<BundledPackage>, String>,
        theme: Result<Option<aether_core::theme_plugins::ThemePackage>, crate::i18n::UiError>,
    ) {
        self.available.clear();
        self.available_theme = None;
        match available {
            Ok(packages) => self.available = packages,
            Err(error) => self.diagnostics.push(error),
        }
        match theme {
            Ok(package) => self.available_theme = package,
            Err(error) => self.diagnostics.push(crate::i18n::display_error(error)),
        }
    }
}

pub(crate) fn bundled_directory() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let parent = exe.parent()?;
    let bundled = if cfg!(target_os = "macos") {
        parent.join("../Resources/Plugins")
    } else {
        parent.join("plugins")
    };
    if bundled.is_dir() {
        return Some(bundled);
    }
    #[cfg(debug_assertions)]
    {
        let development = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../plugins/code");
        if development.is_dir() {
            return Some(development);
        }
    }
    None
}

fn available_packages() -> Result<Vec<BundledPackage>, String> {
    let Some(directory) = bundled_directory() else {
        return Ok(Vec::new());
    };
    let mut bytes = Vec::new();
    std::fs::File::open(directory.join("catalog.json"))
        .and_then(|file| {
            file.take((MAX_CATALOG_BYTES + 1) as u64)
                .read_to_end(&mut bytes)
        })
        .map_err(|error| format!("Official plugin catalog: {error}"))?;
    let catalog = BundledCatalog::parse_json(&bytes).map_err(|error| error.to_string())?;
    for package in &catalog.packages {
        if !directory.join(&package.file).is_file() {
            return Err(format!(
                "Official plugin package is missing: {}",
                package.file
            ));
        }
    }
    Ok(catalog.packages)
}

impl Explorer {
    pub(crate) fn reload_code_plugins(&mut self, cx: &mut Context<Self>) {
        self.plugin_workbench.reload_generation += 1;
        let generation = self.plugin_workbench.reload_generation;
        let store = self.services.store.clone();
        self.job(
            move || {
                Ok((
                    store.load_code_plugins()?,
                    store.load_workbench_profiles()?,
                    store.load_settings()?,
                    available_packages(),
                    super::themes::available_package(),
                ))
            },
            move |this, result, cx| {
                if this.plugin_workbench.reload_generation != generation {
                    return;
                }
                match result {
                    Ok((registry, profiles, settings, available, theme)) => {
                        if registry.revision >= this.plugin_workbench.registry.revision {
                            this.plugin_workbench.registry = registry;
                        }
                        if profiles.revision >= this.plugin_workbench.profiles.revision {
                            this.plugin_workbench.profiles = profiles;
                        }
                        this.receive_workbench_settings(settings, cx);
                        this.plugin_workbench.update_catalog(available, theme);
                    }
                    Err(error) => this.error = Some(error),
                }
            },
            cx,
        );
    }

    pub(crate) fn install_code_plugin_path(
        &mut self,
        path: PathBuf,
        source: PluginSource,
        cx: &mut Context<Self>,
    ) {
        if self.plugin_workbench.busy {
            return;
        }
        self.plugin_workbench.busy = true;
        let service = self.services.plugins.clone();
        self.job(
            move || {
                let mut bytes = Vec::new();
                std::fs::File::open(&path)?
                    .take((aether_plugin_protocol::package::MAX_PACKAGE_BYTES + 1) as u64)
                    .read_to_end(&mut bytes)?;
                service
                    .review_install(&bytes, source)
                    .map(|prepared| {
                        super::reviewed::ReviewedPluginChange::Install(std::sync::Arc::new(
                            prepared,
                        ))
                    })
                    .map_err(Into::into)
            },
            |this, result, cx| {
                this.plugin_workbench.busy = false;
                match result {
                    Ok(review) => this.show_plugin_review(
                        review,
                        this.t("安装此版本", "Install this version"),
                        cx,
                    ),
                    Err(error) => {
                        this.plugin_workbench.diagnostics.push(error.clone());
                        this.error = Some(error);
                    }
                }
            },
            cx,
        );
    }

    pub(super) fn change_code_plugins(
        &mut self,
        change: impl FnOnce(&mut CodePluginRegistry) -> aether_core::Result<()> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.plugin_workbench.busy {
            return;
        }
        self.plugin_workbench.busy = true;
        let service = self.services.plugins.clone();
        self.job(
            move || service.change(change).map_err(Into::into),
            |this, result, _| {
                this.plugin_workbench.busy = false;
                match result {
                    Ok(registry) => {
                        this.plugin_workbench.registry = registry;
                        let _ = this.services.plugin_events.send(());
                    }
                    Err(error) => this.error = Some(error),
                }
            },
            cx,
        );
    }

    pub(crate) fn run_plugin_contribution(
        &mut self,
        contribution: ContributionRef,
        title: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let entries = self.selected();
        let location = self.tab().pane().location.clone();
        let files = entries
            .iter()
            .map(|entry| FileGrant::from_entry(entry, &location))
            .collect::<aether_core::Result<Vec<_>>>();
        let outcome = files
            .and_then(|files| {
                self.services.plugins.invocation_contribution(
                    &contribution,
                    files,
                    self.tab().pane().id.to_string(),
                    self.preview_generation,
                )
            })
            .and_then(|invocation| {
                self.services.submit_plugin(
                    invocation,
                    title,
                    entries.iter().map(|entry| entry.path.clone()).collect(),
                )
            });
        match outcome {
            Ok(id) => {
                self.plugin_workbench.owned_tasks.push(id.clone());
                self.show_plugin_task(id, window, cx);
            }
            Err(error) => self.error = Some(crate::i18n::display_error(error)),
        }
        cx.notify();
    }

    pub(crate) fn consume_plugin_events(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.plugin_workbench.task.as_ref() else {
            return;
        };
        let Some(task) = self.services.tasks.task(id) else {
            return;
        };
        if self.plugin_workbench.table.is_none()
            && self.plugin_workbench.task_error.is_none()
            && let Some(result) = task.plugin_result
        {
            self.plugin_workbench.task_error = result.error.map(crate::i18n::display_error);
            if let Some(table) = result.table {
                self.plugin_workbench.widths.clear();
                self.plugin_workbench.table = Some(table);
                self.filter_plugin_results();
            }
            cx.notify();
        }
    }

    pub(crate) fn render_plugin_command_trigger(&self, cx: &mut Context<Self>) -> AnyElement {
        IconButton::new(
            "plugin-commands",
            icon("extension"),
            self.t("插件工作台", "Plugin workbench"),
        )
        .button_size(ButtonSize::ExtraSmall)
        .on_click(cx.listener(|this, _, _, cx| {
            this.plugin_workbench.commands_open = true;
            cx.notify();
        }))
        .map(|view| crate::ui_test::probe("plugin-commands", view))
        .into_any_element()
    }

    pub(crate) fn render_plugin_commands(&self, cx: &mut Context<Self>) -> AnyElement {
        let extension = self
            .selected()
            .first()
            .and_then(|file| file.path.extension())
            .map(|ext| ext.to_string_lossy().to_ascii_lowercase());
        let mut commands = super::contributions::contribution_entries(
            &self.plugin_workbench.registry,
            if self.selected().len() == 1 {
                extension.as_deref()
            } else {
                None
            },
        );
        let order = self
            .plugin_workbench
            .profiles
            .active
            .as_ref()
            .and_then(|id| {
                self.plugin_workbench
                    .profiles
                    .profiles
                    .iter()
                    .find(|p| &p.id == id)
            })
            .map(|profile| &profile.command_order);
        commands.sort_by_key(|entry| {
            let id = format!(
                "{}:{}",
                entry.reference.plugin_id, entry.reference.contribution_id
            );
            order
                .and_then(|order| order.iter().position(|key| key == &id))
                .unwrap_or(usize::MAX)
        });
        let mut titles = std::collections::HashMap::new();
        for entry in &commands {
            *titles.entry(entry.title.clone()).or_insert(0usize) += 1;
        }
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .when(commands.is_empty(), |d| {
                        d.child(self.t(
                            "启用功能插件后，命令会出现在这里。",
                            "Enable a code plugin to see its commands here.",
                        ))
                    })
                    .children(commands.into_iter().map(|entry| {
                        let key = format!(
                            "{}:{}",
                            entry.reference.plugin_id, entry.reference.contribution_id
                        );
                        let title = entry.title;
                        let label = if entry.replaced {
                            format!(
                                "{title} · {} {}",
                                self.t("由", "Provided by"),
                                entry.provider
                            )
                        } else if titles[&title] > 1 {
                            format!("{title} · {}", entry.reference.plugin_id)
                        } else {
                            title.clone()
                        };
                        MaterialButton::new(format!("plugin-command:{key}"))
                            .variant(ButtonVariant::Tonal)
                            .disabled(self.selected().is_empty())
                            .child(label)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.run_plugin_contribution(
                                    entry.reference.clone(),
                                    title.clone(),
                                    window,
                                    cx,
                                )
                            }))
                            .map(|view| {
                                crate::ui_test::probe(format!("plugin-command:{key}"), view)
                            })
                    })),
            )
            .child(
                MaterialButton::new("plugin-archive-provider")
                    .variant(ButtonVariant::Text)
                    .child(self.t("ZIP 压缩插件…", "ZIP archive plugins…"))
                    .on_click(cx.listener(|this, _, _, cx| this.open_archive_plugins(cx)))
                    .map(|view| crate::ui_test::probe("plugin-archive-provider", view)),
            )
            .when(!self.plugin_workbench.owned_tasks.is_empty(), |d| {
                d.child(self.render_plugin_task_history(cx))
            })
            .into_any_element()
    }

    pub(super) fn render_code_plugins(&self, cx: &mut Context<Self>) -> AnyElement {
        let category = self.plugin_editor.category;
        let mut content = div().flex().flex_col().gap_3().child(div().text_size(px(17.)).font_weight(FontWeight::MEDIUM).child(self.t("功能插件", "Code plugins")))
            .child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(self.t(
                "按声明授权：所选文件读取；压缩插件只读取本次确认的输入树并写入受控归档。不能访问其他路径、网络、命令或凭据。授权可随时撤回。",
                "Grant declared permissions: selected-file read, or the reviewed archive input and controlled output. No other paths, network, shell or credentials. Revoke access at any time.")))
            .when(!self.services.plugins.helper_available(), |d| d.child(div().text_color(color(ColorRole::ERROR)).child(self.t("未找到插件运行助手，请安装完整应用包；文件浏览不受影响。", "Plugin helper missing. Install the complete app package. File browsing is unaffected."))));
        for package in &self.plugin_workbench.registry.installed {
            if (package.source == PluginSource::Official) != (category == PluginCategory::Official)
            {
                continue;
            }
            let grant = package.manifest.id.clone();
            let disable = grant.clone();
            let rollback = grant.clone();
            let remove = grant.clone();
            let granted = !package.granted.is_empty();
            let capabilities = package.manifest.capabilities.clone();
            content = content.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded(px(12.))
                    .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                    .child(div().font_weight(FontWeight::MEDIUM).child(format!(
                        "{} · {}",
                        package.manifest.name, package.manifest.version
                    )))
                    .child(
                        div()
                            .text_size(px(13.))
                            .child(package.manifest.description.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(format!(
                                "{} · API {} · {}",
                                package.manifest.id,
                                package.manifest.api_version,
                                if package.enabled {
                                    self.t("已启用", "Enabled")
                                } else if granted || package.manifest.capabilities.is_empty() {
                                    self.t("已停用", "Disabled")
                                } else {
                                    self.t("等待授权", "Permission required")
                                }
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                MaterialButton::new(format!("code-enable:{grant}"))
                                    .variant(ButtonVariant::Tonal)
                                    .disabled(self.plugin_workbench.busy || package.enabled)
                                    .child(
                                        if capabilities.contains(&Capability::ArchiveInputRead) {
                                            self.t(
                                                "授权归档输入/输出并启用",
                                                "Grant archive input/output & enable",
                                            )
                                        } else if capabilities.is_empty() {
                                            self.t("启用", "Enable")
                                        } else {
                                            self.t(
                                                "允许读取所选文件并启用",
                                                "Grant selected-file read & enable",
                                            )
                                        },
                                    )
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let id = grant.clone();
                                        let capabilities = capabilities.clone();
                                        let disable = super::reviewed::enable_conflicts(
                                            &this.plugin_workbench.registry,
                                            &id,
                                        );
                                        let label = if disable.is_empty() {
                                            this.t("授权并启用", "Grant & enable")
                                        } else {
                                            this.t(
                                                "停用列明的互斥插件并启用",
                                                "Disable listed conflicts & enable",
                                            )
                                        };
                                        this.review_code_plugins(
                                            vec![
                                                PluginChange::Grant {
                                                    plugin_id: id.clone(),
                                                    granted: capabilities,
                                                },
                                                PluginChange::SetEnabled {
                                                    plugin_id: id,
                                                    enabled: true,
                                                },
                                            ],
                                            disable,
                                            label,
                                            cx,
                                        );
                                    }))
                                    .map(|v| {
                                        crate::ui_test::probe(
                                            format!("code-enable:{}", package.manifest.id),
                                            v,
                                        )
                                    }),
                            )
                            .child(
                                MaterialButton::new(format!("code-disable:{disable}"))
                                    .variant(ButtonVariant::Text)
                                    .disabled(
                                        self.plugin_workbench.busy
                                            || (!package.enabled && !granted),
                                    )
                                    .child(self.t("停用并撤回权限", "Disable & revoke"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let id = disable.clone();
                                        this.review_code_plugins(
                                            vec![
                                                PluginChange::SetEnabled {
                                                    plugin_id: id.clone(),
                                                    enabled: false,
                                                },
                                                PluginChange::Grant {
                                                    plugin_id: id,
                                                    granted: vec![],
                                                },
                                            ],
                                            vec![],
                                            this.t("停用并撤回权限", "Disable & revoke"),
                                            cx,
                                        );
                                    }))
                                    .map(|v| {
                                        crate::ui_test::probe(
                                            format!("code-disable:{}", package.manifest.id),
                                            v,
                                        )
                                    }),
                            )
                            .when(package.previous.is_some(), |d| {
                                d.child(
                                    MaterialButton::new(format!("code-rollback:{rollback}"))
                                        .variant(ButtonVariant::Text)
                                        .child(self.t("恢复上一版本", "Restore previous version"))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let id = rollback.clone();
                                            this.review_code_plugins(
                                                vec![PluginChange::Rollback { plugin_id: id }],
                                                vec![],
                                                this.t("恢复上一版本", "Restore previous version"),
                                                cx,
                                            );
                                        }))
                                        .map(|view| {
                                            crate::ui_test::probe(
                                                format!("code-rollback:{}", package.manifest.id),
                                                view,
                                            )
                                        }),
                                )
                            })
                            .child(
                                MaterialButton::new(format!("code-uninstall:{remove}"))
                                    .variant(ButtonVariant::Text)
                                    .disabled(self.plugin_workbench.busy)
                                    .child(self.t("卸载", "Uninstall"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let id = remove.clone();
                                        this.review_code_plugins(
                                            vec![PluginChange::Uninstall { plugin_id: id }],
                                            vec![],
                                            this.t("卸载此插件", "Uninstall this plugin"),
                                            cx,
                                        );
                                    }))
                                    .map(|v| {
                                        crate::ui_test::probe(
                                            format!("code-uninstall:{}", package.manifest.id),
                                            v,
                                        )
                                    }),
                            ),
                    )
                    .child(self.render_plugin_relations(package, cx)),
            );
        }
        if category == PluginCategory::Official
            && let Some(directory) = bundled_directory()
        {
            for package in &self.plugin_workbench.available {
                let id = &package.manifest.id;
                let path = directory.join(&package.file);
                if self
                    .plugin_workbench
                    .offers_bundled_install(&package.manifest)
                {
                    content = content.child(
                        div().min_w_0().p_3().rounded(px(12.)).bg(color(ColorRole::SURFACE_CONTAINER_LOW)).flex().items_center().gap_3()
                        .child(div().min_w_0().flex_1().flex().flex_col().gap_1()
                            .child(div().text_size(px(15.)).child(format!("{} · {}", package.manifest.name, package.manifest.version)))
                            .child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(package.manifest.description.clone()))
                            .child(div().text_size(px(13.)).child(if package.manifest.capabilities.contains(&Capability::ArchiveInputRead) {
                                self.t("读取归档输入并写入受控暂存输出 · 启用前需授权", "Read archive input and write controlled staging output · Permission required before enabling")
                            } else if package.manifest.capabilities.is_empty() {
                                self.t("无需文件内容读取权限", "No file-content access required")
                            } else { self.t("读取所选文件 · 启用前需授权", "Selected file access · Permission required before enabling") })))
                        .child(MaterialButton::new(format!("code-install:{id}"))
                            .variant(ButtonVariant::Tonal)
                            .disabled(self.plugin_workbench.busy)
                            .child(self.t("安装随附版本", "Install bundled version"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.install_code_plugin_path(
                                    path.clone(),
                                    PluginSource::Official,
                                    cx,
                                )
                            }))
                            .map(|v| crate::ui_test::probe(format!("code-install:{id}"), v))),
                    );
                }
            }
        }
        content
            .child(self.render_zip_providers(cx))
            .child(
                MaterialButton::new("code-refresh")
                    .variant(ButtonVariant::Text)
                    .child(self.t("刷新插件与诊断", "Refresh plugins & diagnostics"))
                    .on_click(cx.listener(|this, _, _, cx| this.reload_code_plugins(cx))),
            )
            .children(
                self.plugin_workbench
                    .diagnostics
                    .iter()
                    .rev()
                    .take(3)
                    .map(|message| {
                        div()
                            .text_size(px(13.))
                            .text_color(color(ColorRole::ERROR))
                            .child(message.clone())
                    }),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{BundledPackage, PluginWorkbench};

    #[test]
    fn a_different_bundled_version_keeps_a_manual_install_path_without_changing_grants() {
        let manifest = aether_plugin_protocol::PluginManifest::parse_json(include_bytes!(
            "../../../../../examples/plugin-data-preview/aether-plugin.json"
        ))
        .unwrap();
        let mut workbench = PluginWorkbench::default();
        assert!(workbench.offers_bundled_install(&manifest));
        for source in [
            aether_core::plugins::PluginSource::Official,
            aether_core::plugins::PluginSource::Local,
        ] {
            for version in ["0.1.0", "0.1.1", "0.1.2", "1.0.0"] {
                let mut installed = manifest.clone();
                installed.version = version.into();
                workbench
                    .registry
                    .install(installed, "a".repeat(64), source)
                    .unwrap();
                workbench
                    .registry
                    .grant(&manifest.id, manifest.capabilities.clone())
                    .unwrap();
                workbench.registry.set_enabled(&manifest.id, true).unwrap();
                let before = workbench.registry.clone();
                assert_eq!(
                    workbench.offers_bundled_install(&manifest),
                    version != manifest.version,
                    "{source:?} version {version}"
                );
                assert_eq!(workbench.registry, before);
            }
        }
    }

    #[test]
    fn a_failed_reload_withdraws_cached_install_entries_and_can_recover() {
        let mut workbench = PluginWorkbench::default();
        let package = BundledPackage {
            file: "checksum.aether-plugin".into(),
            manifest: aether_plugin_protocol::PluginManifest::parse_json(include_bytes!(
                "../../../../../examples/plugin-checksum/aether-plugin.json"
            ))
            .unwrap(),
        };
        let theme = aether_core::theme_plugins::ThemePackage::parse(include_bytes!(
            "../../../../../plugins/themes/chinese-colors.json"
        ))
        .unwrap();
        workbench.update_catalog(Ok(vec![package.clone()]), Ok(Some(theme.clone())));
        assert_eq!(workbench.available.len(), 1);
        assert!(workbench.available_theme.is_some());
        workbench.update_catalog(Err("Invalid catalog".into()), Err("Invalid theme".into()));
        assert!(workbench.available.is_empty());
        assert!(workbench.available_theme.is_none());
        assert_eq!(workbench.diagnostics.len(), 2);
        workbench.update_catalog(Ok(vec![package]), Ok(Some(theme)));
        assert_eq!(workbench.available.len(), 1);
        assert!(workbench.available_theme.is_some());
        assert!(workbench.registry.installed.is_empty());
    }
}
