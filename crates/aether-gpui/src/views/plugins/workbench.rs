use super::*;
use aether_core::workbench::{WorkbenchProfile, WorkbenchProfiles};
use aether_platform::dialogs;
use gpui_kit::component::{Sizable, Size, input::Input};
use std::io::Read;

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
                                            "积木不可用，已恢复保存的配色或内置布局：",
                                            "Unavailable blocks; restored saved colors or built-in layout:"
                                        ),
                                        applied.missing_plugins.join(", ")
                                    ),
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

    pub(super) fn render_workbench_profiles(&self, cx: &mut Context<Self>) -> AnyElement {
        let profiles = &self.plugin_workbench.profiles;
        div().flex().flex_col().gap_3()
            .child(div().text_size(px(17.)).font_weight(FontWeight::MEDIUM).child(self.t("工作台方案", "Workbench profiles")))
            .child(div().text_size(px(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT)).child(self.t("组合当前外观、文件区域、侧栏积木、入口顺序和键位。方案不携带文件选区、插件代码或授权。", "Combine appearance, file regions, sidebar blocks, command order and keys. Profiles never include selection, plugin code or permissions.")))
            .child(div().flex().flex_wrap().gap_2()
                .child(Input::new(&self.form["workbench-name"]).aria_label(self.t("方案名称", "Profile name")).with_size(Size::Small).w(px(200.)))
                .child(MaterialButton::new("workbench-save").variant(ButtonVariant::Tonal).child(self.t("保存当前组合", "Save current composition")).on_click(cx.listener(|this,_,_,cx|this.save_workbench(cx))).map(|v|crate::ui_test::probe("workbench-save",v)))
                .child(MaterialButton::new("workbench-import").variant(ButtonVariant::Text).child(self.t("导入方案…", "Import profile…")).on_click(cx.listener(|this,_,_,cx|this.import_workbench(cx))))
                .child(MaterialButton::new("workbench-default").variant(ButtonVariant::Text).child(self.t("恢复内置工作台", "Restore built-in workbench"))
                    .on_click(cx.listener(|this,_,_,cx|this.change_workbench(|profiles|profiles.activate(None),true,cx))).map(|v|crate::ui_test::probe("workbench-default",v))))
            .children(profiles.profiles.iter().map(|profile| {
                let activate=profile.id.clone();let export=profile.id.clone();let remove=profile.id.clone();
                div().flex().flex_wrap().items_center().gap_2()
                    .child(div().min_w(px(160.)).flex_1().child(format!("{}{}",profile.name,if profiles.active.as_ref()==Some(&profile.id){self.t(" · 使用中", " · Active")}else{String::new()})))
                    .child(MaterialButton::new(format!("workbench-apply:{activate}")).variant(ButtonVariant::Tonal).child(self.t("应用", "Apply"))
                        .on_click(cx.listener(move |this,_,_,cx| {let id=activate.clone();this.change_workbench(move |profiles|profiles.activate(Some(&id)),true,cx);})).map(|v|crate::ui_test::probe(format!("workbench-apply:{}",profile.id),v)))
                    .child(MaterialButton::new(format!("workbench-export:{export}")).variant(ButtonVariant::Text).child(self.t("导出…", "Export…"))
                        .on_click(cx.listener(move |this,_,_,cx|this.export_workbench(export.clone(),cx))))
                    .child(MaterialButton::new(format!("workbench-remove:{remove}")).variant(ButtonVariant::Text).disabled(profiles.active.as_ref()==Some(&profile.id)).child(self.t("删除方案", "Delete profile"))
                        .on_click(cx.listener(move |this,_,_,cx| {let id=remove.clone();this.change_workbench(move |profiles|profiles.remove(&id),false,cx);})))
            })).into_any_element()
    }
}
