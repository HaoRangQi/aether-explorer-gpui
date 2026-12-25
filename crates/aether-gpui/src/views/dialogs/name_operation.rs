use super::*;
use aether_core::{AppErrorKind, ConflictStrategy, operations::prepare_operation};

const MAX_TEXT_BYTES: usize = 8 * 1024 * 1024;

pub(crate) struct TextFileDraft {
    pub(super) contents: Vec<u8>,
    directory: aether_core::ObjectIdentity,
}

fn clipboard_contents(text: Option<String>) -> Result<Vec<u8>, String> {
    match text {
        Some(text) if text.len() > MAX_TEXT_BYTES => Err(crate::i18n::text(
            "剪贴板文本超过 8 MiB，请改用文件导入。",
            "Clipboard text exceeds 8 MiB. Import a file instead.",
        )),
        Some(text) if !text.is_empty() => Ok(text.into_bytes()),
        _ => Err(crate::i18n::text(
            "剪贴板中没有纯文本",
            "No plain text on the clipboard",
        )),
    }
}

impl Explorer {
    pub(crate) fn paste_text_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(parent) = self.local_directory() else {
            return;
        };
        // 仅在用户明确请求时读取一次；重试名称时不得换用剪贴板的新内容。
        let text = self.native_clipboard.borrow().read_text();
        let draft = (|| {
            let contents = clipboard_contents(text.map_err(crate::i18n::display_error)?)?;
            let directory = aether_core::ObjectIdentity::read_follow(&parent)
                .map_err(crate::i18n::display_error)?;
            Ok::<_, String>(TextFileDraft {
                contents,
                directory,
            })
        })();
        match draft {
            Ok(draft) => {
                self.show_dialog(Dialog::NewFile, window, cx);
                self.text_file_draft = Some(draft);
                let stem = self.t("剪贴板", "Clipboard");
                let name = available_name(
                    &parent,
                    &format!(
                        "{stem} {}.txt",
                        chrono::Local::now().format("%Y-%m-%d %H.%M.%S")
                    ),
                );
                self.form["name"].update(cx, |field, cx| field.set_value(name, window, cx));
            }
            Err(error) => self.show_notice(error, cx),
        }
    }

    pub(crate) fn operation_default_name(&self, dialog: Dialog) -> String {
        let selected = &self.dialog_selection;
        let proposed = match dialog {
            Dialog::Rename => {
                return selected
                    .first()
                    .map(|entry| entry.display_name.clone())
                    .unwrap_or_default();
            }
            Dialog::Compress if selected.len() == 1 => format!("{}.zip", selected[0].display_name),
            Dialog::Compress => self.t("归档.zip", "Archive.zip"),
            Dialog::NewFolder => self.t("新建文件夹", "New folder"),
            Dialog::NewFile => self.t("新建文件.txt", "New file.txt"),
            _ => return String::new(),
        };
        self.local_directory().map_or(proposed.clone(), |parent| {
            available_name(&parent, &proposed)
        })
    }

    pub(super) fn submit_name_operation(
        &mut self,
        operation: FileOperation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(
            dialog @ (Dialog::Rename | Dialog::NewFile | Dialog::NewFolder | Dialog::Compress),
        ) = self.dialog
        else {
            return;
        };
        if aether_platform::updater::installation_pending() {
            self.dialog_error = Some(self.t(
                "更新即将安装，请稍候",
                "An update is about to install. Please wait.",
            ));
            cx.notify();
            return;
        }
        self.operation_generation = self.operation_generation.wrapping_add(1);
        let generation = self.operation_generation;
        let expected = self
            .text_file_draft
            .as_ref()
            .map(|draft| draft.directory.clone());
        self.pending_operation = None;
        self.operation_plan = None;
        self.clipboard_snapshot = None;
        self.operation_conflict = false;
        self.dialog_error = None;
        self.dialog_busy = true;
        let handle = window.window_handle();
        self.job(
            // 名称输入已完整指定操作；同名目标始终先停止，避免继承旧任务的替换策略。
            move || Ok(prepare_operation(operation, ConflictStrategy::Abort).and_then(|plan| {
                if let (Some(expected), FileOperation::CreateFile { parent, .. }) =
                    (expected, plan.operation())
                {
                    plan.verify_target_directory(parent, &expected)?;
                }
                Ok(plan)
            })),
            move |this, result, cx| {
                if this.dialog != Some(dialog) || this.operation_generation != generation {
                    return;
                }
                this.dialog_busy = false;
                match result {
                    Ok(Ok(plan)) => {
                        this.operation_plan = Some(plan);
                        if this.execute_plan(cx) {
                            this.text_file_draft = None;
                            this.dialog = None;
                            this.pending_operation = None;
                            let focus = this.focus.clone();
                            let _ = handle.update(cx, |_, window, cx| focus.focus(window, cx));
                        }
                    }
                    Ok(Err(error)) => {
                        this.operation_conflict = error.kind == AppErrorKind::Conflict;
                        this.dialog_error = Some(match error.kind {
                            AppErrorKind::Conflict => this.t(
                                "同一文件夹中已有这个名称，请换一个名称。",
                                "This folder already contains that name. Choose another name.",
                            ),
                            AppErrorKind::InvalidPath => this.t(
                                "请输入有效名称，不能留空或包含路径分隔符。",
                                "Enter a valid name without path separators.",
                            ),
                            AppErrorKind::PermissionDenied if dialog != Dialog::Rename => this.t(
                                "没有权限在这个文件夹中创建项目，请检查文件夹访问权限。",
                                "You do not have permission to create an item here. Check folder access.",
                            ),
                            AppErrorKind::PermissionDenied => this.t(
                                "没有权限重命名这个项目，请检查文件夹访问权限。",
                                "You do not have permission to rename this item. Check folder access.",
                            ),
                            AppErrorKind::NotFound | AppErrorKind::SourceChanged
                                if dialog == Dialog::NewFile => this.t(
                                "目标文件夹已发生变化，请关闭窗口并重新选择。",
                                "The destination folder has changed. Close this dialog and select it again.",
                            ),
                            AppErrorKind::NotFound | AppErrorKind::SourceChanged => this.t(
                                "这个项目已发生变化，请关闭窗口并重新选择。",
                                "This item has changed. Close this dialog and select it again.",
                            ),
                            _ => crate::i18n::app_error(&error),
                        });
                        let focus = this.form["name"].focus_handle(cx).clone();
                        let _ = handle.update(cx, |_, window, cx| focus.focus(window, cx));
                    }
                    Err(error) => this.dialog_error = Some(error),
                }
            },
            cx,
        );
        cx.notify();
    }
}

fn available_name(parent: &std::path::Path, proposed: &str) -> String {
    let path = std::path::Path::new(proposed);
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let suffix = path
        .extension()
        .map(|extension| format!(".{}", extension.to_string_lossy()))
        .unwrap_or_default();
    let mut candidate = proposed.to_owned();
    let mut index = 2;
    while parent.join(&candidate).symlink_metadata().is_ok() {
        candidate = format!("{stem} {index}{suffix}");
        index += 1;
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn text_file_snapshot_preserves_utf8_and_checks_the_byte_limit() {
        for text in [
            None,
            Some(String::new()),
            Some("界".repeat(MAX_TEXT_BYTES / 3 + 1)),
        ] {
            assert!(clipboard_contents(text).is_err());
        }
        let text = " 你好\r\n第二行\n ";
        assert_eq!(
            clipboard_contents(Some(text.into())).unwrap(),
            text.as_bytes()
        );
        assert_eq!(
            clipboard_contents(Some("a".repeat(MAX_TEXT_BYTES)))
                .unwrap()
                .len(),
            MAX_TEXT_BYTES
        );
    }

    #[::core::prelude::v1::test]
    fn proposed_names_keep_extensions_and_avoid_existing_objects() {
        let root = std::env::temp_dir().join(format!("aether-name-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.join("file.txt.zip"), "existing").unwrap();
        std::fs::write(root.join("file.txt 2.zip"), "existing").unwrap();
        std::fs::create_dir(root.join("New folder")).unwrap();
        assert_eq!(available_name(&root, "file.txt.zip"), "file.txt 3.zip");
        assert_eq!(available_name(&root, "New folder"), "New folder 2");
        assert_eq!(available_name(&root, "新建文件.txt"), "新建文件.txt");
        std::fs::remove_dir_all(root).unwrap();
    }
}
