# 打开方式悬停、应用图标与菜单留白

## Plan Basis
用户四处追加：悬停展开打开方式；子菜单及管理弹窗显示App图标；复制文件路径放在复制文件名附近；缩短快捷键到滚动条的右侧间隙。既有`DESIGN.md`与打开方式ADR约束默认独立首组、单文件本地边界、双菜单来源、键盘和系统菜单。

TDD Route: strict行为、light视觉。ArchitectureReviewRequired: yes（共享菜单及平台图像边界）；本轮内联执行，保留现有未提交工作。

## Files / Compatibility
- `vendor/gpui-kit-material/src/components/menu.rs`：MenuPopup拥有父项悬停展开/兄弟项收起及焦点；收紧滚动轨道预留。应用层仍拥有应用目录与来源状态。
- `views/contextmenu{,/open_with}.rs`、`views/{files,operations,file_actions}.rs`：接收既有级联通知，复用应用列表加载；复制路径移动而不重复创建动作。
- `aether-platform-macos/src/{workspace,thumbnails,menu}.rs`、`views/appearance.rs`：NSWorkspace获得真实图标，复用有界PNG编码；原生菜单读取同一应用路径；GPUI仅缓存PNG图像，不传递AppKit对象。
- `ui_test/runner/open_with.rs`：鼠标悬停、跨越间隙、兄弟项收起、两个入口、图标、弹窗与剪贴板；旧点击/键盘/分组和启动测试保留。

## Root cause / Pressure test
现有Material菜单仅以click/Enter/Right激活子菜单；共享popup没有父行hover通知。应用项直接使用`apps`符号，弹窗无图标槽。复制路径已有动作但被拆在后组。滚动内容固定20dp右预留叠加项内边距。
PatchShape: 共享组件事件通路及平台图像生产者修复。CanonicalOwner: MenuPopup、workspace、VisualAssets及既有FileAction目录。无新增浮窗状态机或启动后备路径。
Pre-edit complexity: menu.rs/file_actions.rs较大，保持现有边界与短局部修改；已有open_with owner承接列表共享加载，避免在通用Explorer根文件添加业务逻辑。

## Tasks
1. 扩展open-with原生场景，输入真实MouseMove，无点击断言打开；新增菜单动作相邻和不重复单测。构建all-features，运行并保存RED。
2. MenuPopup将父行hover转成on_submenu_change，应用在true时加载列表；兄弟行hover关闭并恢复焦点。保留离开父行进入级联的通道与disabled边界。重跑原生场景。
3. workspace在主线程提取64px真实图标，VisualAssets按应用路径缓存，同一视图helper用于20dp菜单和32dp弹窗。原生NSMenu同步显示图标。真实App像素和渲染位置测试、截图检查。
4. 复制路径移到复制名下方，保持⌘⇧C；20dp预留改为8dp并匹配滚动条轨道。验证菜单边距、长路径省略和剪贴板绝对路径。
5. 工作区测试、Clippy、fmt与针对性原生回归；正常feature构建、备份现有bundle/配置、打包build5并启动。检查签名、进程及设置保留，更新既有ADR和DESIGN。

## Risks / Retirement
悬停动作不能调用普通文件操作；关闭另一来源不得撤销当前级联；图标失败仅保留既有通用图标，不能阻断打开。该既有占位只用于OS不能读取图标。新目录加载替换两处重复枚举；不再保留仅点击可展开的专用路径，不引入新依赖、设置或数据迁移。

## Execution Result
所有任务完成。悬停/图标/动作相邻均先复现RED，额外快速指针RED修复旧帧过滤。184项测试、47项原生检查、Clippy、fmt和限定diff通过；浅深/窄窗截图已检查。正式正常build5已启动，revision90全部设置保留；ZIP及解压签名均验证。证据：`docs/evidence/open-with-menu-verification.json`与`open-with-menu-product-delivery.json`。当前窗口未做AX读取，视觉与交互使用隔离原生环境。
