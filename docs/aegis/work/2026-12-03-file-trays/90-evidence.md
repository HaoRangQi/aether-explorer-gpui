# 多个文件暂存区验收

2026-12-03，`feat/remaining-delivery-20261203`，基线 `0a4e039`。本记录只关闭多个文件暂存区，不代表性能、系统分享或整体迁移完成。源码未提交、推送或安装，日常数据库未打开。

## 可使用的流程

文件操作／右键菜单“加入暂存区…”冻结当前源，在已有区或新建命名区收集引用。工具栏“暂存区”可多选区，复制或移动到打开时的活动栏本地目录。仍经预检与明确确认；复制保留引用，移动只清理本次实际移走的引用。区跨窗口及重启共享；清空和删区明确确认且不删原件。上限为 32 个区、整个 profile 共 500 条引用。

## 自动及原生结果

| 检查 | 结果 | 主要覆盖 |
| --- | --- | --- |
| core 暂存区专项 | 22 passed | v1→v2、多进程锁等待、WAL 备份、失败回滚、旧设置／集合／历史保留、容量原子性、无损路径、替换阻断和已记录 effect 精确清理 |
| 工作区 | 277 passed，0 failed，2 ignored | core、平台、GPUI 及原有消费者；GPUI lib 87 项含 2 项暂存状态测试 |
| 代码检查 | Clippy all-targets `-D warnings`、默认 feature all-targets check、fmt、diff check 通过 | 应用默认构建及诊断 feature；不测上游独立 vendor 测试集 |
| [暂存区主流程](../../../evidence/file-trays-native.json) | 7 passed | 两区三目录、五个唯一源／六引用、幂等加入、同名保留、改名、冲突策略往返、新 plan、Escape 取消、KeepBoth 复制、身份替换阻断、双栏活动目标及 Skip 部分移动 |
| [同 profile 真正重启](../../../evidence/file-trays-reload.json) | 5 passed | 区／引用 ID 和名称完整恢复，移出末条／清空／删区后 Escape，原件保留，两个真实窗口共享变化及过期删除确认失效 |
| [标准流程](../../../evidence/file-trays-standard.json) | 15 passed | 搜索、路径、原生剪贴板、撤销、设置及 AI 共享任务 |
| [快捷传送](../../../evidence/file-trays-quick-transfer.json) | 10 passed | 预检、确认、复制／移动、新建目标、冲突及任务归属 |
| [双栏](../../../evidence/file-trays-dual-pane.json) | 10 passed | 独立状态、异步目标、复制／移动、滚动、缩放布局及关闭恢复 |
| [关闭标签](../../../evidence/file-trays-closed-tabs.json) | 5 passed | 真实 ×、菜单、快捷键、末标签和转移不记录 |
| [系统菜单](../../../evidence/file-trays-native-menus.json) | 8 passed | AppKit 菜单活性、取消重开和原动作派发 |

原生合计 60 项：暂存区及重启 12 项，原有消费者 48 项。消费者在同一功能候选完成；最后只为目标路径补目录名、整理等价循环和测试模块位置，随后使用最终独立可执行文件再跑暂存区 7 项及同 profile 重启 5 项。原生报告的 `passed` 才是成功判据，进程退出 0 本身不足够。

## RED 与修正

- 入口缺失：`../file-trays-red/file-trays/report.json`，`element file-trays has no rendered bounds`。
- 新建按钮：早期实际截图显示名称输入挤掉按钮，改为可缩输入及不可缩操作；最终 900×600 按钮完整。
- KeepBoth 后焦点：`../file-trays-focus-diagnostic/file-trays/report.json` 证实 Escape 不能关闭。预检清状态导致聚焦的策略按钮离树；用当前 draft 的 `conflicts_seen` 保留策略区域，换目标才重置。原生验证 KeepBoth→Abort→KeepBoth 新计划及直接 Escape。
- 跨窗口删除当前区：状态测试先 RED，刷新后取消旧确认，不让原确认指向相邻区；原生双窗场景复验。
- 同对象内容变化：新增 `edited_tray_source_prepares_current_content_without_rebinding_its_reference`，先因 `Source changed since confirmation` 失败。`checked_sources` 在确认原对象后返回当前版本，Store 的引用记录不改；确认后检查仍由原计划承担。22 项专项及真实移动通过。
- 清空后键盘：`../file-trays-reload-red/report.json` 在重启一致性通过后报 `Escape did not close the tray panel after clearing`。共同修改回调将焦点恢复到稳定 `tray-name`；最终移出末条、清空和删区均可直接 Escape。
- 空目标超时属于测试等待错误：截图证明右栏已到空 `move-target`，通用 `go` 仍要求非空。本场景改按路径及 Ready 判断，没有修改产品导航或增加延时掩盖问题。

以上相对 scratch 路径均以交付 worktree 的父目录为起点；失败报告保留在本机，未被最终报告覆盖。

## 命令及环境

仅复用 `../gpui-build`，`CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0`，锁定工具链 1.99.1，全程 `--locked --offline`。测试进程设置 `NO_PROXY=localhost,127.0.0.1,::1` 及同值 `no_proxy`，用于本地 WebDAV fixture，不改系统代理或产品网络逻辑。

```sh
cargo +1.99.1 test --workspace --locked --offline --features aether-gpui/ui-profiler
cargo +1.99.1 clippy --workspace --locked --offline --all-targets --features aether-gpui/ui-profiler -- -D warnings
cargo +1.99.1 check --workspace --locked --offline --all-targets
cargo +1.99.1 fmt --all -- --check
git diff --check
cargo +1.99.1 build --locked --offline -p aether-gpui --features ui-profiler
```

原生通过 `--ui-smoke <report>`、显式隔离 `AETHER_GPUI_DATA_DIR` 和 `AETHER_UI_SCENARIO` 启动真实窗口；场景为 `file-trays`、`file-trays-reload`、`standard`、`quick-transfer`、`dual-pane`、`closed-tabs`、`native-menus`。重启场景复用主流程的同一 profile，不为第二次启动另建数据库。

原生输入为 GPUI 鼠标及按键派发，系统菜单场景使用 AppKit 自有窗口事件和 NSMenu 动作；不代替真实硬件输入。已目视 [900×600](../../../evidence/file-trays-narrow.png) 与 [1200×800](../../../evidence/file-trays-wide.png)：文件名／来源目录可区分，目标目录名先于长路径，主要动作完整，无重叠。完整路径由引用提示显示。

## 兼容、审查与边界

core 和 GPUI 分别由既有独立 reviewer 静态审查，未发现数据安全或跨任务串用阻塞；其焦点候选已原生复现并闭环。root 另以原生流程发现并修正同对象旧版本问题。迁移备份及旧版恢复见[决定](../../adr/implemented/feature/2026-12-03-file-trays.md)。

两个忽略项是既有可选投影 benchmark 和需单独启动的原生终端 fixture。未测覆盖率百分比。APFS 拒绝非法 UTF-8 文件名，使用离线引用 DB 重启 roundtrip 证明无损存储；不宣称实盘创建这种文件名成功。只读／拔出／跨卷等清理判据在 core effect 回归覆盖，未实测外接盘拔出或多卷硬件。VoiceOver 语音、安装包、公证和发布不在本轮。

复杂度：新生产 owner 均不足 300 行；共享 `app.rs` 已超过 800 行，本次只增表单、状态及广播接线，不承接集合或执行逻辑。专用 renderer 较长但仅组装一张面板，文件 I/O／SQL／清理另有 owner；继续按职责边界维护，不建立第二套传送系统。架构与 DESIGN 对齐，schema 及精确清理决定已记录 ADR。原 schema v1 保留作新库起始结构及旧版备份，不删除恢复入口。

## EvidenceBundleDraft

- Artifact key: final
- Type: native-and-regression
- Source: docs/evidence/file-trays-verification.json
- Summary: 277工作区通过/2既有忽略、60原生通过、22迁移与集合专项；真实重启/双窗/窄宽画面已验收
- Verifier: root 実行测试与原生检查；独立静态复核
