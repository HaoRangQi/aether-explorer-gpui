use aether_core::{AppError, AppErrorKind, Location};

/// 后台携带错误数据，回到界面线程才选择语言。
#[derive(Clone, Debug)]
pub enum UiError {
    App(AppError),
    Message(String),
    Context(&'static str, String),
    Partial {
        completed: usize,
        total: usize,
        error: AppError,
    },
}
impl UiError {
    pub fn message(&self) -> String {
        match self {
            Self::App(error) => app_error(error),
            Self::Message(message) => super::tr(message),
            Self::Context(source, value) => format!("{}: {value}", super::tr(source)),
            Self::Partial {
                completed,
                total,
                error,
            } => format!(
                "{} {}",
                super::tr("已处理 {completed}/{total} 项。")
                    .replace("{completed}", &completed.to_string())
                    .replace("{total}", &total.to_string()),
                app_error(error)
            ),
        }
    }
}
impl From<AppError> for UiError {
    fn from(error: AppError) -> Self {
        Self::App(error)
    }
}
impl From<std::io::Error> for UiError {
    fn from(error: std::io::Error) -> Self {
        let mut error = AppError::from_io(&error, std::path::Path::new(""));
        error.location = None;
        Self::App(error)
    }
}
impl From<serde_json::Error> for UiError {
    fn from(error: serde_json::Error) -> Self {
        Self::App(AppError::from(error).with_code("data.invalid"))
    }
}
impl From<anyhow::Error> for UiError {
    fn from(error: anyhow::Error) -> Self {
        Self::App(AppError::internal(error.to_string()))
    }
}
impl From<String> for UiError {
    fn from(message: String) -> Self {
        Self::Message(message)
    }
}
impl From<&str> for UiError {
    fn from(message: &str) -> Self {
        Self::Message(message.into())
    }
}
pub fn display_error(error: impl Into<UiError>) -> String {
    error.into().message()
}

pub fn app_error(error: &AppError) -> String {
    if error.code == "plugins.rename_no_suggestion" {
        return super::text(
            "插件未生成改名建议，请检查所选文件和名称长度。",
            "No names suggested. Check the selected files and name lengths.",
        );
    }
    if error.code == "plugins.rename_review_expired" {
        return super::text(
            "插件授权或工作台已变化，请重新运行改名命令。",
            "The plugin or workbench changed. Run the rename command again.",
        );
    }
    if error.code.starts_with("terminal.") || error.code == "extension.review_required" {
        return terminal_error(error);
    }
    let source = match error.code.as_str() {
        "operation.destination_exists" => "目标位置已有同名项目，请修改名称或选择其他位置。",
        "folders.overlap" => "请选两个不同的目录，且不能互相包含。",
        "plugins.collection_invalid" => "组合包不完整或包含不支持的项目，未安装。",
        "plugins.collection_occupied" => {
            "组合包有重复、保留或已安装的插件。请移除冲突项后重新打包："
        }
        "organize.no_target" => "目标已存在或不可用，没有可移动的文件。",
        "recipes.no_match" => "没有匹配规则的普通文件。请检查范围或更改条件。",
        "organize.too_many_steps" => "每次最多 500 步，含新建文件夹。请分批整理。",
        "operation.recovery_retained" => "无法将项目放回原位置。请从以下暂存位置取回：",
        "operation.recovery_unverified" => "无法确认项目的位置，请检查原位置和废纸篓。",
        "CleanupPending" if error.location.is_some() => "未能完成清理，请检查以下位置：",
        "CleanupPending" => "未能完成清理，请检查操作历史。",
        "undo.destination_exists" => {
            "原位置已有同名项目，未覆盖任何内容。请先移开同名项目再重试撤销。"
        }
        "archive.invalid" => "ZIP 文件损坏、加密或格式不受支持，请检查压缩包。",
        "archive.unsafe_path" => "压缩包包含不安全的路径，已停止解压。",
        "archive.duplicate" => "压缩包内部存在重复或互相冲突的文件路径，无法解压。",
        "archive.symlink" => "压缩包包含符号链接，当前不支持解压这类项目。",
        "archive.limit" => "压缩包超过解压限制：最多 100,000 项、单文件 8 GiB、总计 20 GiB。",
        "smb.invalid_address" => "请输入 smb://主机 或 smb://主机/共享；用户名和密码请分别填写。",
        "smb.no_shares" => "服务器没有可用的共享文件夹，请检查共享设置和账号权限。",
        "smb.protocol" => "服务器的 SMB 协议或认证方式不受 macOS 支持，请检查服务器设置。",
        "smb.authentication" => "SMB 认证失败，请检查账号、密码及共享访问权限。",
        "smb.connection" => "无法连接 SMB 共享，请检查服务器地址、网络和共享设置。",
        "smb.cancelled" => "已取消 SMB 连接。",
        "smb.system_mount_required" => "请通过“连接服务器”重新连接此 SMB 共享。",
        "data.invalid" => "数据格式无效，请检查文件内容。",
        "ai.key_required" => "请输入此提供商的 API Key。",
        "ai.magpie_config" => "Magpie 端口配置无效，请检查 Magpie 设置。",
        "ai.magpie_unavailable" => "无法连接 Magpie，请先启动网关，再重试。",
        "settings.credential_ignored" => "已跳过导入的凭据，请在本应用中重新填写。",
        "settings.unsupported" => "已跳过不受支持的旧版设置。",
        "settings.clamped" => "超出范围的设置值已调整到支持范围。",
        "settings.wallpaper_converted" => "旧版壁纸地址已转换为本地路径。",
        "settings.wallpaper_missing" => "无法找到旧版壁纸，请重新选择图片。",
        "wallpaper.decode_failed" => {
            "壁纸格式无法读取，请选择 PNG、JPEG、WebP、GIF、BMP、TIFF 或 HEIC 图片。"
        }
        "settings.commands_review" => "导入的终端命令需要审阅后才能启用。",
        "settings.provider_missing" => "原默认提供商不可用，请重新选择。",
        "import.tags_limit" => "每个项目只导入前 32 个不同的标签。",
        "appearance.os_version" => "液态玻璃需要 macOS 26 或更新版本。",
        "appearance.reduce_transparency" => "macOS 辅助功能已开启“降低透明度”。",
        "appearance.not_attached" => "窗口尚未准备就绪，请稍后重试。",
        "appearance.attach_failed" => "无法应用原生窗口材质，已使用普通背景。",
        "tray.cleanup_failed" => "文件已处理，但暂存引用清理失败，请检查历史记录后手动移出。",
        _ => match error.kind {
            AppErrorKind::PermissionDenied => "没有访问权限，请检查文件权限或系统授权。",
            AppErrorKind::NotFound => "找不到所选项目，请刷新后重试。",
            AppErrorKind::DiskFull => "磁盘空间不足，请释放空间后重试。",
            AppErrorKind::Busy => "项目正在使用中，请稍后重试。",
            AppErrorKind::InvalidPath => "输入或配置无效，请检查名称、路径和设置。",
            AppErrorKind::Conflict => "项目或设置已发生变化，请刷新后重试。",
            AppErrorKind::Cancelled => "操作已取消。",
            AppErrorKind::TrashUnsupported => "此位置不支持移到废纸篓。",
            AppErrorKind::Unsupported => "此位置或服务不支持该操作。",
            AppErrorKind::Authentication => "认证失败，请检查账号或 API Key。",
            AppErrorKind::HostKeyUnknown => "尚未信任此服务器，请核对主机指纹。",
            AppErrorKind::HostKeyChanged => "服务器主机指纹已变化，请核对后重新连接。",
            AppErrorKind::ResourceLimit => "内容超出处理限制，请减少项目数量或文件大小。",
            AppErrorKind::SourceChanged => "源文件已变化，请刷新后重新选择。",
            AppErrorKind::Network => "连接失败，请检查服务地址和网络后重试。",
            AppErrorKind::Internal => "操作未能完成，请重试或查看诊断信息。",
        },
    };
    let mut message = super::tr(source);
    if error.code == "plugins.collection_occupied" {
        message.push('\n');
        message.push_str(&error.detail);
    }
    if let Some(Location::Local(path)) = &error.location {
        message.push('\n');
        message.push_str(&path.display().to_string());
    }
    message
}

// 保留平台错误的结构化 code 到 UI 边界；不匹配或翻译英文诊断字符串。
pub fn terminal_error(error: &AppError) -> String {
    let message = match error.code.as_str() {
        "terminal.custom_commands" => {
            "所选应用不支持启动命令。请选择 Otty、Terminal 等受支持的终端，或关闭启动命令。"
        }
        "terminal.otty_cli_missing" => "此 Otty 安装缺少命令行接口，请更新或重新选择 Otty。",
        "terminal.application_unavailable" => "所选应用不可用，请重新选择已安装的终端。",
        "terminal.local_directory" => "请先选择本地文件夹，再打开终端。",
        "terminal.unsupported" => "请选择已安装且受支持的终端。",
        "terminal.command_invalid" => "启动命令为空、过长或包含无效字符，请检查命令。",
        "terminal.command_quotes" => "启动命令的引号未闭合，请检查命令。",
        "terminal.placeholder_quotes" => "路径占位符会自动转义，请移除占位符外围的引号。",
        "extension.review_required" => "请先审阅并启用此扩展动作。",
        _ => match error.kind {
            AppErrorKind::PermissionDenied => "无法访问所选终端或脚本，请检查访问权限。",
            AppErrorKind::NotFound => "所选终端或脚本不存在，请重新选择。",
            AppErrorKind::InvalidPath => "终端或命令配置无效，请检查设置。",
            _ => "终端或扩展动作未能执行，请检查所选应用和命令。",
        },
    };
    let mut message = super::tr(message);
    if let Some(Location::Local(path)) = &error.location {
        message.push('\n');
        message.push_str(&path.display().to_string());
    }
    message
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{self, Language};
    use std::collections::HashMap;

    #[test]
    fn every_error_kind_has_localized_copy_and_keeps_only_the_user_path() {
        for kind in [
            AppErrorKind::PermissionDenied,
            AppErrorKind::NotFound,
            AppErrorKind::DiskFull,
            AppErrorKind::Busy,
            AppErrorKind::InvalidPath,
            AppErrorKind::Conflict,
            AppErrorKind::Cancelled,
            AppErrorKind::TrashUnsupported,
            AppErrorKind::Unsupported,
            AppErrorKind::Authentication,
            AppErrorKind::HostKeyUnknown,
            AppErrorKind::HostKeyChanged,
            AppErrorKind::ResourceLimit,
            AppErrorKind::SourceChanged,
            AppErrorKind::Network,
            AppErrorKind::Internal,
        ] {
            let error = AppError::new(kind, "Private raw diagnostic").at("/tmp/English 文件.txt");
            i18n::set_language(Language::Chinese);
            let zh = app_error(&error);
            i18n::set_language(Language::English);
            let en = app_error(&error);
            assert_ne!(zh, en, "missing translation for {kind:?}");
            for message in [zh, en] {
                assert!(!message.contains("Private raw diagnostic"));
                assert!(message.ends_with("/tmp/English 文件.txt"));
            }
        }
        i18n::set_language(Language::Chinese);
    }

    #[test]
    fn error_kind_and_partial_progress_survive_untrusted_diagnostics() {
        let network = AppError::new(
            AppErrorKind::Network,
            "Access denied: Authorization: fixture-only",
        );
        let full = AppError::from_io(
            &std::io::Error::from(std::io::ErrorKind::StorageFull),
            std::path::Path::new("/tmp/output"),
        );
        assert_eq!(full.kind, AppErrorKind::DiskFull);
        let partial = UiError::Partial {
            completed: 2,
            total: 3,
            error: full,
        };
        for language in [Language::Chinese, Language::English] {
            i18n::set_language(language);
            assert_eq!(
                app_error(&network),
                i18n::tr("连接失败，请检查服务地址和网络后重试。")
            );
            let message = partial.message();
            assert!(message.contains("2/3"));
            assert!(message.contains(&i18n::tr("磁盘空间不足，请释放空间后重试。")));
            assert!(message.ends_with("/tmp/output"));
        }
        i18n::set_language(Language::Chinese);
    }

    #[test]
    fn recovery_messages_identify_the_retained_location_in_both_languages() {
        for (code, zh, en) in [
            (
                "operation.recovery_retained",
                "暂存位置",
                "staging location",
            ),
            ("CleanupPending", "清理", "Cleanup"),
        ] {
            let error = AppError::new(AppErrorKind::TrashUnsupported, "raw system error")
                .with_code(code)
                .at("/tmp/retained");
            for (language, expected) in [(Language::Chinese, zh), (Language::English, en)] {
                i18n::set_language(language);
                let message = app_error(&error);
                assert!(message.contains(expected), "{message}");
                assert!(message.ends_with("\n/tmp/retained"));
                assert!(!message.contains("raw system error"));
            }
        }
        i18n::set_language(Language::Chinese);
    }

    #[test]
    fn unverified_recovery_does_not_offer_a_path() {
        for (code, zh, en) in [
            (
                "operation.recovery_unverified",
                "无法确认",
                "could not be verified",
            ),
            ("CleanupPending", "检查操作历史", "operation history"),
        ] {
            let error =
                AppError::new(AppErrorKind::TrashUnsupported, "/tmp/unknown").with_code(code);
            for (language, expected) in [(Language::Chinese, zh), (Language::English, en)] {
                i18n::set_language(language);
                let message = app_error(&error);
                assert!(message.contains(expected), "{message}");
                assert!(!message.contains('/'));
            }
        }
        i18n::set_language(Language::Chinese);
    }

    #[test]
    fn background_error_uses_the_receiving_thread_locale_and_imported_pack() {
        i18n::set_language(Language::English);
        let error = std::thread::spawn(|| {
            assert_eq!(i18n::current_language() as u8, Language::Chinese as u8);
            UiError::from(
                AppError::new(AppErrorKind::Conflict, "Destination already exists")
                    .with_code("operation.destination_exists"),
            )
        })
        .join()
        .unwrap();
        assert!(
            error
                .message()
                .starts_with("An item with the same name already exists")
        );
        i18n::install_pack(HashMap::from([(
            "目标位置已有同名项目，请修改名称或选择其他位置。".into(),
            "Imported conflict".into(),
        )]))
        .unwrap();
        assert_eq!(error.message(), "Imported conflict");
        i18n::clear_pack();
        i18n::set_language(Language::Chinese);
    }

    #[test]
    fn malformed_imports_use_ui_messages_in_both_languages() {
        let errors = [
            crate::i18n::validate_message("Value {}", "Value {other}").unwrap_err(),
            crate::state::extensions::import_actions(&[], b"not JSON").unwrap_err(),
        ];
        for error in errors {
            i18n::set_language(Language::Chinese);
            let zh = error.message();
            i18n::set_language(Language::English);
            let en = error.message();
            assert_ne!(zh, en);
            assert!(!en.contains("InvalidPath") && !zh.contains("InvalidPath"));
        }
        i18n::set_language(Language::Chinese);
    }

    #[test]
    fn terminal_errors_follow_the_locale_and_imported_pack_without_exposing_diagnostics() {
        let error = AppError::new(AppErrorKind::InvalidPath, "Internal English diagnostic")
            .with_code("terminal.custom_commands")
            .at("/tmp/English Folder");
        i18n::set_language(Language::Chinese);
        let zh = terminal_error(&error);
        assert!(zh.starts_with("所选应用不支持启动命令。"));
        assert!(!zh.contains("InvalidPath") && !zh.contains("diagnostic"));
        assert!(zh.ends_with("/tmp/English Folder"));
        i18n::set_language(Language::English);
        assert!(
            terminal_error(&error)
                .starts_with("The selected application does not support startup commands.")
        );
        let key = "所选应用不支持启动命令。请选择 Otty、Terminal 等受支持的终端，或关闭启动命令。";
        i18n::install_pack(HashMap::from([(
            key.into(),
            "Imported terminal error".into(),
        )]))
        .unwrap();
        assert!(terminal_error(&error).starts_with("Imported terminal error"));
        i18n::clear_pack();
        i18n::set_language(Language::Chinese);
    }
}
