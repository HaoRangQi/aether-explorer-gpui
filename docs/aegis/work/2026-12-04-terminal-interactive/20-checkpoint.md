# 终端启动与交互会话修复 - Checkpoint

- Task ID: 2026-12-04-terminal-interactive
- Current todo: 已完成，交付记录归档
- Active slice: build 18 已验收，交付提交 e5098e6 已推送至 design/ui-demo-review-20261202
- Blocked on: none
- Next step: 按用户后续反馈继续；本切片的默认包实看与 Git 交付均已完成

8 组 73 项原生、平台 33 项与 GPUI 117 项、Clippy、fmt、默认构建及签名通过。build 18 打包时 schema 4／revision 110 完整设置保持。2026-12-04 解锁后，已核对同一 PID 7729／窗口 139169 并实看加载完成首页，原锁屏依赖关闭。证据见 [UI 验收](../../../evidence/ui-feedback.md)及 [build 18 包记录](../../../evidence/ui-build18-package.json)。

后续 build 19 由 `2026-12-04-review-fixes` 承接。真实外置盘插拔／弹出和系统拖放等缺口仍见 STATUS，不在本切片中追认为通过。

## 历史检查点（build 16–18 实施与提交前）

- Task ID: 2026-12-04-terminal-interactive
- Current todo: 终端入口和交互会话回归
- Active slice: 根因已定位，Otty原生CLI已验证，补RED与修复
- Blocked on: none
- Next step: 测试Otty路径识别、无确认UI和交互shell生命周期，实施并进行真实终端验收

## Checkpoint Update

- Current todo: 最终回归与build16交付
- Active slice: 补粘贴灰态截图、终端最终原生与统一检查
- Completed todos:
- 终端平台31项与GPUI113项、状态18项通过
- 真实Otty/System Terminal显示脚本并保留提示符，修复IPC等待与ZDOTDIR历史路径
- UI追加9项、名称历史13项、AI设置5项原生通过
- Evidence refs:
- docs/evidence/ui-feedback.md
- Blocked on: none
- Next step: 归档有效报告，默认features打包并保留最新profile，中文提交推送

## DriftCheckDraft

- Scope status: 按追加纳入预览侧栏和隐藏文件按钮选中胶囊，生产改动仅沿用List/双栏Tonal与Standard状态。
- Compatibility status: Settings/Tasks/History owner不变；Finder仅研究，终端不操作已有pane。
- Retirement status: 已移除非交互启动、日常终端确认、Trash重复确认、旧菜单固定序号测试；保留显式扩展确认和导入审阅。
- New risk signals:
- none
- Advisory decision: needs-verification

## Checkpoint Update

- Current todo: 追加模型、国际化、单段波浪、粘贴冲突与撤销验收
- Active slice: 新增真实粘贴与Cmd+Z回归，准备修正共享传送流程
- Completed todos:
- 新增国际化与模型代码已通过GPUI116项单测和AI9项；尚待原生验收
- Evidence refs:
- docs/aegis/plans/2026-12-04-terminal-interactive.md
- Blocked on: none
- Next step: 实现冲突选择和撤销，原生验证全部追加后交付build17并提交推送

## Checkpoint Update

- Current todo: 最终文档检查与提交推送
- Active slice: build17已签名启动并实看首页，归档106项原生报告及最终证据
- Completed todos:
- 粘贴与撤销9项及跨窗6项通过，快捷传送3组21项通过
- 名称历史13项、追加UI10项、AI设置5项和布局19项通过
- 模型4项、Magpie1项、本地化1项和波浪2项有效证据已归档
- 工作区测试、末次GPUI116项、Clippy、默认构建通过；build17原profile首页启动
- Evidence refs:
- docs/evidence/ui-feedback.md
- docs/evidence/ui-build17-package.json
- Blocked on: none
- Next step: 定向stage本任务文件，正式docs与Aegis检查，中文提交推送并读回远程HEAD

## Checkpoint Update

- Current todo: build18追加反馈原生回归与交付
- Active slice: 已实现记录排版/高亮、真实外置卷入口；核验受影响原生场景
- Completed todos:
- 平台33项与GPUI117项通过，AI初轮5项通过；外置入口RED2确认旧代码打开/Volumes
- Evidence refs:
- docs/evidence/ui-feedback.md
- Blocked on: none
- Next step: 完成storage测试查询诊断及7组原生、实看截图、默认打包、文档与提交推送

## Checkpoint Update

- Current todo: build18打包和交付
- Active slice: 完整追加UI13项与菜单专项2项通过，正在主题菜单回归；默认构建完成
- Completed todos:
- AI6项、Home9项、外置4项、终端5项、名称历史13项、标准15项通过；已实看Home和外置浅深宽窄及Grid/Miller菜单
- Evidence refs:
- docs/evidence/ui-feedback.md
- Blocked on: none
- Next step: 主题场景结束后打包并保留最新profile，实看新默认包，归档有效报告和文档后定向提交推送

## DriftCheckDraft

- Scope status: 按追加要求修复外置卷、菜单命中、AI记录与首页；仍属已授权build18交付
- Compatibility status: Store、卷列表、任务与历史owner保持；未改schema或已存AI记录
- Retirement status: 移除外置入口直接浏览/Volumes和从选区猜测菜单；保留storage容量查询及可弹出性原合同
- New risk signals:
- macOS锁屏/屏幕休眠阻止默认包最终加载画面检查，已请求用户解锁；隔离原生候选73项通过
- Advisory decision: needs-verification

## Checkpoint Update

- Current todo: 保存已验收代码和等待默认窗口最终实看
- Active slice: build18默认包已启动，报告与文档归档；系统锁屏阻止最终加载画面检查
- Completed todos:
- 8组73项原生、平台33与GPUI117项、Clippy/fmt/default构建和包签名通过；同schema4/revision110完整设置保持
- Evidence refs:
- docs/evidence/ui-build18-package.json
- docs/evidence/ui-feedback.md
- Blocked on: none
- Next step: 定向stage并检查docs和Aegis，提交推送；用户解锁后核对PID7729窗口139169加载完成画面并更新记录
