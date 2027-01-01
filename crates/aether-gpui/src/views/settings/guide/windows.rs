//! 只转换指南文案；原始标题仍用作展开、滚动与高亮的锚点。
use crate::i18n::text;

pub(super) fn heading<'a>(zh: &'a str, en: &'a str) -> (&'a str, &'a str) {
    match zh {
        "⌘ + 单击目录" => ("Ctrl + 单击目录", "Ctrl + click a folder"),
        "⌘ + 双击目录" => ("Ctrl + 双击目录", "Ctrl + double-click a folder"),
        "移到废纸篓" => ("移到回收站", "Move to Recycle Bin"),
        "预览与 macOS 集成" => ("预览与 Windows 集成", "Preview and Windows integration"),
        "Quick Look 和打开方式" => ("默认应用和打开方式", "Default app and Open with"),
        _ => (zh, en),
    }
}

pub(super) fn description(key: &str, zh: &str, en: &str) -> String {
    let (zh, en) = match key {
        "快速前往" => (
            "按 Ctrl+K 搜索收藏、最近位置和已打开的标签。按 Ctrl+L 输入路径，例如 C:\\Users。",
            "Press Ctrl+K to find favorites, recent locations and open tabs. Press Ctrl+L to enter a path such as C:\\Users.",
        ),
        "两种右键菜单" => (
            "右键文件查看文件操作，右键空白处可新建、粘贴或刷新。要使用 Windows 菜单，先安装并启用系统右键菜单插件，再到外观 → 右键菜单选择系统菜单。停用插件会恢复 Material 菜单。",
            "Right-click a file for file actions or empty space to create, paste or refresh. Enable the System context menu plugin, then select System menu in Appearance → Context menu. Disabling it restores Material menus.",
        ),
        "同名冲突和拖放" => (
            "同名时选择同时保留、跳过、替换或取消。跨窗口拖放默认可选复制、移动或询问。拖放时按住 Ctrl 强制复制，按住 Shift 强制移动。",
            "For a name conflict choose Keep both, Skip, Replace or Cancel. Set cross-window drops to Copy, Move or Ask. Hold Ctrl to copy or Shift to move.",
        ),
        "移到废纸篓" => (
            "文件由 Windows 移到回收站。不支持回收站时操作会失败，不会改为永久删除。",
            "Windows moves files to the Recycle Bin. If the location does not support recycling, the operation fails rather than permanently deleting the files.",
        ),
        "恢复误删的文件" => (
            "打开侧栏的“位置 → 回收站”，按原始位置和删除日期找到文件，右键选择“还原”。Windows 回收站操作不能在 Aether 中撤销。永久删除不能还原。",
            "Open Locations → Recycle Bin. Check the original location and date deleted, then right-click the item and choose Restore. Aether cannot undo Windows recycling. Permanently deleted files cannot be restored.",
        ),
        "Quick Look 和打开方式" => (
            "启用空格打开后，选中文件按空格会用默认应用逐个打开。只想查看内容时，先用详情面板。PDF 和音视频请用外部应用。可在“打开方式”里另选应用。",
            "With Space to open enabled, pressing Space opens each selected file in its default app. Use the information panel to inspect files. Open PDFs and media in an external app. Use Open with to choose a different app.",
        ),
        "系统操作" => (
            "在文件菜单中选择“在文件资源管理器中显示”定位文件。也可以打开 Windows 共享面板，或复制文件名和完整路径。",
            "Choose Show in File Explorer from the file menu to locate a file. You can also open the Windows share panel or copy a name or full path.",
        ),
        "SMB / NAS" => (
            "在远程访问中输入含共享名的地址，例如 smb://server/share。Windows 使用端口 445。可在“已保存的连接”编辑或移除记录，移除记录不会删除文件。",
            "Enter a share address such as smb://server/share in Remote access. Windows uses port 445. Edit or remove entries in Saved connections. Removing an entry does not delete files.",
        ),
        "保存与其他协议" => (
            "SMB 密码由 Windows 管理。SFTP、FTP 和 WebDAV 只支持浏览。先点“测试连接”，再选择“连接并保存”将凭据存入 Windows 凭据管理器。",
            "Windows manages SMB passwords. SFTP, FTP and WebDAV are read-only. Use Test connection before Connect and save to store credentials in Windows Credential Manager.",
        ),
        "外置卷与容量" => (
            "在侧栏按盘符打开设备，在存储空间查看容量。拔出设备前，先结束文件操作，再使用 Windows 的“安全删除硬件”。",
            "Open devices by drive letter and check capacity in Storage. Finish file operations, then use Safely Remove Hardware in Windows before disconnecting a device.",
        ),
        "从清晰壁纸开始调节" => (
            "在外观 → 壁纸与背景中选图，开启壁纸，先将模糊调到 0。关闭壁纸会保留图片与设置。需要折射时，安装并启用壁纸折射插件，在外观开启 Liquid Glass 并选择壁纸折射，再调范围和表面不透明度。Windows 不提供 Apple 原生玻璃。",
            "Choose an image in Appearance → Wallpaper & background, enable wallpaper and start at zero blur. Switching wallpaper off keeps the image and settings. Install and enable Wallpaper refraction, then enable Liquid Glass in Appearance, choose Wallpaper refraction and adjust range and surface opacity. Apple native glass is unavailable on Windows.",
        ),
        "权限和诊断" => (
            "在权限与诊断中选择文件夹，检查是否可读。开启“显示性能诊断”查看条目、任务和窗口数。还可复制诊断信息、查看最近一次崩溃或打开日志与配置目录。",
            "Choose a folder in Privacy and diagnostics to check read access. Turn on performance diagnostics for entry, task and window counts. Copy diagnostics, review the latest crash or open the log and settings folders here.",
        ),
        _ => (zh, en),
    };
    let localized = text(zh, en);
    if !localized.contains('⌘') {
        return localized;
    }
    localized
        .replace("⌘／Ctrl", "Ctrl")
        .replace("⌘/Ctrl", "Ctrl")
        .replace("⌘/Strg", "Strg")
        .replace("⌘ + ", "Ctrl + ")
        .replace("⌘-", "Ctrl-")
        .replace('⌘', "Ctrl+")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Language, current_language, set_language};

    #[test]
    fn windows_shortcut_copy_preserves_readable_separators() {
        let saved = current_language();
        set_language(Language::Chinese);
        assert_eq!(description("", "⌘ + 单击", ""), "Ctrl + 单击");
        assert_eq!(description("", "⌘／Ctrl+N", ""), "Ctrl+N");
        set_language(Language::English);
        assert_eq!(description("", "", "⌘-click"), "Ctrl-click");
        assert_eq!(description("", "", "⌘/Ctrl-scroll"), "Ctrl-scroll");
        set_language(saved);
    }

    #[test]
    fn bundled_languages_localize_windows_headings_and_services() {
        let saved = current_language();
        set_language(Language::English);
        for package in aether_core::language_plugins::bundled_packages() {
            let messages = &package.contributes.language.messages;
            crate::i18n::install_pack(
                messages
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect(),
            )
            .unwrap();
            let (zh, en) = heading("⌘ + 单击目录", "⌘ + click a folder");
            assert_eq!(text(zh, en), messages["Ctrl + 单击目录"]);
            for topic in super::super::content::TOPICS {
                for &(key, _, zh, en) in topic.rows {
                    let body = description(key, zh, en);
                    assert!(
                        !body.contains('⌘') && !body.contains("Ctrl+Ctrl"),
                        "{key}: {body}"
                    );
                    if key == "恢复误删的文件" {
                        assert!(body.contains(&messages["回收站"]), "{body}");
                        assert!(!body.contains("Aether cannot undo"), "{body}");
                    }
                }
            }
            crate::i18n::clear_pack();
        }
        set_language(saved);
    }

    #[test]
    fn windows_guide_covers_real_shortcuts_and_services_in_both_languages() {
        let saved = current_language();
        for language in [Language::Chinese, Language::English] {
            set_language(language);
            for topic in super::super::content::TOPICS {
                let (zh, en) = heading(topic.zh, topic.en);
                assert!(!text(zh, en).contains("macOS"));
                for &(key, name, zh, en) in topic.rows {
                    let (label, english) = heading(key, name);
                    let title = text(label, english);
                    let body = description(key, zh, en);
                    assert!(!title.contains('⌘') && !body.contains('⌘'), "{key}");
                    assert!(
                        !body.contains("Ctrl+Ctrl") && !body.contains("Quick Look"),
                        "{key}"
                    );
                    match key {
                        "从文件窗口直达设置" => {
                            for token in ["Ctrl+F", "Ctrl+K", "s::", "set:", "Enter", "Esc"] {
                                assert!(body.contains(token), "{body}");
                            }
                        }
                        "恢复误删的文件" => {
                            assert!(body.contains("回收站") || body.contains("Recycle Bin"))
                        }
                        "同名冲突和拖放" => {
                            assert!(body.contains("Ctrl") && body.contains("Shift"))
                        }
                        "SMB / NAS" => assert!(body.contains("smb://server/share")),
                        "⌘ + 单击目录" | "⌘ + 双击目录" => {
                            assert!(title.starts_with("Ctrl + "))
                        }
                        _ => {}
                    }
                }
            }
        }
        set_language(saved);
    }
}
