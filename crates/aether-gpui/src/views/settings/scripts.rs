use super::*;
use gpui_kit::base::input::{InputEvent, InputState};
use serde_json::json;
use std::path::Path;

struct ScriptControl {
    input: Entity<InputState>,
    subscription: Option<Subscription>,
    saved: String,
}

impl Explorer {
    pub(super) fn render_script_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let scripts = self.settings.values["terminalScripts"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let mut rows = div().flex().flex_col().gap_2();
        for (index, script) in scripts.iter().enumerate() {
            let pending = script["pendingReview"] == true;
            let command = script["script"].as_str().unwrap_or_default().to_owned();
            let app = self.settings.string("terminalApp").to_owned();
            let control = window.use_keyed_state(
                format!("terminal-script-input:{index}:{app}"),
                cx,
                |window, cx| {
                    let input = cx.new(|cx| {
                        let mut input = InputState::new(window, cx);
                        input.set_value(command.clone(), window, cx);
                        input
                    });
                    ScriptControl {
                        input,
                        subscription: None,
                        saved: command.clone(),
                    }
                },
            );
            let input = control.read(cx).input.clone();
            if control.read(cx).subscription.is_none() {
                let state = control.downgrade();
                let subscription =
                    cx.subscribe_in(&input, window, move |this, input, event, _, cx| {
                        if !matches!(event, InputEvent::Change)
                            || this.settings.string("terminalApp") != app
                        {
                            return;
                        }
                        let Some(state) = state.upgrade() else {
                            return;
                        };
                        let command = input.read(cx).value().to_string();
                        let mut scripts = this.settings.values["terminalScripts"]
                            .as_array()
                            .cloned()
                            .unwrap_or_default();
                        let Some(script) = scripts.get_mut(index) else {
                            return;
                        };
                        if script["script"] == command || script["pendingReview"] == true {
                            return;
                        }
                        script["script"] = command.clone().into();
                        if let Some(row) = script.as_object_mut() {
                            row.remove("scriptPath");
                        }
                        this.set_setting("terminalScripts", json!(scripts), cx);
                        if this.settings.values["terminalScripts"][index]["script"] == command {
                            state.update(cx, |state, _| state.saved = command);
                        }
                    });
                control.update(cx, |state, _| state.subscription = Some(subscription));
            }
            // 删除、导入与重置后，输入内容跟随唯一 Settings。
            if control.read(cx).saved != command {
                input.update(cx, |input, cx| input.set_value(command.clone(), window, cx));
                control.update(cx, |state, _| state.saved = command);
            }
            rows = rows.child(crate::ui_test::probe(
                ("script-row", index),
                div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        MaterialCheckbox::new(
                            ("script-enabled", index),
                            self.t("启用此行", "Enable this row"),
                        )
                        .checked(script["enabled"] == true)
                        .disabled(pending)
                        .on_change(cx.listener(move |this, value, _, cx| {
                            let mut scripts = this.settings.values["terminalScripts"]
                                .as_array()
                                .cloned()
                                .unwrap_or_default();
                            if let Some(script) = scripts.get_mut(index) {
                                script["enabled"] = (*value == CheckboxState::Checked).into();
                                this.set_setting("terminalScripts", json!(scripts), cx);
                            }
                        }))
                        .map(|checkbox| crate::ui_test::probe(("script-enabled", index), checkbox)),
                    )
                    .child(
                        div().flex_1().min_w_0().child(
                            TextField::new(("script-command", index), &input)
                                .label(if self.language == Language::Chinese {
                                    format!("第 {} 行", index + 1)
                                } else {
                                    format!("Line {}", index + 1)
                                })
                                .density(TextFieldDensity::Compact)
                                .shape(TextFieldShape::Rounded)
                                .outlined()
                                .w_full()
                                .disabled(pending)
                                .map(|field| {
                                    crate::ui_test::probe(("script-command", index), field)
                                }),
                        ),
                    )
                    .when(pending, |row| {
                        row.child(
                            MaterialButton::new(("script-edit", index))
                                .variant(ButtonVariant::Text)
                                .button_size(ButtonSize::Small)
                                .child(self.t("审阅并启用", "Review and enable"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_preference_edit(
                                        PreferenceEdit::Script(Some(index)),
                                        window,
                                        cx,
                                    )
                                }))
                                .map(|button| {
                                    crate::ui_test::probe(("script-edit", index), button)
                                }),
                        )
                    })
                    .child(
                        IconButton::new(
                            ("script-file", index),
                            icon("folder_open"),
                            self.t("选择脚本文件", "Choose script file"),
                        )
                        .button_size(ButtonSize::Small)
                        .disabled(pending)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.choose_script_file(index, window, cx)
                        }))
                        .map(|button| crate::ui_test::probe(("script-file", index), button)),
                    )
                    .child(
                        IconButton::new(
                            ("script-remove", index),
                            icon("close"),
                            self.t("删除此行", "Remove this row"),
                        )
                        .button_size(ButtonSize::Small)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let mut scripts = this.settings.values["terminalScripts"]
                                .as_array()
                                .cloned()
                                .unwrap_or_default();
                            if index < scripts.len() {
                                scripts.remove(index);
                                this.set_setting("terminalScripts", json!(scripts), cx);
                            }
                        }))
                        .map(|button| crate::ui_test::probe(("script-remove", index), button)),
                    ),
            ));
        }
        div().flex().flex_col().gap_3()
            .child(div().flex().items_center().justify_between().px_3()
                .child(div().font_weight(FontWeight::MEDIUM).child(self.t("终端启动脚本", "Terminal startup scripts")))
                .child(
                MaterialButton::new("script-add").variant(ButtonVariant::Tonal).button_size(ButtonSize::Small)
                    .icon(icon("add")).child(self.t("添加行", "Add row")).disabled(scripts.len() >= 128)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let mut scripts = this.settings.values["terminalScripts"].as_array().cloned().unwrap_or_default();
                        scripts.push(json!({"script":"", "enabled":true, "pendingReview":false}));
                        this.set_setting("terminalScripts", json!(scripts), cx);
                    })).map(|button| crate::ui_test::probe("script-add", button))))
            .child(rows)
            .child(div().text_size(theme::text_size(13.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("空行会跳过。启用脚本前请核对内容和来源，应用不会判断脚本是否安全。", "Blank lines are skipped. Check the content and source before enabling a script. The app cannot determine whether it is safe.")))
            .into_any_element()
    }

    fn choose_script_file(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let app = self.settings.string("terminalApp").to_owned();
        let expected = self.settings.values["terminalScripts"].clone();
        self.native_dialog_in(
            aether_platform::dialogs::choose_files(false, &[]),
            window,
            cx,
            move |this, result, _, cx| {
                match result {
                    Ok(files) => {
                        let Some(path) = files.first() else {
                            return;
                        };
                        if this.settings.string("terminalApp") != app
                            || this.settings.values["terminalScripts"] != expected
                        {
                            this.error = Some(this.t(
                                "终端或脚本列表已更改，请重新选择文件。",
                                "The terminal or script list changed. Choose the file again.",
                            ));
                        } else {
                            match script_file_command(path) {
                                Ok(command) => {
                                    let mut scripts = expected.clone();
                                    scripts[index]["script"] = command.into();
                                    scripts[index]["scriptPath"] =
                                        aether_core::Settings::local_path_value(path)
                                            .expect("native picker returns an absolute path");
                                    this.set_setting("terminalScripts", scripts, cx);
                                }
                                Err(error) => this.error = Some(tr(error)),
                            }
                        }
                    }
                    Err(error) => this.error = Some(crate::i18n::display_error(error)),
                }
                cx.notify();
            },
        );
    }
}

fn script_file_command(path: &Path) -> Result<String, &'static str> {
    path.to_str().ok_or("此设置需要 UTF-8 路径")?;
    Ok(aether_platform::terminal::script_file_command(path, None))
}

#[cfg(test)]
mod tests {
    use super::script_file_command;
    use std::path::Path;

    #[test]
    fn chosen_executable_script_runs_itself_instead_of_forcing_sh() {
        let root = std::env::temp_dir().join(format!("aether-script-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("startup.sh");
        std::fs::write(&path, "#!/bin/zsh\nprintf ready\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let command = script_file_command(&path).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
        assert!(
            !command.starts_with("sh "),
            "selected executable was rewritten as {command}"
        );
        assert!(command.contains(path.to_str().unwrap()));
    }

    #[test]
    #[cfg(unix)]
    fn chosen_script_preserves_path_without_guessing_an_interpreter() {
        for extension in ["sh", "bash", "zsh", "command", "py", "js", "txt"] {
            let path = format!("/tmp/a b'c.{extension}");
            assert_eq!(
                script_file_command(Path::new(&path)).unwrap(),
                format!("'/tmp/a b'\\''c.{extension}'")
            );
        }
        use std::os::unix::ffi::OsStrExt;
        assert!(
            script_file_command(Path::new(std::ffi::OsStr::from_bytes(b"/tmp/\xff.sh"))).is_err()
        );
    }

    #[test]
    #[cfg(windows)]
    fn chosen_windows_script_uses_powershell_literal() {
        use std::{ffi::OsString, os::windows::ffi::OsStringExt};
        assert_eq!(
            script_file_command(Path::new("C:/Scripts/a b'c.ps1")).unwrap(),
            "& 'C:/Scripts/a b''c.ps1'"
        );
        let invalid = OsString::from_wide(&[67, 58, 92, 0xd800]);
        assert!(script_file_command(Path::new(&invalid)).is_err());
    }
}
