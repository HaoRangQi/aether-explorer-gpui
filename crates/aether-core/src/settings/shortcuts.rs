use super::{Settings, invalid};
use crate::Result;
use serde_json::Value;
use std::collections::HashMap;

pub struct Shortcut {
    pub id: &'static str,
    pub action: &'static str,
    pub zh: &'static str,
    pub en: &'static str,
    pub context: &'static str,
    pub defaults: &'static [&'static str],
}

macro_rules! command {
    ($id:ident, $action:ident, $zh:literal, $en:literal, $context:literal, [$($key:literal),*]) => {
        Shortcut { id: stringify!($id), action: concat!("aether::", stringify!($action)), zh: $zh, en: $en, context: $context, defaults: &[$($key),*] }
    };
}

pub const SHORTCUTS: &[Shortcut] = &[
    command!(
        newDefault,
        NewDefault,
        "新建（遵循多窗口设置）",
        "New using window preference",
        "Explorer",
        ["cmd-n"]
    ),
    command!(newTab, NewTab, "新建标签", "New tab", "Explorer", ["cmd-t"]),
    command!(
        newWindow,
        NewWindow,
        "新建窗口",
        "New window",
        "Explorer",
        ["cmd-shift-n"]
    ),
    command!(
        moveTab,
        MoveTabToNewWindow,
        "将标签移到新窗口",
        "Move tab to new window",
        "Explorer",
        ["cmd-alt-shift-n"]
    ),
    command!(
        tabMenu,
        ShowTabWindowMenu,
        "标签与窗口菜单",
        "Tabs and windows",
        "Explorer",
        ["cmd-alt-t"]
    ),
    command!(
        closeTab,
        CloseTab,
        "关闭标签",
        "Close tab",
        "Explorer",
        ["cmd-w"]
    ),
    command!(
        reopenTab,
        ReopenClosedTab,
        "重新打开关闭的标签",
        "Reopen closed tab",
        "Explorer",
        ["cmd-shift-t"]
    ),
    command!(quit, Quit, "退出软件", "Quit application", "", ["cmd-q"]),
    command!(
        refresh,
        Refresh,
        "刷新",
        "Refresh",
        "Explorer",
        ["cmd-r", "f5"]
    ),
    command!(back, Back, "后退", "Back", "Explorer", ["cmd-["]),
    command!(forward, Forward, "前进", "Forward", "Explorer", ["cmd-]"]),
    command!(
        parent,
        Parent,
        "上一级目录",
        "Parent folder",
        "Explorer",
        ["cmd-up"]
    ),
    command!(
        focusPath,
        FocusPath,
        "编辑路径",
        "Edit path",
        "Explorer",
        ["cmd-l"]
    ),
    command!(
        focusSearch,
        FocusSearch,
        "搜索当前目录",
        "Search current folder",
        "Explorer",
        ["cmd-f"]
    ),
    command!(
        quickJump,
        ShowQuickJump,
        "快速前往",
        "Quick jump",
        "Explorer",
        ["cmd-k"]
    ),
    command!(
        selectAll,
        SelectAll,
        "全选文件",
        "Select all files",
        "FilePane",
        ["cmd-a"]
    ),
    command!(
        deselectAll,
        DeselectAll,
        "取消选择",
        "Deselect files",
        "FilePane",
        ["cmd-shift-a"]
    ),
    command!(
        invertSelection,
        InvertSelection,
        "反选",
        "Invert selection",
        "FilePane",
        ["cmd-alt-a"]
    ),
    command!(
        copy,
        CopyFiles,
        "复制文件",
        "Copy files",
        "FilePane",
        ["cmd-c"]
    ),
    command!(
        cut,
        CutFiles,
        "剪切文件",
        "Cut files",
        "FilePane",
        ["cmd-x"]
    ),
    command!(
        paste,
        PasteFiles,
        "粘贴文件",
        "Paste files",
        "FilePane",
        ["cmd-v"]
    ),
    command!(
        undo,
        UndoFileOperation,
        "撤销文件操作",
        "Undo file operation",
        "Explorer",
        ["cmd-z"]
    ),
    command!(
        duplicate,
        DuplicateFiles,
        "创建副本",
        "Duplicate files",
        "FilePane",
        ["cmd-d"]
    ),
    command!(
        copyPaths,
        CopySelectedPaths,
        "复制完整路径",
        "Copy full paths",
        "FilePane",
        ["cmd-shift-c"]
    ),
    command!(
        trash,
        TrashFiles,
        "移到废纸篓",
        "Move to Trash",
        "FilePane",
        ["cmd-backspace", "backspace", "delete"]
    ),
    command!(
        open,
        OpenSelection,
        "打开所选项目",
        "Open selection",
        "FilePane",
        ["enter", "cmd-down"]
    ),
    command!(rename, Rename, "重命名", "Rename", "FilePane", ["f2"]),
    #[cfg(not(windows))]
    command!(
        quickLook,
        QuickLook,
        "快速查看",
        "Quick Look",
        "FilePane",
        ["space"]
    ),
    #[cfg(windows)]
    command!(
        quickLook,
        QuickLook,
        "用默认应用打开",
        "Open with default app",
        "FilePane",
        ["space"]
    ),
    command!(
        info,
        ShowInfo,
        "属性预览",
        "Show information",
        "Explorer",
        ["cmd-i"]
    ),
    command!(
        list,
        ListMode,
        "列表视图",
        "List view",
        "Explorer",
        ["cmd-1"]
    ),
    command!(
        grid,
        GridMode,
        "网格视图",
        "Grid view",
        "Explorer",
        ["cmd-2"]
    ),
    command!(
        columns,
        ColumnMode,
        "分栏视图",
        "Column view",
        "Explorer",
        ["cmd-3"]
    ),
    command!(
        dualPane,
        DualMode,
        "切换窗格布局",
        "Toggle split panes",
        "Explorer",
        ["cmd-4"]
    ),
    command!(
        otherPane,
        FocusOtherPane,
        "切换活动栏",
        "Focus other pane",
        "FilePane && DualPane",
        ["tab", "shift-tab"]
    ),
    command!(
        hidden,
        ToggleHidden,
        "显示隐藏文件",
        "Toggle hidden files",
        "Explorer",
        ["cmd-shift-."]
    ),
    command!(
        settings,
        ShowSettings,
        "打开设置",
        "Open settings",
        "Explorer",
        ["cmd-,"]
    ),
    command!(
        ai,
        ShowAI,
        "智能操作",
        "Smart Actions",
        "FilePane",
        ["cmd-shift-r"]
    ),
    command!(
        help,
        ShowHelp,
        "快捷键设置",
        "Keyboard shortcuts",
        "FilePane",
        ["shift-/"]
    ),
    command!(
        pluginWorkbench,
        ShowPluginWorkbench,
        "插件工作台",
        "Plugin workbench",
        "Explorer",
        []
    ),
];

impl Shortcut {
    pub fn keys(&self, settings: &Settings) -> Vec<String> {
        settings.values["shortcutOverrides"]
            .get(self.id)
            .and_then(Value::as_array)
            .map(|keys| {
                keys.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_else(|| {
                #[cfg(windows)]
                {
                    windows::defaults(self.defaults)
                }
                #[cfg(not(windows))]
                {
                    self.defaults.iter().map(|key| (*key).to_owned()).collect()
                }
            })
    }
}

#[cfg(any(windows, test))]
#[path = "shortcuts_windows.rs"]
mod windows;

pub fn normalize(raw: &str) -> Result<String> {
    if raw.len() > 80 || raw.is_empty() || raw.chars().any(char::is_whitespace) || !raw.is_ascii() {
        return Err(invalid("Use one keyboard shortcut without whitespace"));
    }
    let source = raw.to_ascii_lowercase();
    let (modifiers, key) = if let Some(prefix) = source.strip_suffix("--") {
        (prefix.split('-').collect::<Vec<_>>(), "-")
    } else {
        let mut parts = source.split('-').collect::<Vec<_>>();
        let key = parts.pop().unwrap_or_default();
        (parts, key)
    };
    let order = ["cmd", "ctrl", "alt", "shift"];
    let mut seen = std::collections::HashSet::new();
    if modifiers
        .iter()
        .any(|value| !order.contains(value) || !seen.insert(*value))
    {
        return Err(invalid("Invalid or duplicate shortcut modifier"));
    }
    let function = key
        .strip_prefix('f')
        .and_then(|number| number.parse::<u8>().ok())
        .is_some_and(|number| (1..=24).contains(&number));
    if !(key.len() == 1 && key.as_bytes()[0].is_ascii_graphic()
        || function
        || [
            "enter",
            "space",
            "tab",
            "backspace",
            "delete",
            "up",
            "down",
            "left",
            "right",
            "home",
            "end",
            "pageup",
            "pagedown",
            "escape",
        ]
        .contains(&key))
    {
        return Err(invalid("Unsupported shortcut key"));
    }
    let mut normalized = order
        .into_iter()
        .filter(|modifier| seen.contains(modifier))
        .collect::<Vec<_>>();
    normalized.push(key);
    Ok(normalized.join("-"))
}

pub(super) fn validate(settings: &Settings) -> Result<()> {
    let overrides = settings.values["shortcutOverrides"]
        .as_object()
        .ok_or_else(|| invalid("shortcutOverrides must be an object"))?;
    if overrides
        .keys()
        .any(|id| !SHORTCUTS.iter().any(|command| command.id == id))
    {
        return Err(invalid("Unknown shortcut command"));
    }
    for value in overrides.values() {
        if !value
            .as_array()
            .is_some_and(|keys| keys.len() <= 4 && keys.iter().all(Value::is_string))
        {
            return Err(invalid("A command supports up to four shortcut strings"));
        }
    }
    let mut used = HashMap::new();
    for command in SHORTCUTS {
        for raw in command.keys(settings) {
            let key = normalize(&raw)?;
            if [
                "escape",
                "up",
                "down",
                "left",
                "right",
                "home",
                "end",
                "pageup",
                "pagedown",
                "+",
                "-",
                "=",
                "cmd-+",
                "cmd--",
                "cmd-=",
                "cmd-h",
                "cmd-m",
                "cmd-tab",
                "cmd-space",
                "cmd-alt-escape",
                "cmd-ctrl-q",
            ]
            .contains(&key.as_str())
            {
                return Err(invalid(
                    "This shortcut is reserved for navigation, cancellation or macOS",
                ));
            }
            if !command.context.starts_with("FilePane")
                && !key.starts_with("cmd-")
                && !key.starts_with("ctrl-")
                && !key
                    .strip_prefix('f')
                    .is_some_and(|value| value.parse::<u8>().is_ok())
            {
                return Err(invalid(
                    "Workspace shortcuts need Command, Control or a function key",
                ));
            }
            if let Some(previous) = used.insert(key.clone(), command.id) {
                return Err(invalid(format!("Shortcut {key} conflicts with {previous}")));
            }
        }
    }
    Ok(())
}
