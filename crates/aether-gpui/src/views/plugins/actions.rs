use super::*;
use aether_core::plugins::sidebar::{CustomItem, DirectoryTarget, SidebarLayout};
use aether_platform::dialogs;
use std::{io::Read, path::Path};

impl Explorer {
    pub(crate) fn change_plugins(
        &mut self,
        change: impl FnOnce(&mut PluginRegistry) -> aether_core::Result<()>,
        cx: &mut Context<Self>,
    ) -> bool {
        let mut registry = PluginRegistry::from_settings(&self.settings);
        if let Err(error) = change(&mut registry) {
            self.error = Some(crate::i18n::display_error(error));
            cx.notify();
            return false;
        }
        let value = serde_json::to_value(registry).expect("serializable plugin registry");
        self.set_setting("plugins", value.clone(), cx);
        self.settings.values.get("plugins") == Some(&value)
    }

    pub(crate) fn install_plugin_bytes(&mut self, bytes: &[u8], cx: &mut Context<Self>) {
        if serde_json::from_slice::<serde_json::Value>(bytes)
            .is_ok_and(|v| v["contributes"].get("skin").is_some())
        {
            self.install_skin_bytes(bytes, None, cx);
            return;
        }
        if serde_json::from_slice::<serde_json::Value>(bytes)
            .is_ok_and(|value| value["contributes"].get("fileIcons").is_some())
        {
            match aether_core::icon_plugins::IconPackage::parse(bytes) {
                Ok(package) => self.change_icon_plugins(|r| r.install(package, false), cx),
                Err(error) => {
                    self.error = Some(crate::i18n::display_error(error));
                    cx.notify();
                }
            }
            return;
        }
        if serde_json::from_slice::<serde_json::Value>(bytes)
            .is_ok_and(|value| value["contributes"].get("language").is_some())
        {
            match aether_core::language_plugins::LanguagePackage::parse(bytes) {
                Ok(package) => self.change_language_plugins(
                    |settings| aether_core::language_plugins::install(settings, &package, false),
                    cx,
                ),
                Err(error) => {
                    self.error = Some(crate::i18n::display_error(error));
                    cx.notify();
                }
            }
            return;
        }
        if serde_json::from_slice::<serde_json::Value>(bytes)
            .is_ok_and(|value| value["contributes"].get("contextMenu").is_some())
        {
            match aether_core::menu_plugins::MenuPackage::parse(bytes) {
                Ok(package) => {
                    self.change_menu_plugins(|registry| registry.install(package, false), cx)
                }
                Err(error) => {
                    self.error = Some(crate::i18n::display_error(error));
                    cx.notify();
                }
            }
            return;
        }
        if serde_json::from_slice::<serde_json::Value>(bytes)
            .is_ok_and(|value| value["contributes"].get("material").is_some())
        {
            match aether_core::material_plugins::MaterialPackage::parse(bytes) {
                Ok(package) => {
                    self.change_material_plugins(|registry| registry.install(package, false), cx)
                }
                Err(error) => {
                    self.error = Some(crate::i18n::display_error(error));
                    cx.notify();
                }
            }
            return;
        }
        if serde_json::from_slice::<serde_json::Value>(bytes)
            .is_ok_and(|value| value["contributes"].get("palettes").is_some())
        {
            match aether_core::theme_plugins::ThemePackage::parse(bytes) {
                Ok(package) if crate::theme::supports_theme_plugin(&package.id) => {
                    self.change_theme_plugins(|r| r.install(package, false), cx)
                }
                Ok(_) => {
                    self.error = Some(self.t(
                        "当前仅支持国风雅色主题插件。",
                        "Only the Chinese Elegance theme plugin is currently supported.",
                    ));
                    cx.notify();
                }
                Err(error) => {
                    self.error = Some(crate::i18n::display_error(error));
                    cx.notify();
                }
            }
            return;
        }
        match PluginPackage::parse(bytes) {
            Ok(package) => self.install_plugin_package(package, PluginCategory::Mine, cx),
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
            }
        }
    }

    pub(crate) fn choose_plugin_package(&mut self, cx: &mut Context<Self>) {
        self.choose_package_for(None, cx);
    }

    pub(super) fn choose_package_for(&mut self, skin: Option<String>, cx: &mut Context<Self>) {
        let extensions: &[&str] = if skin.is_some() {
            &["json"]
        } else {
            &["json", "aether-plugin", "aether-set"]
        };
        self.native_dialog(
            dialogs::choose_files(false, extensions),
            cx,
            move |this, result, cx| match result {
                Ok(paths) => {
                    if let Some(path) = paths.into_iter().next() {
                        if skin.is_none()
                            && path
                                .extension()
                                .is_some_and(|ext| ext.eq_ignore_ascii_case("aether-set"))
                        {
                            this.review_plugin_collection_path(path, cx);
                            return;
                        }
                        if skin.is_none()
                            && path.extension().is_some_and(|ext| ext == "aether-plugin")
                        {
                            this.install_code_plugin_path(
                                path,
                                aether_core::plugins::PluginSource::Local,
                                cx,
                            );
                            return;
                        }
                        let limit = if skin.is_some() {
                            aether_core::skin_plugins::MAX_BYTES
                        } else {
                            aether_core::language_plugins::MAX_LANGUAGE_PACKAGE_BYTES
                        };
                        this.job(
                            move || {
                                let file = std::fs::File::open(path)
                                    .map_err(crate::i18n::UiError::from)?;
                                let mut bytes = Vec::new();
                                file.take((limit + 1) as u64)
                                    .read_to_end(&mut bytes)
                                    .map_err(crate::i18n::UiError::from)?;
                                Ok(bytes)
                            },
                            move |this, result, cx| match result {
                                Ok(bytes) => match skin.as_deref() {
                                    Some(id) => this.install_skin_bytes(&bytes, Some(id), cx),
                                    None => this.install_plugin_bytes(&bytes, cx),
                                },
                                Err(error) => this.error = Some(error),
                            },
                            cx,
                        );
                    }
                }
                Err(error) => this.error = Some(crate::i18n::display_error(error)),
            },
        );
    }

    pub(super) fn install_plugin_package(
        &mut self,
        package: PluginPackage,
        category: PluginCategory,
        cx: &mut Context<Self>,
    ) {
        let id = package.id.clone();
        if self.change_plugins(
            |registry| match category {
                PluginCategory::Official => registry.install_bundled(package),
                PluginCategory::Mine | PluginCategory::Discover => registry.install(package),
            },
            cx,
        ) {
            self.plugin_editor.selected = Some(id);
            self.plugin_editor.category = category;
            self.show_notice(
                self.t("插件已安装并启用", "Plugin installed and enabled."),
                cx,
            );
        }
    }

    pub(crate) fn edit_plugin_layout(
        &mut self,
        id: &str,
        change: impl FnOnce(&mut SidebarLayout),
        cx: &mut Context<Self>,
    ) {
        self.change_plugins(
            |registry| {
                let Some(mut layout) = registry.layout(id).cloned() else {
                    return Ok(());
                };
                change(&mut layout);
                registry.configure(id, layout)
            },
            cx,
        );
    }

    pub(crate) fn add_plugin_directory(
        &mut self,
        id: &str,
        section: Section,
        path: &Path,
        cx: &mut Context<Self>,
    ) {
        let encoded = match aether_core::Settings::local_path_value(path) {
            Ok(value) => value.as_str().unwrap().to_owned(),
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
                return;
            }
        };
        let label = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .chars()
            .take(30)
            .collect::<String>();
        let item = CustomItem {
            id: uuid::Uuid::new_v4().to_string(),
            label: if label.is_empty() {
                path.display().to_string()
            } else {
                label
            },
            section,
            target: DirectoryTarget::Directory { path: encoded },
        };
        self.edit_plugin_layout(id, |layout| layout.items.push(item), cx);
    }

    pub(crate) fn choose_plugin_directory(
        &mut self,
        id: String,
        section: Section,
        cx: &mut Context<Self>,
    ) {
        self.native_dialog(
            dialogs::choose_directory(self.local_directory().as_deref()),
            cx,
            move |this, result, cx| match result {
                Ok(Some(path)) => this.add_plugin_directory(&id, section, &path, cx),
                Ok(None) => {}
                Err(error) => this.error = Some(crate::i18n::display_error(error)),
            },
        );
    }

    pub(crate) fn export_plugin_package(&mut self, id: &str, cx: &mut Context<Self>) {
        let registry = PluginRegistry::from_settings(&self.settings);
        let bytes = match registry.export(id) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
                return;
            }
        };
        self.save_plugin_json(
            &format!("{id}.aether-plugin.json"),
            bytes,
            aether_core::ConflictStrategy::Replace,
            cx,
        );
    }

    pub(in crate::views) fn export_new_package(
        &mut self,
        name: &str,
        bytes: Vec<u8>,
        cx: &mut Context<Self>,
    ) {
        self.save_plugin_json(name, bytes, aether_core::ConflictStrategy::Abort, cx);
    }

    fn save_plugin_json(
        &mut self,
        name: &str,
        bytes: Vec<u8>,
        strategy: aether_core::ConflictStrategy,
        cx: &mut Context<Self>,
    ) {
        self.native_dialog(
            dialogs::save_file(None, name),
            cx,
            move |this, result, cx| match result {
                Ok(Some(path)) => this.job(
                    move || {
                        let plan = aether_core::operations::prepare_operation(
                            aether_core::operations::FileOperation::CreateFile {
                                parent: path.parent().ok_or("请选择保存目录。")?.into(),
                                name: path.file_name().ok_or("请输入文件名。")?.into(),
                                contents: bytes,
                            },
                            strategy,
                        )
                        .map_err(crate::i18n::UiError::from)?
                        .confirm();
                        let result = aether_core::operations::execute_operation(
                            &plan,
                            &aether_platform::NativeAtomicFs,
                            &aether_platform::NativeTrash,
                            &Default::default(),
                        );
                        if result.state != aether_core::TaskState::Succeeded {
                            return Err(result
                                .effects
                                .into_iter()
                                .find_map(|effect| effect.error)
                                .map(crate::i18n::UiError::from)
                                .unwrap_or_else(|| "插件导出未完成。".into()));
                        }
                        Ok(())
                    },
                    |this, result, cx| match result {
                        Ok(()) => this.show_notice(
                            this.t("插件配置已导出", "Plugin configuration exported"),
                            cx,
                        ),
                        Err(error) => this.error = Some(error),
                    },
                    cx,
                ),
                Ok(None) => {}
                Err(error) => this.error = Some(crate::i18n::display_error(error)),
            },
        );
    }
}
