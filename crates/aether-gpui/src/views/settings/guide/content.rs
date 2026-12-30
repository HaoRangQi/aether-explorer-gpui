pub(super) struct Topic {
    pub symbol: &'static str,
    pub zh: &'static str,
    pub en: &'static str,
    pub rows: &'static [(&'static str, &'static str, &'static str, &'static str)],
}

pub(super) const TOPICS: &[Topic] = &[
    Topic {
        symbol: "touch_app",
        zh: "打开与选择",
        en: "Opening and selection",
        rows: &[
            (
                "打开目录或文件",
                "Open folders and files",
                "列表和网格双击打开；Miller 分栏单击目录展开下一列。文件使用系统默认应用打开。",
                "Double-click in List or Grid. In Columns, click a folder to expand the next column. Files open in their default app.",
            ),
            (
                "在列表中展开文件夹",
                "Expand folders in List",
                "在受支持的本地目录中，点名称旁的箭头查看下一层。点缩进行会清除本栏原选择；双击文件夹进入后，才能勾选里面的项目。全选只选当前层，但删除文件夹会删除其中全部内容。",
                "In supported local folders, click the arrow by a folder to see its contents. Clicking an indented row clears this pane’s selection. Enter the folder before selecting items inside. Select All covers only the current level. Deleting a folder includes its contents.",
            ),
            (
                "⌘ + 单击目录",
                "⌘ + click a folder",
                "在新标签页打开该目录。为区分双击，单击会等待系统双击间隔后执行。侧栏目录、首页驱动器和最近目录也支持。",
                "Open the folder in a new tab after the system double-click interval. Also works for sidebar folders, Home drives and recent folders.",
            ),
            (
                "⌘ + 双击目录",
                "⌘ + double-click a folder",
                "在独立窗口打开该目录，不额外创建标签页。",
                "Open the folder in a separate window without also creating a tab.",
            ),
            (
                "多选与范围选择",
                "Multiple and range selection",
                "显示勾选框时，只有点方框才会勾选。点文件名或图标可聚焦，不替换已勾选的项目。点首项方框，再按住 Shift 点末项方框可连续选择。也可从空白处拖动框选。",
                "When checkboxes are visible, click the box to check an item. Clicking its name or icon moves focus without changing your checks. Click the first box and Shift-click the last for a range, or drag from empty space.",
            ),
            (
                "键盘选择",
                "Keyboard selection",
                "文件区聚焦时用方向键移动，Shift 扩展选区；输入英文、拼音全拼或首字母定位，原文名称前缀优先。项目说明可输入 xiangmu 或 xm，中英混合名称也可从词段开头输入。连续输入间隔为 1 秒，重复同一单字母循环；切入输入框或切换目录、标签和分栏会重新开始。右键菜单下方提供全选、取消选择和反选。",
                "With the file area focused, use arrows and Shift to extend selection. Type English, full pinyin or initials to locate a name; literal name prefixes take priority. For 项目说明, type xiangmu or xm. Mixed names also match word starts. Continue typing within one second; repeat one letter to cycle. Entering a text field or switching folders, tabs or panes starts a new query. Select all, Deselect all and Invert selection are near the bottom of the context menu.",
            ),
        ],
    },
    Topic {
        symbol: "tab",
        zh: "标签页与窗口",
        en: "Tabs and windows",
        rows: &[
            (
                "新建与恢复",
                "Create and reopen",
                "顶栏 ＋ 单击新建标签，双击新建窗口。关闭标签后可重新打开；新建位置遵循默认首页设置，⌘N 遵循多窗口偏好。",
                "Click + for a tab or double-click it for a window. Reopen closed tabs from the tab menu. New locations follow the default home setting; ⌘N follows the multi-window preference.",
            ),
            (
                "复制标签页",
                "Duplicate a tab",
                "右键标签选择复制标签页，保留当前位置与视图，之后独立导航。",
                "Right-click a tab and choose Duplicate tab to keep its location and view while browsing independently.",
            ),
            (
                "整理标签和窗口",
                "Arrange tabs and windows",
                "拖动标签重排，拖出标签栏拆成窗口，拖到其他窗口合并。标签与窗口菜单也提供移到新窗口、目标窗口和合并入口。",
                "Drag tabs to reorder, detach them into windows, or move them to another window. The tabs and windows menu also offers destination and merge actions.",
            ),
            (
                "垂直标签与分组",
                "Vertical tabs and groups",
                "用顶栏切换按钮或外观 → 标签布局启用垂直标签。右键标签可新建、加入或移出分组；组头可折叠、改名、换色或解散，解散会保留全部标签。",
                "Enable vertical tabs with the top-bar toggle or Appearance → Tab layout. Right-click a tab to create, join or leave a group. Group headers can collapse, rename, recolor or ungroup; ungrouping keeps every tab.",
            ),
            (
                "分组与会话",
                "Groups and sessions",
                "拖动标签可在组间移动，拖动组头移动整组；拆窗、并窗和重新打开已关闭标签会保留分组。Ctrl+Tab 切换标签，所属组自动展开。布局偏好跨重启保存，分组与打开标签属于当前进程。",
                "Drag tabs between groups or drag a header to move the whole group. Detach, merge and reopen retain group membership. Ctrl+Tab switches tabs and reveals their group. Layout preferences persist across restarts; groups and open tabs belong to the current process.",
            ),
            (
                "标签键盘操作",
                "Tab keyboard controls",
                "文件区使用 Ctrl+Tab／Ctrl+Shift+Tab 前后切换标签；搜索框、路径框或设置输入框获得焦点时不切换。编辑分组名称后按 Enter 保存，非法名称会保留编辑框并显示错误；Escape 取消。",
                "Use Ctrl+Tab / Ctrl+Shift+Tab in the workspace to cycle tabs. Search, path and settings text inputs keep their focus. Press Enter to save a group name; invalid names stay in the editor with an error. Escape cancels.",
            ),
        ],
    },
    Topic {
        symbol: "manage_search",
        zh: "导航、搜索与筛选",
        en: "Navigation, search and filters",
        rows: &[
            (
                "路径与历史",
                "Paths and history",
                "双击路径编辑按钮可全选地址，输入路径或关键词，从建议中选常用目录。按 Esc 或点标签栏“+”右侧空白处可放弃编辑。",
                "Double-click Edit path to select the full address. Type a path or keyword and pick a frequent folder. Press Esc or click the blank area to the right of + in the tab bar to cancel.",
            ),
            (
                "快速前往",
                "Quick jump",
                "快速前往可搜索收藏、最近位置和已打开标签，也可输入绝对路径或 ~/ 路径。",
                "Quick jump searches favorites, recent locations and open tabs, and accepts absolute or ~/ paths.",
            ),
            (
                "搜索和分类",
                "Search and categories",
                "工具栏搜索筛选当前目录；侧栏可按类型浏览。开启“显示隐藏文件”后，名称以点开头的文件和文件夹会淡显，选中后恢复正常对比度。",
                "Search filters the current folder. Browse by type in the sidebar. With Show hidden files on, dot-prefixed items appear dimmed until selected.",
            ),
            (
                "两种右键菜单",
                "Two context menus",
                "右键文件显示文件操作；右键空白显示新建、粘贴、刷新等目录操作，保留已有选区。系统右键菜单插件提供 macOS 菜单；安装并启用后，还需在外观 → 右键菜单选择系统菜单。停用插件会回到 Material 菜单。",
                "Right-click a file for file actions or empty space for folder actions, preserving selection. The System context menu plugin provides macOS menus. After installing and enabling it, choose System menu in Appearance → Context menu. Disabling the plugin returns to Material menus.",
            ),
        ],
    },
    Topic {
        symbol: "view_module",
        zh: "视图、排序与缩放",
        en: "Views, sorting and zoom",
        rows: &[
            (
                "列表",
                "List",
                "列表支持 9 种字段，包括最近使用时间。设置中调整显隐和顺序，拖动表头边界调宽，点击列标题切换升降序；没有记录时显示 —。",
                "List supports nine fields, including Last opened. Set visibility and order in settings, drag column edges to resize, and click headers to change sort direction; missing values show —.",
            ),
            (
                "网格与 Miller 分栏",
                "Grid and Columns",
                "网格适合图片与视频缩略图，并支持分组显示；Miller 分栏保持父子目录链，可横向滚动和拖动列宽。",
                "Grid shows image and video thumbnails and supports grouping. Columns keeps the parent-child folder chain with horizontal scrolling and resizable columns.",
            ),
            (
                "缩放",
                "Zoom",
                "在文件区按 + / −，或按住 ⌘／Ctrl 轻滚鼠标，每档调整 10%。三种视图分别保存比例。可在外观设置中关闭滚轮缩放，或将某个视图恢复到 100%。",
                "Press + / − in the file area or hold ⌘/Ctrl and scroll to zoom in 10% steps. Each view remembers its zoom. In Appearance, disable wheel zoom or reset a view to 100%.",
            ),
            (
                "列与工具栏排序",
                "Reorder columns and toolbar",
                "拖动手柄或表头排序。默认显示共享、终端和刷新。插件工作台、标签、隐藏文件和新建标签／窗口在“更多文件操作”里，也可在工具栏设置中展开。",
                "Drag handles or column headers to reorder. Share, Terminal and Refresh are visible by default. Find Plugins, Tags, Hidden files and New tab / window under More file operations, or show them in Toolbar settings.",
            ),
            (
                "排序边界",
                "Sort behavior",
                "时间排序将文件和目录混排。未知大小 — 和缺失日期始终排在最后，不受升降序影响。文件夹大小可在文件行为中启用估算。",
                "Time sorting mixes files and folders. Unknown sizes and missing dates stay last in either direction. Enable folder-size estimation in Files settings.",
            ),
        ],
    },
    Topic {
        symbol: "home",
        zh: "首页、收藏与颜色标签",
        en: "Home, favorites and tags",
        rows: &[
            (
                "首页",
                "Home",
                "首页提供七色标签及所有标签入口、驱动器容量和最近使用。成功打开文件或目录后会更新最近记录。",
                "Home offers seven color tags, All tags, drive capacity and recent items. Successfully opened files and folders update recents.",
            ),
            (
                "收藏和标签",
                "Favorites and tags",
                "在文件菜单加入收藏、分配颜色或自定义标签；侧栏和首页提供对应集合入口。",
                "Use the file menu to add favorites or assign color and custom tags. Open their collections from the sidebar and Home.",
            ),
            (
                "管理最近使用",
                "Manage recents",
                "勾选最近记录后可移除，也可清空记录。灰色文字表示原位置暂时不可用，仍可勾选移除记录；移除记录会保留原文件。默认启动位置可选首页、收藏或自选目录。",
                "Select recent records to remove them, or clear the list. Dimmed text marks an unavailable location; its record can still be selected and removed without deleting the original file. Choose Home, Favorites or a folder as the startup location.",
            ),
        ],
    },
    Topic {
        symbol: "drive_file_move",
        zh: "复制、移动与归档",
        en: "Copying, moving and archives",
        rows: &[
            (
                "新建和重命名",
                "Create and rename",
                "新建文件、文件夹、重命名和压缩都提供可编辑名称。同名或无效名称在输入处提示。制作副本自动同时保留。",
                "New file, New folder, Rename and Compress offer editable names and inline validation. Duplicate keeps both copies automatically.",
            ),
            (
                "复制与剪切粘贴",
                "Copy, cut and paste",
                "复制或剪切后到目标目录粘贴。纯文本（最多 8 MiB）可在本地目录空白处右键“粘贴为文本文件…”。在任务列表查看进度和最近结果，拖动左下角可放大，悬停查看完整文件名。多个任务可全部停止。",
                "Paste copied or cut files in the destination. For plain text (up to 8 MiB), right-click empty space in a local folder and choose Paste as Text File… Open Tasks for progress and recent results. Drag the lower-left corner to resize, hover for a full name or use Stop all for multiple tasks.",
            ),
            (
                "复制到和移动到",
                "Copy to and Move to",
                "目标选择支持最近成功目标、收藏、已打开目录、搜索、手输路径、系统目录选择和新建子目录；检查目标后提交。",
                "Choose recent destinations, favorites or open folders; search, enter a path, use the system picker or create a subfolder, then check and submit the destination.",
            ),
            (
                "同名冲突和拖放",
                "Conflicts and drag and drop",
                "同名时按本次选择同时保留、跳过、替换或取消。应用内拖放使用现有任务；跨窗口默认行为可选复制、移动或询问，Option 强制复制、Shift 强制移动，⌘ 切换意图。",
                "For a name conflict choose Keep both, Skip, Replace or Cancel for that operation. Configure cross-window drops as Copy, Move or Ask; Option forces Copy, Shift forces Move and ⌘ toggles the intent.",
            ),
            (
                "ZIP 压缩与解压",
                "ZIP compression and extraction",
                "选中项目可压缩为 ZIP，压缩包可解压到当前目录；解压支持同时保留、跳过和替换。跨磁盘移动当前会复制并保留源，结果会说明。",
                "Compress selected items to ZIP or extract an archive into the current folder with Keep both, Skip or Replace. Cross-volume moves currently copy and retain the source, as reported in the result.",
            ),
        ],
    },
    Topic {
        symbol: "undo",
        zh: "任务、撤销与删除",
        en: "Tasks, undo and deletion",
        rows: &[
            (
                "进度和结果",
                "Progress and results",
                "通知展示成功、跳过和失败，失败原因以红色放在最后。悬停关闭按钮暂停倒计时，移开继续；结果可定位输出或进入详情。",
                "Notices show successes, skipped items and failures, with failure reasons last in red. Hover the close button to pause dismissal. Results link to outputs or details.",
            ),
            (
                "操作历史与撤销",
                "History and undo",
                "历史保留文件操作结果。⌘Z 撤销最近文件操作，文本框中撤销文字；进行中的任务完成后才能撤销。",
                "History keeps file operation results. ⌘Z undoes the latest file operation, or text edits when a text field is focused. Wait for active tasks to finish first.",
            ),
            (
                "移到废纸篓",
                "Move to Trash",
                "移到废纸篓直接执行；带有效系统恢复回执的操作可撤销。原位置被占用或对象已变化时会说明失败，不覆盖现有文件。",
                "Move to Trash runs directly. Operations with a valid system restore receipt can be undone; occupied paths or changed objects produce an error without overwriting files.",
            ),
            (
                "永久删除与撤销限制",
                "Permanent deletion and undo limits",
                "永久删除默认关闭，启用后每次仍需独立确认，普通 Enter 不触发。替换、永久删除和缺恢复回执的旧记录无法撤销；不会跳过最近操作去撤销更早项目。",
                "Permanent deletion is off by default and always requires a separate confirmation; Enter alone does not delete. Replacement, permanent deletion and old Trash records without receipts cannot be undone. Undo never skips the latest operation.",
            ),
        ],
    },
    Topic {
        symbol: "vertical_split",
        zh: "多窗格布局",
        en: "Pane layouts",
        rows: &[
            (
                "开启和切换",
                "Enable and switch",
                "点工具栏窗格图标旁的下拉箭头，选择 12 种布局之一。⌘4 收起或展开窗格。点击窗格切换焦点，或在文件区按 Tab 前进、Shift + Tab 后退。",
                "Use the arrow next to the pane icon to choose from 12 layouts. Press ⌘4 to collapse or expand. Click a pane or use Tab and Shift-Tab in the file area to cycle forward and back.",
            ),
            (
                "独立浏览",
                "Browse independently",
                "每个窗格独立保留目录、视图、搜索、选区、历史和滚动位置。⌘1、⌘2、⌘3 只切换当前窗格的列表、网格和 Miller 分栏。",
                "Each pane keeps its folder, view, search, selection, history and scroll position. ⌘1, ⌘2 and ⌘3 switch only the active pane to List, Grid or Columns.",
            ),
            (
                "跨窗格传送",
                "Transfer between panes",
                "选中文件后点复制或移动。双栏自动填入另一栏的目录；三、四窗格可按 A–D 标记选择目标。核对路径后再确认。",
                "Select files and choose Copy or Move. With two panes the other folder is preselected. With three or four, choose a destination by its A–D label. Check the path before confirming.",
            ),
        ],
    },
    Topic {
        symbol: "inventory_2",
        zh: "文件暂存区",
        en: "File trays",
        rows: &[
            (
                "分批收集",
                "Collect in batches",
                "点底部“加入暂存区…”，核对名称和来源。首次留空名称会创建“我的暂存区”。之后可选已有暂存区或新建。原件留在原处，可到其他目录继续收集。",
                "Click Add to tray and check the names and source folders. Leave the first name blank to create My tray. Later, choose an existing tray or create another. Originals stay in place as you collect from other folders.",
            ),
            (
                "整理和传送",
                "Organize and transfer",
                "进入目标目录，打开暂存区。点左侧名称查看内容，勾选要传送的区，核对底部路径和数量，再选“复制到此处”或“移动到此处”。清空或删除暂存区不会删除原件。",
                "Open File trays in the destination. Click a name to inspect its contents and check the trays to transfer. Review the path and count, then choose Copy here or Move here. Clearing or deleting a tray keeps the originals.",
            ),
        ],
    },
    Topic {
        symbol: "preview",
        zh: "预览与 macOS 集成",
        en: "Preview and macOS integration",
        rows: &[
            (
                "文件信息面板",
                "File information panel",
                "在工具栏打开详情面板，滚动查看路径、大小、类型和日期。复制按钮会复制完整值。查看单项时，“打开”和“暂存…”在详情之后、“复制到…”上方。",
                "Open the information panel from the toolbar. Scroll for path, size, type and dates. Copy buttons copy full values. For a single item, find Open and Add to tray below the details, above Copy to.",
            ),
            (
                "Quick Look 和打开方式",
                "Quick Look and Open with",
                "按空格、点击预览图片或完整预览打开系统 Quick Look。打开方式菜单选择应用，也可通过系统选择其他应用。",
                "Press Space, click the preview image or choose Full preview for Quick Look. Open with lists applications and lets you choose another app.",
            ),
            (
                "系统操作",
                "System actions",
                "文件菜单可在 Finder 显示、打开系统共享面板、复制文件名或完整路径，并通过扩展动作计算 SHA-256。共享是否送达由系统服务负责。",
                "Use the file menu to reveal in Finder, share through macOS, copy names or full paths, and calculate SHA-256 through an extension action. Delivery is handled by the sharing service.",
            ),
        ],
    },
    Topic {
        symbol: "lan",
        zh: "网络连接与磁盘",
        en: "Network connections and disks",
        rows: &[
            (
                "SMB / NAS",
                "SMB / NAS",
                "在远程访问中输入 smb://server 或 smb://server/share，按 macOS 提示选择共享，挂载后每个共享单独打开。到“已保存的连接”编辑或移除记录。移除记录不会卸载共享或删除文件。",
                "Enter smb://server or smb://server/share in Remote access. Choose shares in macOS to open each in a tab. Edit or remove entries in Saved connections. Removing a connection does not unmount a share or delete files.",
            ),
            (
                "保存与其他协议",
                "Saved connections and other protocols",
                "SMB 保留地址和用户名，密码由系统管理。SFTP、FTP 和 WebDAV 只支持浏览，可先点“测试连接”，再选择“连接并保存”将凭据存入钥匙串。",
                "macOS manages SMB passwords. SFTP, FTP and WebDAV are read-only. Use Test connection before Connect and save to check access without saving credentials to Keychain.",
            ),
            (
                "外置卷与容量",
                "External volumes and capacity",
                "外置磁盘入口只显示系统确认为外置的已挂载卷；存储空间查看全部卷容量。可弹出的卷提供弹出入口，确认前请结束文件操作。",
                "External disks lists mounted volumes identified by macOS as external. Storage shows all volume capacities. Eject is available for eligible volumes; finish file operations before confirming.",
            ),
        ],
    },
    Topic {
        symbol: "terminal",
        zh: "终端与扩展动作",
        en: "Terminal and extension actions",
        rows: &[
            (
                "选择终端",
                "Choose a terminal",
                "单击工具栏的终端图标打开目录。右键或长按可切换终端，悬停看名称，＋ 添加应用。切换不会启动应用。图标不可用时显示通用终端图标，所选应用不变。",
                "Click the terminal icon to open a folder. Right-click or hold to switch, hover for names, or use + to add an app. Switching does not launch the app. A generic icon replaces an unavailable icon without changing the selected terminal.",
            ),
            (
                "启动脚本",
                "Startup scripts",
                "在文件行为 → 终端中先选应用。每个终端单独保存开关、命令、参数和脚本，导入后先审阅再启用。Windows 启动命令仅支持 PowerShell 或 pwsh，其他程序只能打开目录。",
                "Choose an app in Files → Terminal. Each app keeps its own switch, command, arguments and scripts. Review imports before enabling them. On Windows only PowerShell and pwsh run startup commands. Other apps open folders only.",
            ),
            (
                "自定义文件菜单",
                "Custom file actions",
                "扩展动作支持终端、命令、网页、智能操作和哈希等类型，可编辑、启停及导入导出 JSON。导入动作在审阅之前不会执行。",
                "Extensions add terminal, command, URL, Smart Actions and hash actions. Edit, enable or disable them, or import and export JSON. Imported actions require review before execution.",
            ),
        ],
    },
    Topic {
        symbol: "auto_awesome",
        zh: "智能操作与设置回退",
        en: "Smart Actions and settings undo",
        rows: &[
            (
                "文件计划",
                "File plans",
                "选中文件后打开“智能操作”，可在本机按类型归档或批量编号。勾选要执行的变更，点击铅笔修改目标名。仅“用 AI 描述”会将文件名、类型和完整路径发给模型。",
                "Open Smart Actions to sort by type or number files locally. Select changes and use the pencil to edit names. Only Describe with AI sends file names, types and full paths to the model.",
            ),
            (
                "智能查找",
                "Smart Find",
                "在当前列表按名称、类型、修改日期或大小查找。调整条件后，点“整理查找结果”只预览命中的文件。",
                "Search this list by name, type, modification date or size. Refine the filters and choose Organize matches to preview just those files.",
            ),
            (
                "提供商与模型",
                "Providers and models",
                "新建 Ollama 时已填好名称和本机地址 http://localhost:11434，API Key 可留空。刷新模型后，只有一个模型时会自动选中；有多个时自行选择。也可配置 OpenAI、Claude 或 Magpie 网关。",
                "New Ollama connections include a name and http://localhost:11434. The API key is optional. Refresh models to select the only model automatically or choose from several. OpenAI, Claude and the Magpie gateway are also available.",
            ),
            (
                "软件操作",
                "App actions",
                "不用模型也能切换双栏、显示隐藏文件或打开插件管理。可先输入“改成深色”等要求，配置并选用模型后再发送。确认前先比较新旧值。",
                "Switch panes, show hidden files or open plugin management without a model. Draft a request such as “Switch to dark mode”, then configure and select a model to send it. Compare the old and new values before confirming.",
            ),
            (
                "记录与撤回",
                "Records and undo",
                "设置记录可查看变更、导出变更前配置或撤回。只恢复该次涉及字段，保留其他偏好；字段又被修改时报告冲突。记录与备份保留在当前 profile。",
                "Settings records let you inspect changes, export the prior configuration or undo a change. Only affected fields are restored; later edits to those fields cause a conflict. Records and backups remain in this profile.",
            ),
        ],
    },
    Topic {
        symbol: "wallpaper",
        zh: "壁纸、玻璃与配色",
        en: "Wallpaper, glass and colors",
        rows: &[
            (
                "切换文件图标",
                "Change file icons",
                "在设置 → 外观 → 图标中选择。默认图标始终可用；在插件页安装并启用“轻彩”后，会增加“图标－轻彩”选项。禁用或卸载正在使用的图标插件会恢复默认图标；照片缩略图和颜色标签继续显示。",
                "Choose icons in Settings → Appearance → Icons. Default icons are always available. Installing and enabling Soft color adds the Icons – Soft color option. Disabling or uninstalling the active plugin restores default icons; photo thumbnails and color tags remain visible.",
            ),
            (
                "先分清清晰度和可见度",
                "Sharpness and visibility",
                "壁纸在最底层，玻璃改变折射观感，主题底色和文字图标依次在上方。模糊为 0 时，壁纸保持清晰，不叠加默认主题底色；调高模糊后，图片逐渐柔化，主题底色也逐渐显现。",
                "Wallpaper sits underneath glass, theme tint, text and icons. At zero blur, the wallpaper stays clear with no default theme tint. Increasing blur softens the image and gradually introduces the theme background color.",
            ),
            (
                "从清晰壁纸开始调节",
                "Start with a sharp wallpaper",
                "在外观的壁纸与背景中选择图片，打开启用壁纸，先将壁纸模糊调到 0。关闭启用壁纸会保留图片与模糊设置，再打开即可恢复；移除壁纸才会清空图片。需要折射时，在插件页安装并启用壁纸折射，再到外观开启 Liquid Glass、选择壁纸折射，最后调整折射范围和表面不透明度。原生玻璃使用系统窗口背景，独立于壁纸开关。",
                "Choose an image in Appearance → Wallpaper & background, turn on Enable wallpaper and start with Blur at 0. Turning wallpaper off keeps the image and blur settings; turn it on to restore them. Remove wallpaper clears the image. For refraction, install and enable Wallpaper refraction in Plugins, then enable Liquid Glass in Appearance, choose Wallpaper refraction and adjust range and surface opacity. Native glass uses the system window background and works independently of the wallpaper switch.",
            ),
            (
                "让文件区透出壁纸",
                "Reveal wallpaper behind files",
                "选择壁纸后，普通文件区直接显示同一张壁纸。壁纸折射模式的表面不透明度是玻璃底色的上限，实际强度随模糊度增加：模糊 0 时无默认底色，模糊 50% 且上限 100% 时加 50% 面板底色，上限调到 50% 时则加 25%。单独设置的面板颜色使用自己的不透明度，清除后恢复默认规则。",
                "The ordinary file area shows the same wallpaper. With wallpaper refraction, surface opacity caps glass tint, while blur controls its strength: zero blur adds no default tint; 50% blur with a 100% cap adds 50% panel tint, or 25% with a 50% cap. An explicit Panel background keeps its own opacity; clear it to restore the defaults.",
            ),
            (
                "颜色设置的先后关系",
                "Color setting order",
                "点击主题会应用整套配色并清除旧的细节颜色；之后修改的细节颜色继续优先。背景颜色一旦单独设置，就使用该颜色自己的不透明度，不再跟随表面不透明度。六位颜色完全不透明；八位颜色最后两位表示透明度，00 全透明、80 约一半、FF 不透明。",
                "Selecting a theme applies its full palette and clears previous detail overrides. Later detail edits take precedence. An explicit background uses its own opacity instead of the surface slider. Six-digit colors are opaque; the last two digits of an eight-digit color are alpha: 00 transparent, 80 about half, FF opaque.",
            ),
            (
                "当前效果的限制",
                "Current rendering limits",
                "根背景的壁纸强度从模糊 0 时的 100% 渐变到模糊 100% 时的 18%，其余由主题底色补足；玻璃底色另受表面不透明度限制。图片缓存最长边为 2048 像素，折射按 1 倍尺寸绘制，大窗口和高分辨率屏幕仍会损失细节。自动增强文字对比度可能增加底色；系统减少透明度或高对比度会改用实体材质。",
                "Root wallpaper strength decreases from 100% at zero blur to 18% at maximum blur, with theme color filling the rest. Glass tint is also limited by surface opacity. The cache has a 2048-pixel maximum edge and refraction renders at 1×, so large or high-resolution displays can still lose detail. Automatic text contrast may add tint; Reduce Transparency or High Contrast uses solid surfaces.",
            ),
        ],
    },
    Topic {
        symbol: "settings",
        zh: "外观、备份与权限",
        en: "Appearance, backups and permissions",
        rows: &[
            (
                "按需启用插件",
                "Enable plugins as needed",
                "在设置 → 插件 → 官方提供中选择需要的功能。安装代码插件前请核对权限。随包皮肤可直接使用，自己导入的皮肤在“我的插件”中管理。",
                "Choose features in Settings → Plugins → Official. Review permissions before installing code plugins. Bundled skins are ready to use. Manage imported skins in My plugins.",
            ),
            (
                "切换皮肤与保存外观",
                "Switch skins and save a look",
                "新配置默认使用原版。点设置 → 外观 → 界面皮肤中的预览即可切换。选好图标、配色和窗口材质后，在“外观方案”中命名并保存。应用方案不会改变当前目录或快捷键。",
                "New profiles use the original layout. Choose a preview in Settings → Appearance → Skins. After choosing icons, colors and window material, name and save the combination in Appearance presets. Applying it keeps your folders and shortcuts.",
            ),
            (
                "查找设置",
                "Find settings",
                "展开分类查看子项，或搜“字号”“滚轮缩放”等词直接跳转。“常用”初次不显示。重复访问的分类会在下次打开设置时出现，最多显示 4 个。",
                "Expand a category or search for a control such as font size or wheel zoom. Frequent starts hidden. Revisit categories and up to four will appear the next time you open Settings.",
            ),
            (
                "个性化",
                "Personalization",
                "外观设置提供浅深模式、主题配色、材质、背景、字体、字号、字重和视图密度；界面支持中英文及导入语言包，动效遵循系统减少动态效果设置。",
                "Appearance includes light and dark modes, palettes, materials, backgrounds, fonts, size, weight and view density. Use Chinese, English or an imported language pack; motion respects Reduce Motion.",
            ),
            (
                "设置备份",
                "Settings backup",
                "在文件行为中导入或导出设置；还原初始设置位于系统 → 权限与诊断。导出的 JSON 包含快捷键和终端配置，不包含密钥、暂存区或壁纸图片。",
                "Import or export settings in Files. Restore initial settings is under System → Privacy & diagnostics. Exported JSON includes shortcuts and terminal settings, but excludes secrets, trays and wallpaper image files.",
            ),
            (
                "权限和诊断",
                "Permissions and diagnostics",
                "按 macOS 提示授权，在“权限与诊断”重新检查。开启“显示性能诊断”后，状态栏显示目录条目、任务和窗口数。这里也能复制诊断信息、查看最近一次崩溃和打开日志或配置目录。",
                "Grant access in macOS and recheck it in Privacy and diagnostics. Turn on performance diagnostics to see entry, task and window counts in the status bar. You can also copy diagnostics, review the latest crash and open the log or settings folder.",
            ),
            (
                "关于和更新",
                "About and updates",
                "在“关于与更新”查看版本或前往 GitHub 反馈问题。macOS 可在应用内检查更新；Windows 请退出后解压新版完整目录。反馈时附上版本和复现步骤，隐去私人路径和凭据。",
                "Open About for the version and GitHub feedback. Check for updates in the app on macOS. On Windows, quit and extract the complete new ZIP. Include the version and steps when reporting issues, not private paths or credentials.",
            ),
        ],
    },
];
