use super::*;
use aether_core::workbench::{
    WorkbenchCommandDiagnostic, WorkbenchCommandStatus, WorkbenchProfile, WorkbenchProfiles,
    command_diagnostics,
};
use aether_platform::dialogs;
use std::io::Read;

fn workbench_command_line(
    entry: &WorkbenchCommandDiagnostic,
    language: crate::i18n::Language,
) -> String {
    use WorkbenchCommandStatus::*;
    let id = &entry.command_id;
    let state = match &entry.status {
        MissingPlugin { .. } => language.text("插件未安装", "Plugin not installed"),
        Disabled => language.text("插件已停用", "Plugin disabled"),
        MissingCommand => language.text("命令缺失", "Command missing"),
        Ready { effective_id } if effective_id != id => {
            return format!(
                "{} · {id} → {effective_id}",
                language.text("已就绪", "Ready")
            );
        }
        Ready { .. } => language.text("已就绪", "Ready"),
    };
    format!("{state} · {id}")
}

fn command_summary(
    entries: &[WorkbenchCommandDiagnostic],
    language: crate::i18n::Language,
) -> String {
    let ready = entries
        .iter()
        .filter(|entry| matches!(entry.status, WorkbenchCommandStatus::Ready { .. }))
        .count();
    format!(
        "{} {ready}/{}",
        language.text("可用命令", "Commands ready"),
        entries.len()
    )
}

impl Explorer {
    fn change_workbench(
        &mut self,
        change: impl FnOnce(&mut WorkbenchProfiles) -> aether_core::Result<()> + Send + 'static,
        apply: bool,
        cx: &mut Context<Self>,
    ) {
        if self.settings_dirty || self.settings_saving || self.plugin_workbench.busy {
            self.show_notice(
                self.t(
                    "正在保存设置，请稍后重试",
                    "Settings are saving. Try again shortly.",
                ),
                cx,
            );
            return;
        }
        self.plugin_workbench.busy = true;
        let store = self.services.store.clone();
        let settings = self.settings.clone();
        let expected_profiles = self.plugin_workbench.profiles.revision;
        self.job(
            move || {
                let mut profiles = store.load_workbench_profiles()?;
                if profiles.revision != expected_profiles {
                    return Err(aether_core::AppError::new(
                        aether_core::AppErrorKind::Conflict,
                        "Workbench changed in another window; refresh before saving",
                    )
                    .into());
                }
                let revision = profiles.revision;
                change(&mut profiles)?;
                if apply {
                    let (profiles, applied) = store.apply_workbench_profile(
                        profiles.active.as_deref(),
                        revision,
                        settings.revision,
                    )?;
                    return Ok((profiles, Some(applied)));
                }
                let profiles = store.save_workbench_profiles(&profiles, revision)?;
                Ok((profiles, None))
            },
            |this, result, cx| {
                this.plugin_workbench.busy = false;
                match result {
                    Ok((profiles, applied)) => {
                        this.plugin_workbench.profiles = profiles;
                        let _ = this.services.plugin_events.send(());
                        if let Some(applied) = applied {
                            this.apply_workbench_settings(applied.settings, cx);
                            if !applied.missing_plugins.is_empty() {
                                this.show_notice(
                                    format!(
                                        "{} {}",
                                        this.t(
                                            "方案已应用，以下插件不可用：",
                                            "Profile applied. Unavailable plugins:"
                                        ),
                                        applied.missing_plugins.join(", ")
                                    ),
                                    cx,
                                );
                            } else if !applied.command_diagnostics.is_empty() {
                                this.show_notice(
                                    command_summary(&applied.command_diagnostics, this.language),
                                    cx,
                                );
                            }
                        }
                    }
                    Err(error) => this.error = Some(error),
                }
            },
            cx,
        );
    }

    fn save_workbench(&mut self, cx: &mut Context<Self>) {
        let name = self.form["workbench-name"].read(cx).value().to_string();
        let order = self
            .plugin_workbench
            .registry
            .installed
            .iter()
            .filter(|p| p.enabled)
            .flat_map(|p| {
                p.manifest
                    .contributes
                    .commands
                    .iter()
                    .map(|c| p.manifest.qualified_command_id(&c.id))
            })
            .collect();
        let profile = WorkbenchProfile::capture(
            uuid::Uuid::new_v4().to_string(),
            name,
            &self.settings,
            order,
        );
        match profile {
            Ok(profile) => {
                self.change_workbench(move |profiles| profiles.upsert(profile), false, cx)
            }
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                cx.notify();
            }
        }
    }

    fn import_workbench(&mut self, cx: &mut Context<Self>) {
        self.native_dialog(dialogs::choose_files(false,&["json"]),cx,|this,result,cx|match result {
            Ok(paths)=>if let Some(path)=paths.into_iter().next() {
                this.job(move || {let mut bytes=Vec::new();std::fs::File::open(path)?.take(1024*1024+1).read_to_end(&mut bytes)?;Ok(bytes)},|this,result,cx|match result {
                    Ok(bytes)=>this.change_workbench(move |profiles|{
                        let active=profiles.active.clone();
                        let id=profiles.import(&bytes)?;
                        if active.as_ref()==Some(&id){return Err(aether_core::AppError::new(aether_core::AppErrorKind::Conflict,"Switch to another workbench before replacing the active profile"));}
                        Ok(())
                    },false,cx),
                    Err(error)=>this.error=Some(error),
                },cx);
            },
            Err(error)=>this.error=Some(crate::i18n::display_error(error)),
        });
    }

    fn export_workbench(&mut self, id: String, cx: &mut Context<Self>) {
        let bytes = match self.plugin_workbench.profiles.export(&id) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.error = Some(crate::i18n::display_error(error));
                return;
            }
        };
        self.native_dialog(
            dialogs::save_file(None, &format!("{id}.workbench.json")),
            cx,
            move |this, result, cx| match result {
                Ok(Some(path)) => this.job(
                    move || {
                        let plan = aether_core::operations::prepare_operation(
                            aether_core::operations::FileOperation::CreateFile {
                                parent: path.parent().ok_or("Missing export directory")?.to_owned(),
                                name: path
                                    .file_name()
                                    .ok_or("Missing export filename")?
                                    .to_owned(),
                                contents: bytes,
                            },
                            aether_core::ConflictStrategy::Replace,
                        )?
                        .confirm();
                        let result = aether_core::operations::execute_operation(
                            &plan,
                            &aether_platform::NativeAtomicFs,
                            &aether_platform::NativeTrash,
                            &Default::default(),
                        );
                        if result.state != aether_core::TaskState::Succeeded {
                            return Err("Workbench export did not complete".into());
                        }
                        Ok(())
                    },
                    |this, result, cx| match result {
                        Ok(()) => this.show_notice(
                            this.t("工作台方案已导出", "Workbench profile exported"),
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

    fn render_workbench_commands(&self, profile: &WorkbenchProfile) -> AnyElement {
        // 仅当前方案显示诊断；包更新和撤权后从最新注册表重算，不缓存审阅时的可用性。
        let entries = command_diagnostics(&profile.command_order, &self.plugin_workbench.registry);
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_1()
            .text_size(px(13.))
            .child(command_summary(&entries, self.language))
            .child(
                div()
                    .id(format!("workbench-commands:{}", profile.id))
                    .max_h(px(144.))
                    .overflow_y_scroll()
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .children(entries.iter().map(|entry| {
                        div()
                            .whitespace_normal()
                            .child(workbench_command_line(entry, self.language))
                    })),
            )
            .map(|view| {
                crate::ui_test::probe(format!("workbench-command-status:{}", profile.id), view)
            })
            .into_any_element()
    }

    pub(super) fn render_workbench_profiles(&self, cx: &mut Context<Self>) -> AnyElement {
        let profiles = &self.plugin_workbench.profiles;
        div().min_w_0().w_full().max_w(px(680.)).flex().flex_col().gap_4().pt_4()
            .border_t_1().border_color(color(ColorRole::OUTLINE_VARIANT).opacity(0.35))
            .child(div().text_size(px(17.)).font_weight(FontWeight::MEDIUM).child(self.t("工作台方案", "Workbench profiles")))
            .child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(self.t("保存当前外观、文件区域、侧栏和快捷键，随时切换。恢复内置工作台只切回默认组合；“权限与诊断 → 还原初始设置”会重置更广的软件偏好。", "Save your appearance, file regions, sidebar and shortcuts. Restore built-in workbench returns to the default composition; Restore initial settings under Privacy & diagnostics resets broader app preferences.")))
            .child(div().flex().flex_col().gap_2()
                .child(div().text_size(px(14.)).font_weight(FontWeight::MEDIUM).child(self.t("方案名称", "Profile name"))
                    .map(|view| crate::ui_test::probe("workbench-name-label", view)))
                .child(div().flex().items_center().gap_3()
                    .child(div().flex_1().min_w_0()
                        .child(TextField::new("workbench-name-field", &self.form["workbench-name"]).variant(TextFieldVariant::Outlined).placeholder(self.t("方案名称", "Profile name")).density(TextFieldDensity::Compact).w_full()
                            .map(|view| crate::ui_test::probe("workbench-name", view))))
                    .child(MaterialButton::new("workbench-save").variant(ButtonVariant::Filled).flex_shrink_0().icon(icon("save"))
                        .child(self.t("保存方案", "Save profile")).on_click(cx.listener(|this,_,_,cx|this.save_workbench(cx))).map(|v|crate::ui_test::probe("workbench-save",v)))))
            .child(div().flex().flex_wrap().items_center().gap_2()
                .child(MaterialButton::new("workbench-import").variant(ButtonVariant::Text).icon(icon("file_open"))
                    .child(self.t("导入方案…", "Import profile…")).on_click(cx.listener(|this,_,_,cx|this.import_workbench(cx)))
                    .map(|view| crate::ui_test::probe("workbench-import", view)))
                .child(MaterialButton::new("workbench-default").variant(ButtonVariant::Text).child(self.t("恢复内置工作台", "Restore built-in workbench"))
                    .on_click(cx.listener(|this,_,_,cx|this.change_workbench(|profiles|profiles.activate(None),true,cx))).map(|v|crate::ui_test::probe("workbench-default",v))))
            .when(!profiles.profiles.is_empty(), |view| view.child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(self.t("已保存的方案", "Saved profiles"))))
            .children(profiles.profiles.iter().map(|profile| {
                let activate=profile.id.clone();let export=profile.id.clone();let remove=profile.id.clone();
                div().min_w_0().flex().flex_wrap().items_center().gap_2().p_3().rounded(px(12.)).bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                    .child(div().min_w(px(120.)).flex_1().flex().flex_col().gap_1()
                        .child(div().truncate().text_size(px(14.)).font_weight(FontWeight::MEDIUM).child(profile.name.clone()))
                        .when(profiles.active.as_ref()==Some(&profile.id), |view| view.child(div().text_size(px(12.)).text_color(color(ColorRole::PRIMARY)).child(self.t("使用中", "Active")))))
                    .child(div().flex().items_center().gap_1().flex_shrink_0()
                    .child(MaterialButton::new(format!("workbench-apply:{activate}")).variant(ButtonVariant::Tonal).button_size(ButtonSize::Small).child(self.t("应用", "Apply"))
                        .on_click(cx.listener(move |this,_,_,cx| {let id=activate.clone();this.change_workbench(move |profiles|profiles.activate(Some(&id)),true,cx);})).map(|v|crate::ui_test::probe(format!("workbench-apply:{}",profile.id),v)))
                    .child(MaterialButton::new(format!("workbench-export:{export}")).variant(ButtonVariant::Text).child(self.t("导出…", "Export…"))
                        .on_click(cx.listener(move |this,_,_,cx|this.export_workbench(export.clone(),cx))))
                    .child(IconButton::new(format!("workbench-remove:{remove}"),icon("delete"),self.t("删除方案", "Delete profile")).button_size(ButtonSize::ExtraSmall).disabled(profiles.active.as_ref()==Some(&profile.id))
                        .on_click(cx.listener(move |this,_,_,cx| {let id=remove.clone();this.change_workbench(move |profiles|profiles.remove(&id),false,cx);}))
                        .map(|view| crate::ui_test::probe(format!("workbench-remove:{}", profile.id), view))))
                    .when(profiles.active.as_ref() == Some(&profile.id) && !profile.command_order.is_empty(), |view| {
                        view.child(self.render_workbench_commands(profile))
                    })
                    .map(|view| crate::ui_test::probe(format!("workbench-row:{}", profile.id), view))
            })).map(|view| crate::ui_test::probe("workbench-profiles", view)).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Language;
    use aether_core::workbench::{WorkbenchCommandDiagnostic, WorkbenchCommandStatus::*};

    #[::core::prelude::v1::test]
    fn applied_commands_name_the_unavailable_entry_or_the_effective_provider() {
        let id = "sample.package:show";
        for (status, zh, en) in [
            (
                MissingPlugin {
                    plugin_id: "sample.package".into(),
                },
                "插件未安装",
                "Plugin not installed",
            ),
            (Disabled, "插件已停用", "Plugin disabled"),
            (MissingCommand, "命令缺失", "Command missing"),
            (
                Ready {
                    effective_id: id.into(),
                },
                "已就绪",
                "Ready",
            ),
            (
                Ready {
                    effective_id: "other.plugin:run".into(),
                },
                "other.plugin:run",
                "other.plugin:run",
            ),
        ] {
            let entry = WorkbenchCommandDiagnostic {
                command_id: id.into(),
                status,
            };
            for (language, expected) in [(Language::Chinese, zh), (Language::English, en)] {
                let line = workbench_command_line(&entry, language);
                assert!(line.contains(id) && line.contains(expected), "{line}");
            }
        }
    }
}
