//! 搜索目录只描述设置入口，不拥有或修改偏好值。
use aether_core::{
    Settings,
    material_plugins::{MaterialRegistry, MaterialSource},
    settings::shortcuts::SHORTCUTS,
    theme_plugins::ThemeRegistry,
};

type Field = (&'static str, &'static str, &'static str, &'static str);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reveal {
    None,
    Advanced,
    Palettes,
    Guide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gate {
    Always,
    Materials,
    SelectedMaterial,
    Wallpaper,
    Themes,
    IndependentMedia,
    ThemeSchedule,
}

#[derive(Debug, PartialEq, Eq)]
pub(in crate::views) struct Group {
    pub section: usize,
    pub zh: &'static str,
    pub en: &'static str,
    pub target: Option<&'static str>,
    pub(super) reveal: Reveal,
    gate: Gate,
    fields: &'static [Field],
}

#[rustfmt::skip]
const GROUPS: &[Group] = &[
    Group { section: 5, zh: "初始设置", en: "Initial settings", target: Some("resetPreferences"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("resetPreferences", "还原初始设置", "Restore initial settings", "一键 初始化 重置 恢复 默认 reset defaults initialize factory"),
    ]},
    Group { section: 0, zh: "主题配色", en: "Theme colors", target: Some("mode"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("mode", "主题模式", "Theme mode", "浅色 深色 自动 定时 跟随系统 light dark auto schedule appearance"),
        ("themeBindings", "主题绑定", "Theme bindings", "浅色 深色 配色 绑定 白色 黑色 light dark palette binding"),
    ]},
    Group { section: 0, zh: "主题配色", en: "Theme colors", target: Some("mode"), reveal: Reveal::None, gate: Gate::ThemeSchedule, fields: &[
        ("themeLightTime", "浅色开始时间", "Light theme start", "定时 时间 schedule time"),
        ("themeDarkTime", "深色开始时间", "Dark theme start", "定时 时间 schedule time"),
    ]},
    Group { section: 0, zh: "主题配色", en: "Theme colors", target: None, reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("accentColor", "自定义强调色", "Custom accent", "主题 颜色 seed color"),
        ("customColorPalettes", "保存的配色", "Saved palettes", "配色库 保存 删除 自定义 palette"),
    ]},
    Group { section: 0, zh: "主题配色", en: "Theme colors", target: Some("theme-library"), reveal: Reveal::Palettes, gate: Gate::Themes, fields: &[
        ("themePlugins", "更多配色", "More palettes", "传统色 撞色 中国色 主题插件 theme palette"),
    ]},
    Group { section: 0, zh: "高级颜色", en: "Advanced colors", target: None, reveal: Reveal::Advanced, gate: Gate::Always, fields: &[
        ("colorTextPrimary", "主要文字", "Primary text", "颜色 color"),
        ("colorTextSecondary", "辅助文字", "Secondary text", "颜色 color"),
        ("colorSelectedFg", "选中文字", "Selected text", "颜色 color"),
        ("colorHoverFg", "悬停文字", "Hovered text", "颜色 color"),
        ("colorAppBg", "应用背景", "App background", "底色 color"),
        ("colorPanelBg", "文件区与面板背景", "Panel background", "文件背景 面板背景 底色 color"),
        ("colorSearchBg", "搜索框背景", "Search background", "底色 color"),
        ("colorSelectedBg", "选中背景", "Selected background", "底色 color"),
        ("colorHoverBg", "悬停背景", "Hovered background", "底色 color"),
        ("colorIcon", "图标", "Icons", "颜色 color"),
        ("colorActiveIconBg", "活动图标背景", "Active icon background", "颜色 color"),
        ("colorTagSelected", "标签选中", "Selected tags", "颜色 color"),
        ("colorBorder", "边框", "Borders", "颜色 color"),
        ("colorDivider", "分隔线", "Dividers", "颜色 color"),
        ("colorShadow", "阴影", "Shadows", "颜色 color"),
    ]},
    Group { section: 0, zh: "右键菜单", en: "Context menu", target: None, reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("useSystemContextMenu", "右键菜单", "Context menu", "MD Material Design 系统菜单 原生菜单 app native system menu style"),
    ]},
    Group { section: 0, zh: "界面皮肤", en: "Skins", target: Some("skinPlugins"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("skinPlugins", "界面皮肤", "Skins", "皮肤 安装 外观 布局 skin appearance layout"),
    ]},
    Group { section: 0, zh: "外观方案", en: "Appearance presets", target: Some("appearancePresets"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("appearancePresets", "外观方案", "Appearance presets", "保存 组合 皮肤 图标 配色 材质 save skin icons theme material"),
    ]},
    Group { section: 0, zh: "标签布局", en: "Tab layout", target: Some("verticalTabs"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("verticalTabs", "垂直标签", "Vertical tabs", "标签 分组 水平 左侧 竖向 tabs groups horizontal vertical"),
        ("verticalTabsCollapsed", "收起垂直标签栏", "Collapse vertical tab bar", "图标 标签栏 compact icons collapse"),
        ("verticalTabsWidth", "标签栏宽度", "Tab bar width", "垂直 标签 宽度 调整 width resize rail"),
    ]},
    Group { section: 0, zh: "图标", en: "Icons", target: Some("fileIcons"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("fileIcons", "图标", "Icons", "默认 轻彩 青彩 文件夹 原版 切换 icon folder soft original default"),
    ]},
    Group { section: 0, zh: "文件布局", en: "File layout", target: None, reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("gridWidth", "网格宽度", "Grid width", "卡片 尺寸 大小"),
        ("gridHeight", "网格高度", "Grid height", "卡片 尺寸 大小"),
        ("gridGap", "卡片间距", "Grid gap", "网格 spacing"),
        ("columnWidth", "分栏宽度", "Column width", "Miller 尺寸 大小"),
        ("columnHeight", "分栏行高", "Column row height", "Miller 尺寸 大小"),
        ("mediaGridLinked", "媒体网格使用常规尺寸", "Use regular dimensions for media", "图片 视频 独立 网格 宽度 高度 media grid width height"),
        ("listDensity", "列表密度", "List density", "紧凑 舒适 compact relaxed"),
        ("listZoom", "列表缩放", "List zoom", "大小 比例"),
        ("gridZoom", "网格缩放", "Grid zoom", "大小 比例"),
        ("columnZoom", "分栏缩放", "Column zoom", "Miller 大小 比例"),
        ("wheelZoomEnabled", "滚轮缩放", "Wheel zoom", "按住 Command Ctrl 修饰键 滚轮缩放 wheel zoom"),
    ]},
    Group { section: 0, zh: "文件布局", en: "File layout", target: None, reveal: Reveal::None, gate: Gate::IndependentMedia, fields: &[
        ("mediaGridWidth", "媒体卡片宽度", "Media card width", "图片 视频 大小"),
        ("mediaGridHeight", "媒体卡片高度", "Media card height", "图片 视频 大小"),
    ]},
    Group { section: 0, zh: "侧栏布局", en: "Sidebar layout", target: Some("sidebar-layout"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("sidebarLayout", "侧栏内容与顺序", "Sidebar content and order", "侧边栏 收藏 项目 显隐 排序 sidebar"),
    ]},
    Group { section: 0, zh: "文字与语言", en: "Typography & language", target: None, reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("fontFamily", "界面字体", "Interface font", "选择字体 搜索字体 font family"),
        ("fontSize", "字体大小", "Font size", "字号 text typography"),
        ("fontWeight", "字体粗细", "Font weight", "字重 text typography"),
        ("language", "界面语言", "Interface language", "中文 英文 法文 俄文 日语 韩语 德语 Deutsch 跟随系统 followSystemLanguage language locale"),
    ]},
    Group { section: 0, zh: "表面材质", en: "Surface materials", target: None, reveal: Reveal::None, gate: Gate::Materials, fields: &[
        ("liquidGlassSource", "玻璃来源", "Glass source", "材质 material"),
    ]},
    Group { section: 0, zh: "表面材质", en: "Surface materials", target: None, reveal: Reveal::None, gate: Gate::SelectedMaterial, fields: &[
        ("enableLiquidGlass", "Liquid Glass", "Liquid Glass", "玻璃 材质 开关 启用"),
        ("transparency", "表面不透明度", "Surface opacity", "玻璃 透明度 glass alpha transparency"),
        ("liquidGlassAutoContrast", "自动增强文字对比度", "Automatic text contrast", "可读性 玻璃 glass readability"),
    ]},
    Group { section: 0, zh: "表面材质", en: "Surface materials", target: None, reveal: Reveal::None, gate: Gate::Wallpaper, fields: &[
        ("liquidGlassRange", "折射范围", "Refraction range", "壁纸 玻璃 glass"),
    ]},
    Group { section: 0, zh: "壁纸与背景", en: "Wallpaper & background", target: None, reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("wallpaperEnabled", "启用壁纸", "Enable wallpaper", "开启 关闭 开关 image background"),
        ("wallpaperUrl", "壁纸路径或 HTTPS 地址", "Wallpaper path or HTTPS URL", "选择 图片 来源 image background"),
        ("wallpaperBlur", "壁纸模糊", "Wallpaper blur", "清晰度 背景 background sharpness"),
        ("enableGradient", "色彩氛围", "Color atmosphere", "渐变 背景 gradient background"),
    ]},
    Group { section: 1, zh: "浏览习惯", en: "Browsing preferences", target: None, reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("alternatingFileRows", "交替高亮文件", "Alternating file rows", "斑马纹 条纹 底色 stripes"),
        ("showHiddenFiles", "显示隐藏文件", "Show hidden files", "隐藏文件夹 dotfiles"),
        ("showFolderSizeInList", "估算文件夹大小", "Estimate folder sizes", "统计 文件大小 folder size"),
        ("showPreviewPanel", "显示预览面板", "Show preview panel", "信息 元数据 inspector metadata"),
        #[cfg(not(windows))]
        ("enableSpacePreview", "空格快速查看", "Space Quick Look", "预览 系统 preview"),
        #[cfg(windows)]
        ("enableSpacePreview", "空格打开文件", "Space to open files", "快速查看 预览 系统 默认应用 preview default app"),
        ("enableMultiWindow", "多窗口模式", "Multiple windows", "独立 新建 窗口 new window"),
        ("enablePermanentDelete", "允许永久删除", "Allow permanent deletion", "保护 删除 确认 安全 delete safeguard"),
    ]},
    Group { section: 1, zh: "默认首页", en: "Default home", target: Some("defaultHomePath"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("defaultHomePath", "默认首页", "Default home", "启动 默认文件夹 收藏 home startup favorites"),
    ]},
    Group { section: 1, zh: "列表列", en: "List columns", target: Some("listColumns"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("listColumns", "列表列与顺序", "List columns and order", "修改日期 创建日期 名称 标签 列宽 宽度 大小 类型 序号 columns order widths ordinal row number"),
    ]},
    Group { section: 1, zh: "终端", en: "Terminal", target: None, reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("terminalApp", "终端应用", "Terminal application", "Otty iTerm Rex 选择 terminal"),
        ("terminalArgs", "终端参数", "Terminal arguments", "命令行 command line"),
        ("customTerminalCommand", "自定义终端命令", "Custom terminal command", "命令行 command line"),
    ]},
    Group { section: 1, zh: "拖放", en: "Drag and drop", target: Some("file-interaction"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("crossWindowDropDefault", "跨窗口拖放", "Drag between windows", "复制 移动 询问 copy move ask"),
    ]},
    Group { section: 1, zh: "设置备份", en: "Settings backup", target: Some("settings-backup"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("settingsBackup", "导入与导出设置", "Import and export settings", "偏好 备份 JSON preferences backup"),
    ]},
    Group { section: 2, zh: "工具栏", en: "Toolbar", target: Some("toolbarLayout"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("toolbarLayout", "工具栏内容与顺序", "Toolbar content and order", "显隐 按钮 排序 恢复 toolbar"),
    ]},
    Group { section: 2, zh: "快捷键", en: "Keyboard shortcuts", target: Some("shortcuts"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("shortcutOverrides", "自定义快捷键", "Custom keyboard shortcuts", "按键 组合 冲突 恢复 shortcuts keybinding keyboard"),
    ]},
    Group { section: 1, zh: "终端启动脚本", en: "Terminal startup scripts", target: None, reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("terminalCommandsEnabled", "启用终端自定义命令", "Enable terminal commands", "启动 执行 terminal script"),
        ("terminalScripts", "终端启动脚本", "Terminal startup scripts", "添加 编辑 选择 删除 命令 shell script"),
    ]},
    Group { section: 3, zh: "扩展动作", en: "Extensions", target: Some("extensions"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("contextMenuExtensions", "自定义文件菜单动作", "Custom file menu actions", "右键 扩展 命令 脚本 URL extension context menu"),
    ]},
    Group { section: 4, zh: "AI 提供商", en: "AI providers", target: Some("aiProviders"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("aiProviders", "AI 服务与模型", "AI services and models", "Ollama OpenAI API 密钥 地址 模型 key model endpoint"),
    ]},
    Group { section: 4, zh: "AI 文件操作历史", en: "AI file operation history", target: None, reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("aiOpsHistoryRetentionDays", "历史保留天数", "History retention", "AI 历史 记录 天数 days"),
    ]},
    Group { section: 5, zh: "权限与诊断", en: "Privacy & diagnostics", target: Some("diagnostics"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("diagnostics", "权限与诊断", "Privacy & diagnostics", "文件访问 允许 日志 故障 修复 permission access log"),
    ]},
    Group { section: 5, zh: "诊断", en: "Diagnostics", target: None, reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("enableDevTools", "显示性能诊断", "Show performance diagnostics", "状态栏 任务 窗口 status bar tasks windows"),
        ("crashReport", "最近一次崩溃", "Latest crash", "日志 配置目录 异常 复制 panic logs settings folder copy"),
    ]},
    Group { section: 6, zh: "关于与更新", en: "About", target: Some("about"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("about", "版本与软件更新", "Version and software updates", "关于 检查 更新 反馈 问题 version update about feedback GitHub issue"),
    ]},
    Group { section: 7, zh: "操作指南", en: "Operation guide", target: Some("guide"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("guide", "操作指南", "Operation guide", "帮助 使用 说明 快捷 操作 手册 help manual"),
    ]},
    Group { section: 8, zh: "插件", en: "Plugins", target: Some("plugins"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("plugins", "安装与管理插件", "Install and manage plugins", "官方 我的 本地 批量 启用 停用 语言 壁纸 折射 原生 玻璃工具栏 主题 plugin material refraction toolbar glass theme language"),
    ]},
    Group { section: 8, zh: "工作台方案", en: "Workbench profiles", target: Some("workbenchProfiles"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("workbenchProfiles", "工作台方案", "Workbench profiles", "保存 恢复 导入 导出 组合 workbench profile"),
    ]},
    Group { section: 8, zh: "文件图标", en: "File icons", target: Some("iconPlugins"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("iconPlugins", "文件图标插件", "File icon plugins", "图标 文件夹 轻彩 原版 使用 切换 恢复 icon folder soft original"),
    ]},
    Group { section: 8, zh: "发现", en: "Discover", target: Some("pluginDiscovery"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("pluginDiscovery", "发现皮肤与图标", "Discover skins & icons", "访达 经典 访达经典 轻彩 影像交付 数据检查 组合包 finder classic soft color aether-set"),
    ]},
    Group { section: 8, zh: "主题插件", en: "Theme plugins", target: None, reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("showMorePalettes", "显示更多配色", "Show more palettes", "开关 隐藏 主题 配色库 theme colors palette library visibility"),
    ]},
    Group { section: 9, zh: "访达服务", en: "Finder services", target: Some("finderServices"), reveal: Reveal::None, gate: Gate::Always, fields: &[
        ("finderServices", "访达服务", "Finder services", "Finder service 在Aether中显示"),
    ]},
];

#[rustfmt::skip]
const SHORTCUT_GROUP: Group = Group { section: 2, zh: "快捷键", en: "Keyboard shortcuts", target: None, reveal: Reveal::None, gate: Gate::Always, fields: &[] };

const GUIDE_GROUP: Group = Group {
    section: 7,
    zh: "指南",
    en: "Guide",
    target: None,
    reveal: Reveal::Guide,
    gate: Gate::Always,
    fields: &[],
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::views) struct Hit {
    pub key: &'static str,
    pub zh: &'static str,
    pub en: &'static str,
    pub group: &'static Group,
}

impl Hit {
    fn labels(self, registry: &MaterialRegistry) -> (&str, &str) {
        if self.group.reveal == Reveal::Guide {
            return super::guide::heading(self.zh, self.en);
        }
        if self.key == "liquidGlassRange"
            && let Some(field) = registry.surface_field()
        {
            return (&field.label, &field.english);
        }
        (self.zh, self.en)
    }

    pub(in crate::views) fn label(self, registry: &MaterialRegistry) -> String {
        let (zh, en) = self.labels(registry);
        crate::i18n::text(zh, en)
    }

    pub fn target(self) -> &'static str {
        self.group.target.unwrap_or(self.key)
    }
}

pub(in crate::views) fn search(
    query: &str,
    settings: &Settings,
    materials: &MaterialRegistry,
) -> Vec<Hit> {
    let query = crate::state::quick_jump::settings_query(query).unwrap_or(query);
    matching(query, settings, materials, false)
}

pub(super) fn section_items(
    section: usize,
    settings: &Settings,
    materials: &MaterialRegistry,
) -> Vec<Hit> {
    let mut groups = std::collections::HashSet::new();
    matching("", settings, materials, true)
        .into_iter()
        .filter(|hit| hit.group.section == section)
        .filter(|hit| groups.insert((hit.group.zh, hit.group.en)))
        .map(|hit| Hit {
            zh: hit.group.zh,
            en: hit.group.en,
            ..hit
        })
        .collect()
}

fn matching(
    query: &str,
    settings: &Settings,
    registry: &MaterialRegistry,
    browse: bool,
) -> Vec<Hit> {
    let query = query.trim().to_lowercase();
    if query.is_empty() && !browse {
        return Vec::new();
    }
    let terms = query.split_whitespace().collect::<Vec<_>>();
    let names = registry
        .packages
        .iter()
        .filter(|p| {
            p.enabled
                && matches!(
                    p.package.contributes.material.source,
                    MaterialSource::Native | MaterialSource::Wallpaper
                )
        })
        .map(|p| p.package.name.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let materials = registry.has_window_material();
    let presets = registry.selected_color_presets(settings);
    let selected_material = presets.is_some();
    let mut background_keywords = String::new();
    if let Some(presets) = presets {
        background_keywords.push_str("透明度 不透明度 alpha opacity");
        for (_, preset) in presets {
            background_keywords.push_str(&format!(" {} {}", preset.label, preset.english));
        }
    }
    let themes = settings.bool("showMorePalettes")
        && ThemeRegistry::from_settings(settings)
            .packages
            .iter()
            .any(|package| {
                package.enabled && crate::theme::supports_theme_plugin(&package.package.id)
            });
    let mut ranked = Vec::new();
    let mut add = |group: &'static Group, (key, zh, en, aliases): Field, extra: &str| {
        let hit = Hit { key, zh, en, group };
        let (zh, en) = hit.labels(registry);
        let (_, section_zh, section_en) = super::SECTIONS[group.section];
        let label = crate::i18n::text(zh, en);
        let localized_path = format!(
            "{} {}",
            crate::i18n::text(section_zh, section_en),
            crate::i18n::text(group.zh, group.en)
        );
        let text = format!("{key} {zh} {en} {aliases} {} {} {section_zh} {section_en} {localized_path} {label} {extra}", group.zh, group.en).to_lowercase();
        if terms.iter().all(|term| text.contains(term)) {
            let rank = if [
                zh.to_lowercase(),
                en.to_lowercase(),
                label.to_lowercase(),
                key.to_lowercase(),
            ]
            .contains(&query)
            {
                0
            } else if zh.to_lowercase().starts_with(&query) || en.to_lowercase().starts_with(&query)
            {
                1
            } else {
                2
            };
            // 即使指南标题完全匹配，也把可以直接操作的设置排在前面。
            ranked.push(((group.reveal == Reveal::Guide, rank), hit));
        }
    };
    for group in GROUPS {
        if !super::section_available(group.section) {
            continue;
        }
        let visible = match group.gate {
            Gate::Always => true,
            Gate::Materials => materials,
            Gate::SelectedMaterial => selected_material,
            Gate::Wallpaper => {
                selected_material
                    && settings.liquid_glass_source() == MaterialSource::Wallpaper.id()
            }
            Gate::Themes => themes,
            Gate::IndependentMedia => !settings.bool("mediaGridLinked"),
            Gate::ThemeSchedule => settings.string("mode") == "schedule",
        };
        if visible {
            for field in group.fields {
                let extra = if crate::theme::transparency::is_background(field.0) {
                    background_keywords.as_str()
                } else if field.0 == "liquidGlassSource" {
                    &names
                } else {
                    ""
                };
                add(group, *field, extra);
            }
        }
    }
    for command in SHORTCUTS.iter().filter(|_| !browse) {
        add(
            &SHORTCUT_GROUP,
            (command.id, command.zh, command.en, command.id),
            &command.keys(settings).join(" "),
        );
    }
    if !browse {
        for (zh, en) in super::guide::entries() {
            let aliases = match zh {
                "恢复误删的文件" => "找回文件 撤销删除 恢复删除 recover trash",
                "插件批量改名与分组" => "批量重命名 sorted-",
                "切换皮肤与保存外观" => "更换皮肤 换肤 change skin",
                "代码预览与高亮" => "代码高亮 syntax highlighting",
                "从文件窗口直达设置" => "s:: set: 搜索设置",
                _ => "",
            };
            add(&GUIDE_GROUP, (zh, zh, en, aliases), en);
        }
    }
    ranked.sort_by_key(|(rank, _)| *rank);
    ranked.into_iter().map(|(_, hit)| hit).collect()
}

#[cfg(all(feature = "visual-test", target_os = "macos"))]
pub(crate) fn rendered_search_targets(
    settings: &Settings,
    materials: &MaterialRegistry,
) -> Vec<(&'static str, &'static str, usize)> {
    GROUPS
        .iter()
        .flat_map(|group| group.fields.iter().map(|field| field.0))
        .chain(SHORTCUTS.iter().map(|command| command.id))
        .filter_map(|key| {
            search(key, settings, materials)
                .into_iter()
                .find(|hit| hit.key == key)
                .map(|hit| (hit.key, hit.target(), hit.group.section))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn search(query: &str, settings: &Settings) -> Vec<Hit> {
        super::search(query, settings, &MaterialRegistry::from_settings(settings))
    }
    fn section_items(section: usize, settings: &Settings) -> Vec<Hit> {
        super::section_items(
            section,
            settings,
            &MaterialRegistry::from_settings(settings),
        )
    }

    #[test]
    fn plugin_label_drives_display_and_search_in_both_languages() {
        let mut settings = Settings::default();
        settings
            .set("liquidGlassSource", "wallpaper".into())
            .unwrap();
        let mut registry = MaterialRegistry::default();
        registry
            .install(
                aether_core::material_plugins::MaterialPackage::parse(include_bytes!(
                    "../../../../../examples/ripple.json"
                ))
                .unwrap(),
                false,
            )
            .unwrap();
        let hits = super::search("波纹强度", &settings, &registry);
        assert_eq!(hits[0].key, "liquidGlassRange");
        let (zh, en) = hits[0].labels(&registry);
        assert_eq!(zh, "波纹强度");
        assert_eq!(
            super::search(en, &settings, &registry)[0].key,
            "liquidGlassRange"
        );
        assert!(super::search("refraction range", &settings, &registry).is_empty());
    }

    #[test]
    fn disabled_geometry_withdraws_navigation_and_all_dependent_results() {
        let mut settings = Settings::default();
        settings
            .set("liquidGlassSource", "wallpaper".into())
            .unwrap();
        let mut registry = MaterialRegistry::default();
        registry
            .install(
                aether_core::material_plugins::MaterialPackage::parse(include_bytes!(
                    "../../../../../plugins/materials/wallpaper-refraction.json"
                ))
                .unwrap(),
                true,
            )
            .unwrap();
        settings
            .set("materialPlugins", serde_json::to_value(&registry).unwrap())
            .unwrap();
        let effective = registry.effective(&settings, &Default::default());
        for key in [
            "liquidGlassRange",
            "liquidGlassSource",
            "enableLiquidGlass",
            "透明玻璃",
        ] {
            assert!(super::search(key, &settings, &effective).is_empty());
        }
        assert!(
            !super::section_items(0, &settings, &effective)
                .iter()
                .any(|hit| hit.zh == "表面材质")
        );
    }

    #[test]
    fn navigation_uses_setting_groups_while_search_keeps_individual_fields() {
        let settings = Settings::default();
        assert!(search("", &settings).is_empty());
        let items = section_items(0, &settings);
        assert_eq!(
            items.iter().map(|hit| hit.zh).collect::<Vec<_>>(),
            [
                "主题配色",
                "高级颜色",
                "右键菜单",
                "界面皮肤",
                "外观方案",
                "标签布局",
                "图标",
                "文件布局",
                "侧栏布局",
                "文字与语言",
                "壁纸与背景",
            ]
        );
        assert!(
            search("外观方案", &settings)
                .iter()
                .any(|hit| hit.target() == "appearancePresets")
        );
        assert!(
            search("皮肤", &settings)
                .iter()
                .any(|hit| hit.target() == "skinPlugins")
        );
        for query in ["访达经典", "轻彩", "finder classic", "aether-set"] {
            assert!(
                search(query, &settings)
                    .iter()
                    .any(|hit| hit.target() == "pluginDiscovery")
            );
        }
        assert!(items.iter().any(|hit| hit.key == "fontFamily"));
        assert!(!items.iter().any(|hit| hit.key == "fontSize"));
        for key in ["fontSize", "colorTextSecondary", "wheelZoomEnabled"] {
            assert!(search(key, &settings).iter().any(|hit| hit.key == key));
        }
    }

    #[test]
    fn navigation_reuses_visible_targets_and_reset_belongs_to_privacy() {
        let settings = Settings::default();
        let reset = search("resetPreferences", &settings)
            .into_iter()
            .find(|hit| hit.key == "resetPreferences")
            .unwrap();
        assert_eq!(
            (reset.group.section, reset.target()),
            (5, "resetPreferences")
        );
        assert!(
            !section_items(0, &settings)
                .iter()
                .any(|hit| hit.key == "liquidGlassRange")
        );
    }

    #[test]
    fn hidden_palettes_offer_the_plugin_switch_without_a_dead_appearance_target() {
        use aether_core::theme_plugins::ThemeRegistry;
        let mut settings = Settings::default();
        settings.set("showMorePalettes", false.into()).unwrap();
        let mut registry = ThemeRegistry::default();
        registry
            .install(
                aether_core::theme_plugins::ThemePackage::parse(include_bytes!(
                    "../../../../../plugins/themes/chinese-elegance-v2.json"
                ))
                .unwrap(),
                true,
            )
            .unwrap();
        settings
            .set("themePlugins", serde_json::to_value(registry).unwrap())
            .unwrap();
        let hits = search("更多配色", &settings);
        assert!(
            hits.iter()
                .any(|hit| hit.key == "showMorePalettes" && hit.group.section == 8)
        );
        assert!(!hits.iter().any(|hit| hit.target() == "theme-library"));
        settings.set("showMorePalettes", true.into()).unwrap();
        assert_eq!(
            section_items(0, &settings)
                .iter()
                .filter(|hit| hit.zh == "主题配色")
                .count(),
            1
        );
        assert!(
            search("更多配色", &settings)
                .iter()
                .any(|hit| hit.target() == "theme-library")
        );
        settings.set("showMorePalettes", false.into()).unwrap();
        assert!(
            !search("themePlugins", &settings)
                .iter()
                .any(|hit| hit.target() == "theme-library")
        );
    }

    #[test]
    fn palette_library_navigation_ignores_installed_but_disabled_theme_plugins() {
        let mut settings = Settings::default();
        let mut registry = ThemeRegistry::default();
        let package = aether_core::theme_plugins::ThemePackage::parse(include_bytes!(
            "../../../../../plugins/themes/chinese-elegance-v2.json"
        ))
        .unwrap();
        registry.install(package, true).unwrap();
        registry
            .set_enabled(crate::theme::ELEGANCE_V2_ID, false)
            .unwrap();
        settings
            .set("themePlugins", serde_json::to_value(registry).unwrap())
            .unwrap();
        settings.set("showMorePalettes", true.into()).unwrap();
        assert!(
            !search("更多配色", &settings)
                .iter()
                .any(|hit| hit.target() == "theme-library")
        );
    }

    #[test]
    fn palette_library_navigation_ignores_enabled_legacy_theme_plugins() {
        let mut settings = Settings::default();
        let mut registry = ThemeRegistry::default();
        let legacy = aether_core::theme_plugins::ThemePackage::parse(include_bytes!(
            "../../../../../plugins/themes/chinese-colors.json"
        ))
        .unwrap();
        registry.install(legacy, true).unwrap();
        registry
            .set_enabled("official.chinese-colors", true)
            .unwrap();
        settings
            .set("themePlugins", serde_json::to_value(registry).unwrap())
            .unwrap();
        settings.set("showMorePalettes", true.into()).unwrap();

        assert!(
            !search("更多配色", &settings)
                .iter()
                .any(|hit| hit.target() == "theme-library")
        );
    }

    #[test]
    fn settings_search_matches_chinese_and_case_insensitive_english_words() {
        for query in ["壁纸 模糊", "  WALLPAPER blur  ", "wallpaperBlur"] {
            assert_eq!(
                search(query, &Settings::default())
                    .first()
                    .map(|hit| hit.key),
                Some("wallpaperBlur"),
                "{query}"
            );
        }
    }

    #[test]
    fn guide_titles_are_unique_searchable_anchors_and_do_not_displace_settings() {
        let settings = Settings::default();
        let mut keys = std::collections::HashSet::new();
        for (zh, en) in super::super::guide::entries() {
            assert!(keys.insert(zh) && !zh.is_empty());
            for title in [zh, en] {
                assert!(!title.trim().is_empty());
                assert!(
                    search(title, &settings).iter().any(|h| h.target() == zh),
                    "{title}"
                );
            }
        }
        assert_eq!(search("s::恢复误删", &settings)[0].group.section, 7);
        if cfg!(windows) {
            for (query, key) in [
                ("s::Ctrl + 单击目录", "⌘ + 单击目录"),
                ("s::Ctrl + double-click a folder", "⌘ + 双击目录"),
                ("s::回收站", "移到废纸篓"),
            ] {
                assert!(search(query, &settings).iter().any(|h| h.target() == key));
            }
        }
        assert_eq!(search("s：：壁纸 模糊", &settings)[0].key, "wallpaperBlur");
        assert_eq!(search("set:font size", &settings)[0].key, "fontSize");
        assert!(
            section_items(7, &settings)
                .iter()
                .all(|hit| hit.key == "guide")
        );
    }

    #[test]
    fn settings_search_has_empty_and_unique_stable_results() {
        for query in ["", " \t ", "no-setting-by-this-name-923"] {
            assert!(search(query, &Settings::default()).is_empty());
        }
        let first = search("壁纸", &Settings::default());
        assert!(!first.is_empty());
        assert_eq!(first, search("壁纸", &Settings::default()));
        let keys = first
            .iter()
            .map(|hit| hit.key)
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(keys.len(), first.len());
    }

    #[test]
    fn missing_materials_offer_plugins_instead_of_a_hidden_setting() {
        let results = search("折射", &Settings::default());
        assert!(results.iter().any(|hit| hit.key == "plugins"));
        assert!(!results.iter().any(|hit| hit.key == "transparency"));
    }

    #[test]
    fn toolbar_glass_alone_does_not_expose_window_glass_settings() {
        let mut settings = Settings::default();
        let mut registry = MaterialRegistry::default();
        let toolbar = aether_core::material_plugins::MaterialPackage::parse(include_bytes!(
            "../../../../../plugins/materials/toolbar-glass.json"
        ))
        .unwrap();
        registry.install(toolbar, true).unwrap();
        settings
            .set("materialPlugins", serde_json::to_value(registry).unwrap())
            .unwrap();
        assert!(
            !search("surface opacity", &settings)
                .iter()
                .any(|hit| hit.key == "transparency")
        );
        assert!(
            !search("opacity", &settings)
                .iter()
                .any(|hit| hit.key == "colorPanelBg")
        );
        assert!(
            search("面板背景", &settings)
                .iter()
                .any(|hit| hit.key == "colorPanelBg")
        );
        assert!(
            search("玻璃工具栏", &settings)
                .iter()
                .any(|hit| hit.key == "plugins")
        );
    }

    #[test]
    fn background_preset_search_follows_the_active_slot() {
        use aether_core::material_plugins::MaterialPackage;
        let mut settings = Settings::default();
        settings.set("liquidGlassSource", "native".into()).unwrap();
        let mut registry = MaterialRegistry::default();
        let cards = MaterialPackage::parse(include_bytes!(
            "../../../../../examples/glass-swatches.json"
        ))
        .unwrap();
        registry.install(cards, false).unwrap();
        let sync = |settings: &mut Settings, registry: &MaterialRegistry| {
            settings
                .set("materialPlugins", serde_json::to_value(registry).unwrap())
                .unwrap();
        };
        sync(&mut settings, &registry);
        assert!(search("潮汐蓝", &settings).is_empty());
        registry
            .install(
                MaterialPackage::parse(include_bytes!(
                    "../../../../../plugins/materials/native-glass.json"
                ))
                .unwrap(),
                true,
            )
            .unwrap();
        sync(&mut settings, &registry);
        for query in ["潮汐蓝", "Tidal blue", "透明玻璃"] {
            assert!(
                search(query, &settings)
                    .iter()
                    .any(|hit| hit.key == "colorPanelBg"),
                "{query}"
            );
        }
        registry
            .set_enabled("example.glass-swatches", false)
            .unwrap();
        sync(&mut settings, &registry);
        assert!(search("潮汐蓝", &settings).is_empty());
        assert!(!search("透明玻璃", &settings).is_empty());
        registry
            .set_enabled("official.native-glass", false)
            .unwrap();
        sync(&mut settings, &registry);
        assert!(search("透明玻璃", &settings).is_empty());
    }

    #[test]
    fn catalog_ids_are_unique_and_every_entry_names_a_real_category() {
        let mut ids = std::collections::HashSet::new();
        for group in GROUPS.iter().chain(std::iter::once(&SHORTCUT_GROUP)) {
            assert!(group.section < super::super::SECTIONS.len());
            for (key, zh, en, _) in group.fields {
                assert!(ids.insert(*key), "duplicate search ID: {key}");
                assert!(!zh.is_empty() && !en.is_empty());
            }
        }
        for command in SHORTCUTS {
            assert!(ids.insert(command.id), "duplicate shortcut: {}", command.id);
        }
    }

    #[test]
    fn installed_materials_and_independent_media_expose_only_rendered_controls() {
        let mut settings = Settings::default();
        let mut registry = MaterialRegistry::default();
        registry
            .install(
                aether_core::material_plugins::MaterialPackage::parse(include_bytes!(
                    "../../../../../plugins/materials/wallpaper-refraction.json"
                ))
                .unwrap(),
                true,
            )
            .unwrap();
        settings
            .set("materialPlugins", serde_json::to_value(&registry).unwrap())
            .unwrap();
        settings.set("liquidGlassSource", "native".into()).unwrap();
        assert!(
            search("glass source", &settings)
                .iter()
                .any(|hit| hit.key == "liquidGlassSource")
        );
        assert!(search("surface opacity", &settings).is_empty());
        assert!(search("enableLiquidGlass", &settings).is_empty());
        assert!(
            !search("refraction range", &settings)
                .iter()
                .any(|hit| hit.key == "liquidGlassRange")
        );
        settings
            .set("liquidGlassSource", "wallpaper".into())
            .unwrap();
        assert!(
            search("surface opacity", &settings)
                .iter()
                .any(|hit| hit.key == "transparency")
        );
        assert!(
            search("refraction range", &settings)
                .iter()
                .any(|hit| hit.key == "liquidGlassRange")
        );
        assert!(
            !search("mediaGridWidth", &settings)
                .iter()
                .any(|hit| hit.key == "mediaGridWidth")
        );
        settings.set("mediaGridLinked", false.into()).unwrap();
        assert!(
            search("mediaGridWidth", &settings)
                .iter()
                .any(|hit| hit.key == "mediaGridWidth")
        );
        let groups = section_items(0, &settings);
        for label in ["表面材质", "文件布局"] {
            assert_eq!(groups.iter().filter(|hit| hit.zh == label).count(), 1);
        }
        let advanced = groups.iter().find(|hit| hit.zh == "高级颜色").unwrap();
        assert_eq!(advanced.group.reveal, Reveal::Advanced);
        assert_eq!(advanced.target(), "colorTextPrimary");
        registry
            .set_enabled("official.wallpaper-refraction", false)
            .unwrap();
        settings
            .set("materialPlugins", serde_json::to_value(registry).unwrap())
            .unwrap();
        assert!(
            !section_items(0, &settings)
                .iter()
                .any(|hit| hit.zh == "表面材质")
        );
        assert!(search("refraction range", &settings).is_empty());
        assert!(search("glass source", &settings).is_empty());
    }
}
