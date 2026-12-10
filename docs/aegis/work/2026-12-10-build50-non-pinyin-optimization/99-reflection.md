# build 51／52 非拼音优化 - Reflection

## 范围与架构对齐

沿原 48 项清单完成本机可执行的非拼音优化。恢复当前交接时优先读取最新 checkpoint、原始日志和报告，避免把旧摘要当作当前状态，也不重复已经有效的测试。拼音增强没有推进，独立 WIP 保留。

Settings revision／验证／CAS、列表列和 ToolbarLayout 仍是原持久化 owner。侧栏从既有搜索目录投影为组，不新增第二份索引；窗口导航临时状态收归当前 `SettingsSearch`，不污染导出或互相干扰。Dock 复用原动作，平台 Win32 最大化／还原留在 Windows owner。现有设置定制 ADR 选择 amend，`DESIGN.md`、README 和指南同步当前合同，不另建重复 ADR。

## 修复与退役

退役页面挂载期独占的滚动／展开状态、侧栏逐字段长列表、密度按钮组、重复初始设置执行入口、图标内部 80 px 上限和 Windows 仅最大化路径。保留具体字段搜索、原密度字符串、快捷键、箭头排序、原确认／任务保护和旧显式多窗口偏好。没有新增数据库迁移或依赖。

测试探针分别修复虚拟列表 AX value 查找和 AppKit 重入；旧失败报告保持可追溯，不替代最新通过报告。历史编译缓存只移入回收站，运行包与 profile 保留；在线 SQLite 备份避免 WAL 原样复制造成不一致。

## 复杂度与剩余条件

主要增长集中于原生菜单共享动作和窗口导航合同，新 reorder／navigation／window_controls 模块各有明确 owner。多个既有大文件仍超过 800 行，属于现有边界的维护信号；本轮不进行无关的大文件重构，不新设 fallback 状态源。

复杂度读回：core settings 1071 行（净 0），app 1538 行（净 +5），UI runner 945 行（净 +13），tab_windows 1041 行（净 0）；没有文件新越过 800 行。新维护逻辑留在原 owner，导航和 Windows 控件各独立模块；原生菜单有跨窗口与无窗分支，但没有第二套持久状态。建议关注既有大文件增长，不为本轮交付增加无关重构。

原截图入口通过恢复原始消息附件准确定位；正常 profile 文件列表、真实 Dock 右键入口均取得后续实图，最初锁屏不是永久阻塞。build 52 进一步使用现成 cargo-xwin／缓存 SDK 关闭 Windows 目标检查，发现并修复 Source.mode、访达服务平台调用及 test 宏导入缺口；此前“缺 SDK”的判断只反映直接 Cargo 路线，不能替代检查现成工具。修复留在 Windows Source 与 settings 原 owner，未用 UI stub 或 recursion_limit 绕过错误。

新增生产 Source 仅补齐归档已有字段，并从已锚定的句柄取得可移植模式；Windows ACL 不被冒充。section_available 统一已有平台条件，删除搜索中重复条件；显式测试导入移除 Windows GPUI 宏递归。没有新增持久状态、公开协议或依赖。新增 Windows 测试只有目标编译证据，macOS 归档／GPUI 实际执行分别 24／297，通过数不混淆。

每次构建结束及时移出过期检查缓存和旧包，最终 target 132 MiB／dist 185 MiB。切换前刷新在线 profile 快照，旧进程正常退出；对切换间新出现的旧包进程读回实际执行文件后也正常退出，只保留 build 52。Developer ID／公证／TCC 和公共更新仍待实际发行身份，Windows 原生 App 不运行。原有有效证据保持，不用本轮通过数冒充正式发行或全部历史迁移完成。

Method Pack 记录组织证据和继续条件，不授予额外执行或发行权限。
