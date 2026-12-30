use super::{contributions::ContributionContext, *};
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
    pub(super) command_catalog: aether_plugin_runtime::installation::CommandCatalog,
    pub(crate) file_views: Vec<(
        crate::state::file_view::ViewRef,
        std::sync::Arc<aether_plugin_protocol::file_view::FileView>,
    )>,
    pub registry: CodePluginRegistry,
    pub profiles: WorkbenchProfiles,
    pub busy: bool,
    pub commands_open: bool,
    pub result_open: bool,
    pub task: Option<String>,
    pub rename_review: Option<(String, std::sync::Arc<aether_core::plans::RenameReview>)>,
    pub owned_tasks: Vec<String>,
    pub(super) directory_tasks: std::collections::HashMap<String, String>,
    pub history_open: bool,
    pub reload_generation: u64,
    pub table: Option<std::sync::Arc<TableUpdate>>,
    pub(super) directory: Option<aether_core::DirectoryResult>,
    pub task_error: Option<String>,
    pub filter: String,
    pub visible: Vec<usize>,
    pub sort: Option<(usize, bool)>,
    pub widths: Vec<f32>,
    pub(super) manual_widths: bool,
    pub selected_row: Option<usize>,
    pub scroll: UniformListScrollHandle,
    pub diagnostics: Vec<String>,
    pub available: Vec<BundledPackage>,
    pub(super) optional_skin: Option<super::discovery::OptionalSkin>,
    pub available_themes: Vec<aether_core::theme_plugins::ThemePackage>,
    pub available_materials: Vec<aether_core::material_plugins::MaterialPackage>,
    pub review: Option<super::reviewed::ReviewedPluginChange>,
    pub review_label: String,
}

impl PluginWorkbench {
    pub(in crate::views) fn directory_root(&self) -> Option<&aether_core::SnapshotItem> {
        self.directory.as_ref()?.as_ref().ok()
    }

    pub(in crate::views) fn showing_table(&self) -> bool {
        self.table.is_some()
            && (self.result_open || self.commands_open)
            && !(self.directory.is_some() && self.commands_open)
    }

    pub(in crate::views) fn showing_directory_table(&self) -> bool {
        self.directory.is_some() && self.showing_table()
    }

    pub(crate) fn file_view(
        &self,
        key: &crate::state::file_view::ViewRef,
    ) -> Option<std::sync::Arc<aether_plugin_protocol::file_view::FileView>> {
        self.file_views
            .iter()
            .find(|(id, _)| id == key)
            .map(|(_, view)| view.clone())
    }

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
        themes: Result<Vec<aether_core::theme_plugins::ThemePackage>, crate::i18n::UiError>,
        materials: Result<
            Vec<aether_core::material_plugins::MaterialPackage>,
            crate::i18n::UiError,
        >,
    ) {
        self.available.clear();
        self.available_themes.clear();
        self.available_materials.clear();
        match materials {
            Ok(packages) => self.available_materials = packages,
            Err(error) => self.diagnostics.push(crate::i18n::display_error(error)),
        }
        match available {
            Ok(packages) => self.available = packages,
            Err(error) => self.diagnostics.push(error),
        }
        match themes {
            Ok(packages) => {
                self.available_themes = packages
                    .into_iter()
                    .filter(|package| crate::theme::supports_theme_plugin(&package.id))
                    .collect()
            }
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

pub(super) fn available_packages() -> Result<Vec<BundledPackage>, String> {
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
    pub(super) fn receive_code_plugins(
        &mut self,
        registry: CodePluginRegistry,
        (catalog, errors): (
            aether_plugin_runtime::installation::BrowserCatalog,
            Vec<aether_core::AppError>,
        ),
        cx: &mut Context<Self>,
    ) {
        let state = &mut self.plugin_workbench;
        if registry.revision < state.registry.revision {
            return;
        }
        state.file_views = registry
            .installed
            .iter()
            .filter(|p| p.enabled)
            .filter_map(|p| {
                let view = catalog.views.get(&p.package_hash)?;
                Some((
                    crate::state::file_view::ViewRef {
                        plugin_id: p.manifest.id.clone(),
                        package_hash: p.package_hash.clone(),
                    },
                    view.clone(),
                ))
            })
            .collect();
        state.registry = registry;
        state.command_catalog = catalog.commands;
        for error in errors {
            let message = crate::i18n::display_error(error);
            if !state.diagnostics.contains(&message) {
                state.diagnostics.push(message);
            }
        }
        self.reconcile_file_views(cx);
        self.refresh_glass_material();
    }

    pub(crate) fn reload_code_plugins(&mut self, cx: &mut Context<Self>) {
        self.plugin_workbench.reload_generation += 1;
        let generation = self.plugin_workbench.reload_generation;
        let store = self.services.store.clone();
        let service = self.services.plugins.clone();
        self.job(
            move || {
                let registry = store.load_code_plugins()?;
                Ok((
                    service.browser_catalog(&registry),
                    registry,
                    store.load_workbench_profiles()?,
                    store.load_settings()?,
                    available_packages(),
                    super::themes::available_packages(),
                    super::materials::available_packages(),
                    super::discovery::optional_skin(),
                ))
            },
            move |this, result, cx| {
                if this.plugin_workbench.reload_generation != generation {
                    return;
                }
                match result {
                    Ok((
                        catalog,
                        registry,
                        profiles,
                        settings,
                        available,
                        theme,
                        materials,
                        skin,
                    )) => {
                        this.receive_code_plugins(registry, catalog, cx);
                        if profiles.revision >= this.plugin_workbench.profiles.revision {
                            this.plugin_workbench.profiles = profiles;
                        }
                        this.receive_workbench_settings(settings, cx);
                        this.plugin_workbench.optional_skin = skin;
                        this.plugin_workbench
                            .update_catalog(available, theme, materials);
                        // 设置与目录并行加载，后到的目录也要触发旧内置主题同步。
                        if this.theme_binding_slot.is_some() {
                            this.apply_theme(cx);
                        }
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
        self.review_package_path(path, Some(source), cx);
    }

    pub(crate) fn review_plugin_collection_path(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.review_package_path(path, None, cx);
    }

    fn review_package_path(
        &mut self,
        path: PathBuf,
        single_source: Option<PluginSource>,
        cx: &mut Context<Self>,
    ) {
        use super::reviewed::ReviewedPluginChange;
        use std::sync::Arc;
        if self.plugin_workbench.busy {
            return;
        }
        self.plugin_workbench.busy = true;
        let service = self.services.plugins.clone();
        self.job(
            move || {
                let mut bytes = Vec::new();
                let limit = if single_source.is_some() {
                    aether_plugin_protocol::package::MAX_PACKAGE_BYTES
                } else {
                    aether_plugin_protocol::collection::LIMIT
                };
                std::fs::File::open(&path)?
                    .take((limit + 1) as u64)
                    .read_to_end(&mut bytes)?;
                Ok(match single_source {
                    Some(source) => ReviewedPluginChange::Install(Arc::new(
                        service.review_install_enabled(&bytes, source)?,
                    )),
                    None => {
                        ReviewedPluginChange::Official(Arc::new(service.review_collection(&bytes)?))
                    }
                })
            },
            |this, result, cx| {
                this.plugin_workbench.busy = false;
                match result {
                    Ok(_) if this.dialog.is_some() => (),
                    Ok(review) => this.show_plugin_review(
                        review,
                        this.t("安装并启用", "Install & enable"),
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
            move || {
                service
                    .change(change)
                    .map(|registry| (service.browser_catalog(&registry), registry))
                    .map_err(Into::into)
            },
            |this, result, cx| {
                this.plugin_workbench.busy = false;
                match result {
                    Ok((catalog, registry)) => {
                        this.receive_code_plugins(registry, catalog, cx);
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
        // 另一窗口可能已提交方案，当前窗口还没收到重载事件。
        match self.services.store.workbench_revision() {
            Ok(revision) if revision == self.plugin_workbench.profiles.revision => (),
            Ok(_) => {
                self.reload_code_plugins(cx);
                self.show_notice(
                    self.t(
                        "工作台已变化，请重新选择命令。",
                        "Workbench changed. Choose the command again.",
                    ),
                    cx,
                );
                return;
            }
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
                return;
            }
        }
        let context = ContributionContext::for_pane(self.tab().pane());
        if !context.can_run()
            || !self
                .plugin_workbench
                .applicable_entries(&context)
                .iter()
                .any(|entry| entry.reference == contribution)
        {
            self.show_notice(
                self.t(
                    "当前选区不适用于此插件，请重新选择文件。",
                    "This plugin cannot use the current selection. Select files again.",
                ),
                cx,
            );
            return;
        }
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
                invocation.require_revision(self.plugin_workbench.registry.revision)?;
                invocation.require_workbench_revision(self.plugin_workbench.profiles.revision)?;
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
        if self.plugin_workbench.table.is_some() || self.plugin_workbench.task_error.is_some() {
            return;
        }
        let Some(id) = self.plugin_workbench.task.as_ref() else {
            return;
        };
        let Some(task) = self.services.tasks.task(id) else {
            return;
        };
        if let Some(result) = task.plugin_result
            && (result.error.is_some() || result.table.is_some())
        {
            self.plugin_workbench.task_error = result.error.map(crate::i18n::display_error);
            if let Some(table) = result.table {
                if let Some(Ok(root)) = &task.directory {
                    self.plugin_workbench.directory_tasks.insert(
                        aether_core::Location::Snapshot(root.clone()).stable_key(),
                        task.id,
                    );
                }
                self.plugin_workbench.directory = task.directory;
                self.plugin_workbench.widths.clear();
                self.plugin_workbench.manual_widths = false;
                self.plugin_workbench.table = Some(table);
                self.filter_plugin_results();
            }
            cx.notify();
        }
    }

    pub(crate) fn render_plugin_command_trigger(
        &self,
        overflow: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.toolbar_action_button(
            "plugin-commands",
            "extension",
            "插件工作台",
            "Plugin workbench",
            overflow,
            None,
        )
        .on_click(cx.listener(|this, _, _, cx| this.show_plugin_commands(cx)))
        .map(|view| crate::ui_test::probe("plugin-commands", view))
        .into_any_element()
    }

    pub(crate) fn render_plugin_commands(&self, cx: &mut Context<Self>) -> AnyElement {
        let pane = self.tab().pane();
        let selected = pane.selection.targets();
        let context = ContributionContext::for_pane(pane);
        let commands = self.plugin_workbench.commands(pane, &context);
        let hint = if commands.is_empty() {
            if self
                .plugin_workbench
                .registry
                .installed
                .iter()
                .any(|p| p.enabled)
            {
                crate::i18n::tr(
                    "当前没有适用的命令。预览需选中一个支持的文件；压缩、外观等插件在对应功能中使用。",
                )
            } else {
                crate::i18n::tr("在“管理插件与方案”中启用文件命令，例如校验和或文本分析。")
            }
        } else if selected.is_empty() {
            crate::i18n::tr("返回文件，选中要处理的项目后再运行命令。")
        } else {
            crate::i18n::tr("已选 {count} 项，点击上方命令查看结果。")
                .replace("{count}", &selected.len().to_string())
        };
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children(commands.into_iter().map(|command| {
                        let key = command.key();
                        // 选区或授权更新后，旧按钮的按下事件不能在新按钮上释放。
                        MaterialButton::new(format!(
                            "plugin-command:{key}:{}:{}",
                            self.plugin_workbench.registry.revision, self.preview_generation
                        ))
                        .variant(ButtonVariant::Tonal)
                        .disabled(!context.can_run())
                        .child(command.label.clone())
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.run_file_command(&command, window, cx)
                        }))
                        .map(|view| crate::ui_test::probe(format!("plugin-command:{key}"), view))
                    })),
            )
            .when(
                self.plugin_workbench.table.is_none()
                    && self.plugin_workbench.task.is_none()
                    && self.plugin_workbench.task_error.is_none(),
                |d| {
                    d.child(
                        div()
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .child(hint)
                            .map(|v| crate::ui_test::probe("plugin-command-hint", v)),
                    )
                },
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

    pub(super) fn render_code_plugins(
        &self,
        rows: &mut PluginRows,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let category = self.plugin_editor.category;
        let mut content = div().flex().flex_col().gap_3().child(div().text_size(px(17.)).font_weight(FontWeight::MEDIUM).child(self.t("功能插件", "Code plugins")))
            .child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(self.t(
                "按声明授权：所选文件、已确认的归档输入、远程目录文件名或 AI 提示词与成功响应。不能访问其他路径、网络、命令或凭据。授权可随时撤回。",
                "Grant declared access: selected files, reviewed archive input, remote entry names or AI prompts and successful responses. No other paths, network, shell or credentials. Revoke access at any time.")))
            .when(!self.services.plugins.helper_available(), |d| d.child(div().text_color(color(ColorRole::ERROR)).child(self.t("未找到插件运行助手，请安装完整应用包；文件浏览不受影响。", "Plugin helper missing. Install the complete app package. File browsing is unaffected."))));
        for package in &self.plugin_workbench.registry.installed {
            if (package.source == PluginSource::Official) != (category == PluginCategory::Official)
            {
                continue;
            }
            let Some(row) = rows.installed(
                PluginKey::new(PluginKind::Code, package.source, &package.manifest.id),
                &[&package.manifest.name, &package.manifest.description],
            ) else {
                continue;
            };
            let grant = package.manifest.id.clone();
            let disable = grant.clone();
            let rollback = grant.clone();
            let remove = grant.clone();
            let granted = !package.granted.is_empty();
            let capabilities = package.manifest.capabilities.clone();
            let actions = div()
                .flex()
                .items_center()
                .flex_wrap()
                .max_w(px(240.))
                .gap_2()
                .when(!package.enabled, |actions| {
                    actions.child(
                        MaterialButton::new(format!("code-enable:{grant}"))
                            .variant(ButtonVariant::Tonal)
                            .disabled(self.plugin_workbench.busy || package.enabled)
                            .child(self.t("启用", "Enable"))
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
                })
                .when(package.enabled || granted, |actions| {
                    actions.child(
                        MaterialButton::new(format!("code-disable:{disable}"))
                            .variant(ButtonVariant::Text)
                            .disabled(self.plugin_workbench.busy || (!package.enabled && !granted))
                            .child(self.t("禁用", "Disable"))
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
                })
                .when(package.previous.is_some(), |d| {
                    d.child(
                        MaterialButton::new(format!("code-rollback:{rollback}"))
                            .variant(ButtonVariant::Text)
                            .child(self.t("回退", "Rollback"))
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
                .when(package.source != PluginSource::Official, |actions| {
                    actions.child(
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
                    )
                });
            content = content.child(
                div()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(self.plugin_row(
                        row,
                        "extension",
                        format!("{} · {}", package.manifest.name, package.manifest.version),
                        package.manifest.description.clone(),
                        Some(if package.enabled {
                            self.t("已启用", "Enabled")
                        } else if granted || package.manifest.capabilities.is_empty() {
                            self.t("已禁用", "Disabled")
                        } else {
                            self.t("启用前需授权", "Permission required before enabling")
                        }),
                        actions,
                        cx,
                    ))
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
                    && let Some(row) = rows.available(
                        PluginKind::Code,
                        id,
                        self.plugin_workbench
                            .registry
                            .installed
                            .iter()
                            .any(|p| p.manifest.id == *id),
                        &[&package.manifest.name, &package.manifest.description],
                    )
                {
                    content = content.child(
                        div().id(format!("code-available:{id}")).child(
                        self.plugin_row(row, "extension",
                            format!("{} · {}", package.manifest.name, package.manifest.version),
                            package.manifest.description.clone(),
                            Some(if package.manifest.capabilities.contains(&Capability::AiRequestsAdapt) {
                                self.t("读取 AI 提示词与成功响应 · 全局仅启用一个 · 启用前需授权", "AI prompts and successful responses · One global codec · Permission required before enabling")
                            } else if package.manifest.capabilities.contains(&Capability::RenamePropose) {
                                self.t("仅获取所选文件名并建议改名 · 确认后由宿主执行", "Selected names only · Aether renames after confirmation")
                            } else if package.manifest.capabilities.contains(&Capability::RemoteNamesFilter) {
                                self.t("读取远程目录文件名并筛选可见项 · 启用前需授权", "Read remote entry names and filter listings · Permission required before enabling")
                            } else if package.manifest.capabilities.contains(&Capability::ArchiveInputRead) {
                                self.t("读取归档输入并写入受控暂存输出 · 启用前需授权", "Read archive input and write controlled staging output · Permission required before enabling")
                            } else if package.manifest.capabilities.is_empty() {
                                self.t("无需文件内容读取权限", "No file-content access required")
                            } else { self.t("读取所选文件 · 启用前需授权", "Selected file access · Permission required before enabling") }),
                         MaterialButton::new(format!("code-install:{id}"))
                            .variant(ButtonVariant::Tonal)
                            .disabled(self.plugin_workbench.busy)
                            .child(self.t("安装", "Install"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.install_code_plugin_path(
                                    path.clone(),
                                    PluginSource::Official,
                                    cx,
                                )
                            }))
                            .map(|v| crate::ui_test::probe(format!("code-install:{id}"), v)), cx)),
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
    use std::path::PathBuf;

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
            "../../../../../plugins/themes/chinese-elegance-v2.json"
        ))
        .unwrap();
        let unsupported = aether_core::theme_plugins::ThemePackage::parse(include_bytes!(
            "../../../../../plugins/themes/chinese-colors.json"
        ))
        .unwrap();
        let materials = super::materials::available_packages().unwrap();
        assert!(materials.iter().any(|p| p.id == "official.toolbar-glass"));
        workbench.update_catalog(
            Ok(vec![package.clone()]),
            Ok(vec![unsupported, theme.clone()]),
            Ok(materials.clone()),
        );
        assert_eq!(workbench.available.len(), 1);
        assert_eq!(workbench.available_themes, vec![theme.clone()]);
        assert_eq!(workbench.available_materials, materials);
        workbench.update_catalog(
            Err("Invalid catalog".into()),
            Err("Invalid theme".into()),
            Err("Invalid material".into()),
        );
        assert!(workbench.available.is_empty());
        assert!(workbench.available_themes.is_empty());
        assert!(workbench.available_materials.is_empty());
        assert_eq!(workbench.diagnostics.len(), 3);
        workbench.update_catalog(Ok(vec![package]), Ok(vec![theme]), Ok(materials));
        assert_eq!(workbench.available.len(), 1);
        assert_eq!(workbench.available_themes.len(), 1);
        assert!(workbench.registry.installed.is_empty());
    }

    #[test]
    fn debug_theme_catalog_prefers_current_source_package_over_stale_resources() {
        let executable_dir = PathBuf::from("/Aether Explorer.app/Contents/MacOS");
        let directory = super::themes::theme_package_directory(&executable_dir);

        #[cfg(debug_assertions)]
        {
            let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../plugins/themes");
            assert_eq!(directory, source);
            let package = aether_core::theme_plugins::ThemePackage::parse(
                &std::fs::read(directory.join("chinese-elegance-v2.json")).unwrap(),
            )
            .unwrap();
            assert!(
                package
                    .contributes
                    .palettes
                    .iter()
                    .all(|palette| palette.colors.as_ref().is_some_and(|colors| colors.exact))
            );
        }

        #[cfg(not(debug_assertions))]
        assert_eq!(
            directory,
            executable_dir.join("../Resources/Plugins/Themes")
        );
    }
}
