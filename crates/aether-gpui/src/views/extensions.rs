use crate::{
    app::{Dialog, Explorer},
    state::extensions::import_actions,
    views::icon,
};
use aether_platform::{
    dialogs,
    terminal::{self, ExecutionPlan, ExtensionAction},
};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
use serde_json::{Value, json};

#[derive(Default)]
pub struct ExtensionEditor {
    pub id: Option<String>,
    pub kind: String,
    pub current_directory: bool,
    pub enabled: bool,
    pub confirm: bool,
    pub pending_review: bool,
    pub plan: Option<ExecutionPlan>,
}

impl Explorer {
    pub fn extension_actions(&self) -> Vec<ExtensionAction> {
        self.settings
            .values
            .get("contextMenuExtensions")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default()
    }
    pub fn render_extensions(&self, cx: &mut Context<Self>) -> AnyElement {
        div().flex().flex_col().gap_4()
            .child(div().text_size(px(24.)).font_weight(FontWeight::MEDIUM).child(self.t("扩展动作", "Extension actions")))
            .child(div().text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(self.t("为文件菜单添加终端、命令或网页动作。导入后先审阅，再启用。", "Add terminal, command, or web actions to the file menu. Review imported actions before enabling them.")))
            .child(div().flex().flex_wrap().gap_2()
                .child(MaterialButton::new("add-extension").variant(ButtonVariant::Tonal).icon(icon("add")).child(self.t("添加动作", "Add action")).on_click(cx.listener(|this,_,window,cx|this.edit_extension(None,window,cx))))
                .child(MaterialButton::new("import-extensions").variant(ButtonVariant::Outlined).child(self.t("导入 JSON", "Import JSON")).on_click(cx.listener(|this,_,_,cx|this.import_extensions(cx))))
                .child(MaterialButton::new("export-extensions").variant(ButtonVariant::Outlined).child(self.t("导出 JSON", "Export JSON")).on_click(cx.listener(|this,_,_,cx|this.export_extensions(cx)))))
            .children(self.extension_actions().into_iter().enumerate().map(|(index,action)|{
                let edit=action.clone(); let toggle=action.id.clone(); let delete=action.id.clone();
                div().p_4().rounded(px(16.)).bg(color(ColorRole::SURFACE_CONTAINER_LOW)).flex().flex_col().gap_2()
                    .child(div().flex().items_center().gap_2().child(icon("extension")).child(div().flex_1().child(action.label.clone()))
                        .child(MaterialSwitch::new(("extension-enabled",index),self.t("启用动作", "Enable action")).checked(action.enabled).disabled(action.pending_review).on_change(cx.listener(move|this,on:&bool,_,cx|this.update_extension(&toggle,Some(*on),cx)))))
                    .child(div().text_size(px(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(if action.pending_review {this_text(self,"等待审阅", "Awaiting review").to_owned()}else{action.action_type.clone()}))
                    .child(div().text_size(px(12.)).child(match action.action_type.as_str(){"url"=>action.url_template.clone(),"terminal"=>format!("{} {}",action.terminal_app,action.terminal_args),_=>action.command.clone()}))
                    .child(div().flex().gap_2()
                        .child(MaterialButton::new(("edit-extension",index)).variant(ButtonVariant::Text).child(if action.pending_review{self.t("审阅并编辑", "Review and edit")}else{self.t("编辑", "Edit")}).on_click(cx.listener(move|this,_,window,cx|this.edit_extension(Some(edit.clone()),window,cx))))
                        .child(MaterialButton::new(("delete-extension",index)).variant(ButtonVariant::Text).child(self.t("删除", "Delete")).on_click(cx.listener(move|this,_,_,cx|this.update_extension(&delete,None,cx)))))
            })).into_any_element()
    }
    pub fn edit_extension(
        &mut self,
        action: Option<ExtensionAction>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_dialog(Dialog::Extension, window, cx);
        self.extension = ExtensionEditor {
            id: action.as_ref().map(|a| a.id.clone()),
            kind: action
                .as_ref()
                .map(|a| a.action_type.clone())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "terminal".into()),
            current_directory: action
                .as_ref()
                .is_some_and(|a| a.working_directory == "current"),
            enabled: action
                .as_ref()
                .is_none_or(|a| a.enabled || a.pending_review),
            confirm: action.as_ref().is_none_or(|a| a.confirm_execution),
            pending_review: action.as_ref().is_some_and(|a| a.pending_review),
            plan: None,
        };
        for (key, value) in [
            (
                "extension-label",
                action.as_ref().map(|a| a.label.clone()).unwrap_or_default(),
            ),
            (
                "extension-terminal",
                action
                    .as_ref()
                    .map(|a| a.terminal_app.clone())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| self.settings.string("terminalApp").into()),
            ),
            (
                "extension-command",
                action
                    .as_ref()
                    .map(|a| {
                        if a.action_type == "terminal" {
                            a.terminal_args.clone()
                        } else {
                            a.command.clone()
                        }
                    })
                    .unwrap_or_default(),
            ),
            (
                "extension-url",
                action
                    .as_ref()
                    .map(|a| a.url_template.clone())
                    .unwrap_or_default(),
            ),
        ] {
            self.form[key].update(cx, |state, cx| state.set_value(value, window, cx));
        }
        self.form["extension-label"]
            .focus_handle(cx)
            .focus(window, cx);
    }
    pub fn render_extension_editor(&self, cx: &mut Context<Self>) -> AnyElement {
        div().flex().flex_col().gap_3()
            .when(self.extension.pending_review,|d|d.child(div().text_color(color(ColorRole::TERTIARY)).child(self.t("请检查完整命令与目标。保存即表示已审阅此动作。", "Check the complete command and destination. Saving marks this action as reviewed."))))
            .child(TextField::new("extension-label-field",&self.form["extension-label"]).label(self.t("菜单名称", "Menu label")).outlined().w_full())
            .child(div().flex().flex_wrap().gap_2().children([("terminal","终端","Terminal"),("shell","命令","Command"),("url","网页","Web URL"),("ai-assistant","智能整理","Smart Organize"),("ai-history","历史","History"),("calculate-hash","SHA-256","SHA-256")].into_iter().enumerate().map(|(i,(kind,zh,en))|MaterialButton::new(("extension-kind",i)).variant(if self.extension.kind==kind{ButtonVariant::Tonal}else{ButtonVariant::Outlined}).button_size(ButtonSize::Small).child(self.t(zh,en)).on_click(cx.listener(move|this,_,_,cx|{this.extension.kind=kind.into();cx.notify();})))))
            .when(self.extension.kind=="terminal",|d|d.child(TextField::new("extension-terminal-field",&self.form["extension-terminal"]).label(self.t("终端应用", "Terminal application")).outlined().w_full()))
            .when(matches!(self.extension.kind.as_str(),"shell"|"terminal"),|d|d.child(TextField::new("extension-command-field",&self.form["extension-command"]).label(self.t("命令模板", "Command template")).outlined().w_full()).child(div().text_size(px(12.)).child(self.t("变量：{path} {dir} {name} {currentPath}。变量自动转义，请勿再加引号。", "Variables: {path} {dir} {name} {currentPath}. Variables are escaped automatically; do not surround them with quotes."))))
            .when(self.extension.kind=="url",|d|d.child(TextField::new("extension-url-field",&self.form["extension-url"]).label(self.t("网址模板", "URL template")).outlined().w_full()))
            .child(MaterialSwitch::new("extension-cwd",self.t("以当前目录执行", "Use current folder")).show_label(true).checked(self.extension.current_directory).on_change(cx.listener(|this,on:&bool,_,cx|{this.extension.current_directory = *on;cx.notify();})))
            .child(MaterialSwitch::new("extension-confirm",self.t("执行前确认", "Confirm before running")).show_label(true).checked(self.extension.confirm).on_change(cx.listener(|this,on:&bool,_,cx|{this.extension.confirm = *on;cx.notify();})))
            .child(MaterialSwitch::new("extension-enabled-edit",self.t("启用动作", "Enable action")).show_label(true).checked(self.extension.enabled).on_change(cx.listener(|this,on:&bool,_,cx|{this.extension.enabled = *on;cx.notify();})))
            .child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(self.t(
                "启用前请自行完成命令、脚本和网址的安全性审查。执行前确认只展示内容，不代表已通过安全检查。",
                "Review commands, scripts and URLs for safety yourself before enabling them. The confirmation preview displays the content; it does not certify its safety.",
            )))
            .into_any_element()
    }
    pub fn save_extension(&mut self, cx: &mut Context<Self>) {
        let command = self.input("extension-command", cx);
        let action = json!({"id":self.extension.id.clone().unwrap_or_else(crate::state::extensions::new_action_id),"label":self.input("extension-label",cx),"enabled":self.extension.enabled,"actionType":self.extension.kind,"terminalApp":self.input("extension-terminal",cx),"terminalArgs":if self.extension.kind=="terminal"{command.clone()}else{String::new()},"command":if self.extension.kind=="shell"{command}else{String::new()},"urlTemplate":self.input("extension-url",cx),"workingDirectory":if self.extension.current_directory{"current"}else{"selection"},"confirmExecution":self.extension.confirm,"pendingReview":false});
        let mut actions = self
            .settings
            .values
            .get("contextMenuExtensions")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if let Some(index) = actions.iter().position(|a| a["id"] == action["id"]) {
            actions[index] = action;
        } else {
            actions.push(action);
        }
        let mut draft = self.settings.clone();
        match draft.set("contextMenuExtensions", Value::Array(actions.clone())) {
            Ok(()) => {
                self.set_setting("contextMenuExtensions", Value::Array(actions), cx);
                self.dialog = None;
            }
            Err(error) => self.dialog_error = Some(crate::i18n::display_error(error)),
        }
        cx.notify();
    }
    fn update_extension(&mut self, id: &str, enabled: Option<bool>, cx: &mut Context<Self>) {
        let mut actions = self
            .settings
            .values
            .get("contextMenuExtensions")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if let Some(on) = enabled {
            for action in &mut actions {
                if action["id"].as_str() == Some(id) {
                    action["enabled"] = on.into();
                }
            }
        } else {
            actions.retain(|a| a["id"].as_str() != Some(id));
        }
        self.set_setting("contextMenuExtensions", Value::Array(actions), cx);
    }
    fn import_extensions(&mut self, cx: &mut Context<Self>) {
        self.native_dialog(
            dialogs::choose_files(false, &["json"]),
            cx,
            move |this, result, cx| {
                let path = match result {
                    Ok(paths) => paths.into_iter().next(),
                    Err(e) => {
                        this.error = Some(crate::i18n::display_error(e));
                        return;
                    }
                };
                let Some(path) = path else { return };
                let current = this
                    .settings
                    .values
                    .get("contextMenuExtensions")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                this.job(
                    move || {
                        if std::fs::metadata(&path)
                            .map_err(crate::i18n::UiError::from)?
                            .len()
                            > 4 * 1024 * 1024
                        {
                            return Err("扩展配置不能超过 4 MiB。".into());
                        }
                        let bytes = std::fs::read(path).map_err(crate::i18n::UiError::from)?;
                        import_actions(&current, &bytes)
                    },
                    |this, result, cx| match result {
                        Ok(actions) => {
                            this.set_setting("contextMenuExtensions", Value::Array(actions), cx);
                            this.show_notice(
                                this.t(
                                    "已导入，审阅后方可启用",
                                    "Imported. Review each action before enabling it.",
                                ),
                                cx,
                            );
                        }
                        Err(e) => this.error = Some(e),
                    },
                    cx,
                );
            },
        );
    }
    fn export_extensions(&mut self, cx: &mut Context<Self>) {
        self.native_dialog(
            dialogs::save_file(None, "Aether-extensions.json"),
            cx,
            move |this, result, cx| {
                let path = match result {
                    Ok(path) => path,
                    Err(e) => {
                        this.error = Some(crate::i18n::display_error(e));
                        return;
                    }
                };
                let Some(path) = path else { return };
                let actions = this
                    .settings
                    .values
                    .get("contextMenuExtensions")
                    .cloned()
                    .unwrap_or_else(|| json!([]));
                this.job(
                    move || {
                        let contents = serde_json::to_vec_pretty(&actions)
                            .map_err(crate::i18n::UiError::from)?;
                        let plan = aether_core::operations::prepare_operation(
                            aether_core::operations::FileOperation::CreateFile {
                                parent: path.parent().ok_or("请选择保存目录。")?.into(),
                                name: path.file_name().ok_or("请输入文件名。")?.into(),
                                contents,
                            },
                            aether_core::ConflictStrategy::Replace,
                        )
                        .map_err(crate::i18n::UiError::from)?
                        .confirm();
                        let result = aether_core::operations::execute_operation(
                            &plan,
                            &aether_platform::NativeAtomicFs,
                            &aether_platform::NativeTrash,
                            &Default::default(),
                        );
                        if result.state == aether_core::TaskState::Failed {
                            return Err(result
                                .effects
                                .into_iter()
                                .find_map(|effect| effect.error)
                                .map(crate::i18n::UiError::from)
                                .unwrap_or_else(|| "导出未完成，请重试。".into()));
                        }
                        Ok(())
                    },
                    |this, result, cx| match result {
                        Ok(()) => this.show_notice(
                            this.t("扩展配置已导出", "Extension configuration exported"),
                            cx,
                        ),
                        Err(e) => this.error = Some(e),
                    },
                    cx,
                );
            },
        );
    }
    pub fn invoke_extension(
        &mut self,
        action: ExtensionAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !action.enabled || action.pending_review {
            return;
        }
        match action.action_type.as_str() {
            "ai-assistant" => {
                self.show_dialog(Dialog::AI, window, cx);
                return;
            }
            "ai-history" => {
                self.page = crate::state::Page::History;
                self.refresh_history(cx);
                return;
            }
            "calculate-hash" => {
                self.calculate_selected_hash(window, cx);
                return;
            }
            _ => {}
        }
        let Some(current) = self.local_directory() else {
            return;
        };
        let selection = self.selected().first().map(|e| e.path.clone());
        let confirm = action.confirm_execution;
        self.job(
            move || {
                Ok(terminal::prepare_extension(
                    &action,
                    selection.as_deref(),
                    &current,
                ))
            },
            move |this, result, cx| match result {
                Ok(Ok(plan)) => {
                    this.extension.plan = Some(plan);
                    if confirm {
                        this.dialog = Some(Dialog::ExtensionRun);
                    } else {
                        this.execute_extension(cx);
                    }
                }
                Ok(Err(error)) => this.error = Some(crate::i18n::terminal_error(&error)),
                Err(_) => {
                    this.error = Some(crate::i18n::tr(
                        "终端或扩展动作未能执行，请检查所选应用和命令。",
                    ))
                }
            },
            cx,
        );
    }
    pub fn execute_extension(&mut self, cx: &mut Context<Self>) {
        let Some(plan) = self.extension.plan.take() else {
            return;
        };
        self.dialog = None;
        let is_terminal = plan.is_terminal();
        if !is_terminal {
            self.show_notice(self.t("扩展动作已启动", "Extension action started"), cx);
        }
        self.job(
            move || {
                Ok((|| -> aether_core::Result<()> {
                    let mut handle = terminal::execute_confirmed(plan.confirm())?;
                    while !handle.is_finished()? {
                        std::thread::sleep(std::time::Duration::from_millis(250));
                    }
                    Ok(())
                })())
            },
            move |this, result, cx| match result {
                Ok(Ok(())) => {
                    let message = if is_terminal {
                        crate::i18n::tr("终端已打开")
                    } else {
                        this.t("扩展动作已完成", "Extension action completed")
                    };
                    this.show_notice(message, cx)
                }
                Ok(Err(error)) => this.error = Some(crate::i18n::terminal_error(&error)),
                Err(_) => {
                    this.error = Some(crate::i18n::tr(
                        "终端或扩展动作未能执行，请检查所选应用和命令。",
                    ))
                }
            },
            cx,
        );
    }
    pub fn calculate_selected_hash(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let command = self
            .plugin_workbench
            .registry
            .installed
            .iter()
            .filter(|p| p.enabled && p.manifest.id == "example.checksum")
            .find_map(|p| {
                p.manifest
                    .contributes
                    .commands
                    .iter()
                    .find(|c| c.id == "calculate")
                    .map(|c| {
                        (
                            aether_plugin_protocol::ContributionRef {
                                kind: aether_plugin_protocol::ContributionKind::Command,
                                plugin_id: p.manifest.id.clone(),
                                contribution_id: c.id.clone(),
                            },
                            c.title.clone(),
                        )
                    })
            });
        if let Some((reference, title)) = command {
            self.run_plugin_contribution(reference, title, window, cx);
        } else {
            self.page = crate::state::Page::Settings;
            self.settings_section = 8;
            self.plugin_editor.category = crate::views::plugins::PluginCategory::Official;
            self.show_notice(
                self.t(
                    "请先安装并授权 SHA-256 功能插件",
                    "Install and grant the SHA-256 plugin first",
                ),
                cx,
            );
        }
    }
}
fn this_text(this: &Explorer, zh: &'static str, en: &'static str) -> String {
    this.t(zh, en)
}
