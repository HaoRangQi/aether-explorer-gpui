# build 51／52 非拼音优化 - Evidence

## build 52 的新增有效证据

- [build52-checks.json](../../../evidence/plugin-platform/build52-checks.json)：现成 cargo-xwin／SDK 的 MSVC core／平台／共享 UI／helper all-targets check 和 Clippy；macOS GPUI 297 项、归档 24 项、workspace Clippy／fmt。目标编译 RED 揭示 Source.mode、macOS-only Finder Services 调用、三灯 test 宏导入 3 项缺口，修复在原 owner，Unix 归档权限不变，无新依赖／迁移。
- [build52-delivery.json](../../../evidence/plugin-platform/build52-delivery.json)：正常 release、ad-hoc 深度签名、ZIP、原 profile 窗口和完整恢复集。进程 95111／窗口 164559 实图显示 Downloads 62 项；revision 274／SQLite ok。旧两份 build 51 进程正常退出，不保留从回收站运行的旧包。
- Windows 检查完成即移入回收站，正常包完成后将过期 release／debug／plugin-guests 移出，target 132 MiB、dist 185 MiB。回收站不清空，用户数据／服务保留。更新及恢复步骤保存在本轮完整备份中。
- build 51 的 12 场景／61 marker 和完整 workspace 877／0／25 仍用于未改行为，不重复跑、不冒充新执行。

## 当前有效证据

- [检查汇总](../../../evidence/plugin-platform/build51-checks.json)：完整 workspace 877 passed／0 failed／25 ignored；workspace 与 visual-test／ui-profiler Clippy、fmt 通过；Python 37 项中 28 通过、9 条件跳过；四语言各 1328 键。
- 12 个真实 GPUI 隔离窗口场景、61 个 marker，机器报告与代表截图已归档。设置位置、组级导航／拖动、精确搜索、指南、快捷键恢复、维护、语言更新、媒体网格与原生动作都保留各自边界。
- [正常 release 包](../../../evidence/plugin-platform/build51-macos-package.json)：build 51／0.1.0／arm64，ad-hoc 深度签名和 ZIP 校验通过；包内语言插件为 1.0.1。
- [正常 profile 启动](../../../evidence/plugin-platform/build51-user-startup.json)：进程 70394、窗口 163771 可读回，Settings revision 270、SQLite quick_check ok，首次引导、服务和用户记录保留。
- [产物清理](../../../evidence/plugin-platform/build51-artifact-cleanup.json)：target 7.87 GiB → 132 MiB，过期缓存移入回收站，不永久删除，不把空间移位解释为物理回收。
- [完整备份](../../../evidence/plugin-platform/build51-backup.json)：应用／ZIP、build 50 回退包、在线 profile 快照、资源／插件、Finder 服务与源码 bundle；最终提交及远端以该记录为准。
- [原 48 项逐项验收](80-item-acceptance.md)保留全部原要求和没有通过的外部条件。

## 失败与修复的准确边界

`grid-media` 的旧报告缺少虚拟列表 AX value，修复探针后最新报告 7 个 marker、exit 0。原生菜单旧场景在 GPUI App 借用内调用 AppKit `menu.update` 触发重入；调用移出借用后，最新 `native-menu-actions` 5 个 marker、exit 0。生产菜单仍按动作可用性控制永久删除，并复用原确认链。

最初外部 AX 和 Dock 指针被 macOS `screen_locked` 拒绝；后续窗口截图已显示 Downloads 的 62 项文件，AX 可读，正常 profile 文件浏览完成。后续真实右键 Dock 图标已显示新建窗口、新建标签、前往和设置，见 [实际入口记录](../../../evidence/plugin-platform/build51-native-dock-pointer.json)。对应动作及无窗重开由最终原生场景 5 项证明；指针选择遇到 capture-expired 的拒绝不计为执行。正常 profile 与桌面实图私存备份，避免把用户文件名或其他活动入库。

原 prompt 2586 的 Image #6／#7 已从原始消息附件找回并查看：旧终端参数／自定义命令和逐行启动脚本，界面与双语 README 的执行顺序、总开关和新入口说明匹配，原待定位项关闭。

build 51 当时止于 aws-lc-sys 缺 `windows.h` 的目标检查，已由 build 52 现成 cargo-xwin／SDK 路线关闭；Windows 原生执行仍未运行。Developer ID、公证、授权连续性和公共更新为正式发行依赖。

全工作区 Aegis checker 会扫描未跟踪的暂停 WIP，因它不在本次索引而报告 4 个未索引 Markdown。对精确 Git 索引中的文档集运行同一 checker 已通过；没有为让门禁变绿而改动或提交暂停工作。正式文档链接／证据清单／Aegis 索引门禁在最终暂存树通过。

## EvidenceBundleDraft

- Artifact key: build51-native-and-regression
- Type: tests
- Source: docs/evidence/plugin-platform/build51-checks.json
- Summary: 完整workspace877/0/25、Clippy/fmt和12隔离窗口场景61marker；已读取原始日志及最新报告
- Verifier: yh-2

## EvidenceBundleDraft

- Artifact key: build51-package-and-profile
- Type: delivery
- Source: docs/evidence/plugin-platform/build51-macos-package.json
- Summary: 正常release arm64 build51，ad-hoc深度签名/ZIP通过，原profile窗口已打开；真实输入受screen_locked阻塞
- Verifier: yh-2

## EvidenceBundleDraft

- Artifact key: build51-remote-and-dock
- Type: delivery
- Source: docs/evidence/plugin-platform/build51-backup.json
- Summary: 30522ea已推送且远端一致；bundle完整历史与回退/当前包/SQLite通过；原6/7图已恢复，真实Dock右键菜单已观察
- Verifier: yh-2

## EvidenceBundleDraft

- Artifact key: build52-local-source-and-delivery
- Type: delivery
- Source: docs/evidence/plugin-platform/build52-delivery.json
- Summary: 现成xwin关闭MSVC目标check/Clippy；3项owner修复、GPUI297/归档24、正常build52、profile274及最新产物/完整备份验证通过
- Verifier: yh-2
