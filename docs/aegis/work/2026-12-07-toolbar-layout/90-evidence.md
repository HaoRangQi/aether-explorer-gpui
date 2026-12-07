# 工具栏顺序与显隐设置 - Evidence

<spec-entry category="quality" keywords="toolbar,plugins,activation,cas,build28,verification" date="2026-12-07" source="docs/evidence/plugin-platform/build28-checks.json；docs/evidence/plugin-platform/build28-ui.json；docs/evidence/plugin-platform/build28-user-startup.json">

14 项工具栏的顺序／显隐、全部隐藏、恢复默认、导入／工作台与独立重启已实现并验证。真实双窗口检查发现手动设置保存未广播，已复用原保存完成入口和接收端 pending／revision 规则修复。官方批量启停追加需求及首次使用反馈已并入：空库也能统一审阅并装启全部 12 款，取消零写入，关闭撤权；安装成功默认启用。

## 验证结果

- `cargo test --workspace --locked --message-format=json`：99 个 suite，776 passed、0 failed、25 ignored；原始日志 `/tmp/aether-build28-workspace-tests.jsonl`。
- 最终预览修改晚于上述 workspace 测试，故补跑 `cargo test --locked -p aether-gpui --lib --message-format=json`：260 passed、0 failed。最后预览 Window、Clippy 与 release 均覆盖该修改；本次收尾没有再改生产源码。
- 最终 workspace Clippy 与 GPUI `--all-targets --features ui-profiler -- -D warnings`、`cargo fmt --all --check` 均通过，详见[检查汇总](../../../evidence/plugin-platform/build28-checks.json)。
- [17 个真实 Window 场景／85 个 markers](../../../evidence/plugin-platform/build28-ui.json)全部通过：工具栏 10＋reload 1；quick-jump 6；active-tasks 4；首次批量 3＋reload 1；插件行和批量启停 6＋reload 1；材质 9＋reload 1；主题 12＋reload 1；预览 6；压缩 9＋reload 1；平台生命周期 13＋reload 1。
- 当前签名包内 helper 的 [29 项集成](../../../evidence/plugin-platform/build28-bundled-tests.json)通过：旧 API 七包 7、当前七包 7、ZIP 4、独立外部插件 5、IPC 恢复 4、平台 2。覆盖 workspace 中 21 项组件门控；其余 4 项环境／性能检查未计为通过。
- 默认 release 的 build 28 为 arm64、ad-hoc deep-strict 签名，helper JIT entitlement、8 代码包、24 主题、2 材质 JSON 和 ZIP 内容通过。[ZIP](../../../evidence/plugin-platform/build28-macos-package.json)为 50,313,607 字节、436 entries。
- [隔离 profile 双启动](../../../evidence/plugin-platform/build28-package-startup.json)保持 schema 7、revision 24 和完整设置。随后停掉该测试实例，[用户默认 profile](../../../evidence/plugin-platform/build28-user-startup.json)由旧 debug PID 38362 切到包内 PID 19570；设置、代码 Registry、工作台均不变，数据库 integrity 为 `ok`。
- 已实际查看首次使用、统一审阅、工具栏设置及 20pt／900×600 预览图。极矮视口文件名固定在信息面板标题，详情可滚动；复制提示先经真实关闭按钮移除再定位目标，不使用固定 80px 假视口。

## 架构与退役

Settings 仍拥有 `toolbarLayout`、主题和材质状态；Store 原事务双 CAS 协调代码 Registry。批量准备复用 `stage_and_check`，不增加数据库表、执行权限或并行安装状态。`commandOrder` 继续只表示插件工作台命令顺序。主题／材质 ADR 已补齐完整 Scheme 与原渲染 owner，安装合同由 `2026-12-07-plugin-activation.md` 取代旧的安装后再次启用策略；DESIGN 和公开指南已同步。

退役硬编码工具栏顺序、管理页重复色卡、官方卸载按钮、空库禁用“全部开启”和用户安装后再次启用步骤。低层未审阅 staging、回退撤权停用、公共卸载 API、第三方卸载及原系统渲染 owner 保留，分别服务导入验证、恢复与可扩展管理。后续仅在其合同改变时重新评估。

复杂度相对 `6e1e37a`：既有 `settings.rs` 963→995 行，`app.rs` 1479→1487 行；新增 Core official 221、material 250、toolbar 112 行，runtime official 89 行，GPUI official 125、toolbar settings 130 行。新增逻辑留在专属 owner；既有两个大入口继续监控，不在交付收尾重构。

清理仅 unlink 经当前成功图与占用复核的 3,503 个过期普通文件，回收约 6.21 GiB，6,287 个当前文件和全部 7,478 个目录保留；旧 build 27 ZIP 在新版启动后删除。[清理结果](../../../evidence/plugin-platform/artifact-cleanup-build28.json)和[归档退役](../../../evidence/plugin-platform/build28-dist-cleanup.json)已读回。

本轮功能及 macOS 本机交付目标已满足。外部 AX 实际调用仍 `permission_denied`，系统合成／真实 picker 等待 Orca 系统权限恢复；Windows 按用户决定暂停。Confidence 为 B，受此明确外部边界约束。

</spec-entry>

## EvidenceBundleDraft

- Artifact key: build28-delivery
- Type: verification
- Source: docs/evidence/plugin-platform/build28-checks.json；build28-ui.json；build28-macos-package.json；build28-user-startup.json；artifact-cleanup-build28.json
- Summary: 本连续任务已统一交付默认macOS build28；详细命令、范围、截图、原始证据及外部权限依赖见工具栏90-evidence.md
- Verifier: root 2026-12-07：直接读回报告、执行签名helper和独立启动、最终GPUI测试与清理
