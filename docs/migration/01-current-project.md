# 01 · 当前项目地图与复用边界

## 1. 基线口径

读取基线为 `f59b1b5b836b52f37a72159c68c31f4481e65c93`。当前应用是 Tauri v2 + React19 + TypeScript + Rust，版本字段为0.5.0-adhoc.1，macOS本地优先、Finder增强工作台。所有规模为物理行统计，不代表复杂度或可复用百分比。

| 范围 | 文件数 | 物理行数 | 说明 |
|---|---:|---:|---|
| src下TS/TSX/CSS | 127 | 35,540 | 包含测试 |
| src下非测试 | 96 | 28,016 | 不能当成仅UI，含AI、历史、设置和数据编排 |
| src下测试 | 31 | 7,524 | 适合提取行为用例到新Rust/GPUI测试 |
| src-tauri/src下Rust | 14 | 9,687 | 含lib_tests.rs 1,395行及内嵌测试 |
| 注册的Tauri commands | 78 | — | 全量迁移去向见commands.csv |

这些数字用于划定阅读范围。执行前如原项目发生变化，S01重新记录当前commit与差异，不能继续套用旧行号。

## 2. 读代码的顺序

| 批次 | 读取对象 | 读完应能解释什么 |
|---|---|---|
| A · 产品 | README、FEATURES、TODO、BUG，源码对应入口 | 正常能力、部分完成、明确不做之间的区别 |
| B · 结构 | package.json、src-tauri/Cargo.toml、lib.rs、models.rs、error.rs | 78命令、Tauri插件、共享数据和错误边界 |
| C · 浏览 | ExplorerView、ex explorer hooks、三视图、filesystem API | Location如何取数据、排序/选择/列分支怎么产生 |
| D · 写操作 | commands/fs.rs、transfer.rs、useExplorerFileOperations、useExplorerTransferWorkflow | 冲突/取消/EXDEV/副本/任务结果的真实语义 |
| E · 长期状态 | App、settings、operation-history、operation-history-undo、ai-ops-log | 谁在写Store/localStorage，历史与undo来自哪里 |
| F · 外部能力 | remote.rs、ai-service、AIRenamePanel、terminal.rs、native_menu | 网络/secret/计划执行/原生操作的边界 |
| G · 分发 | tauri.conf、Info/Entitlements、scripts、workflows、codex06/12/14 | 当前窗口、身份、权限、发布与诊断如何组成产品 |

`inventories/sources.csv` 是完整文件索引，不能用它代替阅读当前卡的实际源函数和测试。旧代码没有单独的成熟“core crate”可直接链接；很多纯函数嵌在commands中，需要按职责复制、去掉Tauri参数、补公开接口。

## 3. 可以复用、必须移植、可以淘汰

| 领域 | 原owner | 新项目处理 |
|---|---|---|
| 目录读取、基本metadata、分类 | commands/fs.rs::list_directory_entries等 | 复用逻辑，结果改原始数值/时间、PathBuf和分批事件 |
| 复制/移动/冲突/取消 | commands/transfer.rs | 复用正确语义和回归fixture；任务注册从Tauri State移到共享服务 |
| ZIP、新建、hash、文本 | commands/fs.rs | 按C卡修复具体缺陷后移入领域模块 |
| SFTP/FTP/WebDAV | remote.rs | 复用协议层思路、超时/缓存；拆连接配置、secret与session owner |
| 磁盘、卷、open-with、Quick Look | commands/disk.rs、fs.rs | 移入macOS平台实现，去Tauri wrapper |
| 原生窗口/玻璃/menus | commands/window.rs、native_menu.rs | 根据GPUI窗口重写集成，不能沿用WebviewWindow |
| AI provider HTTP与模型列表 | src/lib/ai-service.ts | 移植为Rust，保留provider差异，换secret引用 |
| AI执行与历史 | AIRenamePanel、history/undo libs | 移到core执行器，UI只预览/确认/显示实际效果 |
| settings/collections | App、settings.ts | 新schema入SQLite，显式只读导入旧数据 |
| UI/选择/导航/i18n | React组件、hooks、纯helper | 重写为GPUI状态与视图；复用测试场景、文案、图标资产许可 |
| Tauri IPC/asset URLs/capabilities/CSP | api/filesystem、tauri-runtime、配置 | 新项目不搬；相应平台行为与数据边界重新建立 |
| localStorage跨窗口广播/拖拽补偿 | TopBar、拖拽hook | 同进程实体和DragCoordinator替代，不复制WebKit workaround |
| Vite/Tailwind/Motion/React | 前端构建与样式 | 不进入新项目运行时，Material/GPUI实现对应视觉 |

## 4. 已核对的性能现状

- `useExplorerState.ts:62,202`：80项起启用普通列表虚拟化，分组时关闭；`FileListView.tsx:126,130`分别为slice和全量map。
- `GridView.tsx:65`：全量渲染全部文件；`FileItemRenderer.tsx:314,323`使用video/img加载媒体URL。
- `filesystem.ts:76`：图片/视频缩略图URL直接来源于原文件；`asset-url-cache`缓存的是URL字符串，不等于缩略图像素/纹理缓存。
- `commands/fs.rs:736,788,821`：目录读取已移后台，取消检查在枚举中，child_count不再逐目录扫描，仍整批Vec返回。
- `useExplorerDirectoryData.ts:684`与`commands/fs.rs:1997`：活动目录每2.5秒计算签名，签名会枚举、取metadata并排序。
- `App.tsx:1020`：多标签组件都保留mount，但通过isActive控制部分行为，不能说后台标签仍毫无限制地执行所有监听。
- `useExplorerState.ts:145`附近已有150ms搜索debounce与选择lookup；应用图标有80ms批量刷新和缓存限额，不能将旧计划里的“没有批处理”当现状。

这些是源码观察；本轮没有启动应用测量延迟、FPS或内存。

## 5. 文档中的已知漂移

| 原描述 | 当前证据 | 新项目如何处理 |
|---|---|---|
| PERF_PLAN说列表虚拟化关闭、读取同步 | 当前实现已修 | 只把剩余瓶颈写入性能任务 |
| FEATURES说目录read_dir“递归读取” | 普通浏览是当前层枚举 | 扫描范围精确定义，大小统计才递归 |
| FEATURES“制作macOS alias” | duplicate_as_alias实际复制 | 新UI称制作副本，真正Finder alias不纳入首版 |
| README说PDF预览，源码iframe | CSP frame-src none与实际渲染尚需验收 | 新项目原生PDFKit，写运行验收而非继承成功标记 |
| TODO说若干巨型文件尚未拆 | 当前已经有commands和ex/settings hooks | 依当前owner地图迁移，不照旧计划再拆一次 |
| 旧codex说14色 | ThemeColorToken现在15项含colorAppBg | 完整保留15色并映射M3角色 |
| SMOKE/PERF中某些默认blur0 | settings.ts当前默认32 | 新默认0是有意改变，保留可选材质配置 |
| TODO暂不要求稳定签名 | README/当前release evidence要求稳定身份 | 新app开发包与正式包分开验收，不把ad-hoc当FDA稳定证明 |

## 6. 保持语义的关键点

删除只去废纸篓；跨设备移动降级复制保留源；符号链接复制链接本身；同目录移动计skip；keepBoth用真实生成的目标名；远程连接只读；标签是本地应用标签而非Finder xattr；iCloud与网络卷主要是路径入口；默认单窗口模式下Cmd+N的行为按现有设置解释，不能一律新窗口。

目录权限被拒绝不应成为全局“应用不可用”；错误与受影响路径同屏显示，其他目录可以继续使用。FDA新应用需要自己的授权，不继承旧bundle身份。自定义终端扩展是用户功能，需要约束模板与信任，而不是因为能执行命令就删除该能力。

## 7. 已有测试怎样使用

旧测试用来发现契约、提取fixture和期望，不直接当新项目的通过证据。纯导航/选择/路径规则移成Rust单元测试；前端hook/DOM测试改为reducer+GPUI交互；权限、拖拽、原生view、签名在实际macOS验收。详情见 `inventories/tests.csv` 与[07](07-verification.md)。

旧Rust `lib_tests.rs` 的多个测试依赖crate私有函数，复制到新工程后按新的模块边界改为public契约测试或模块内测试；不能为让旧测试访问内部实现，把整个core都设为public。
