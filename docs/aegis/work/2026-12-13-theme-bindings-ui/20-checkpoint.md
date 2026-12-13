# 当前检查点

- 已完成：浅深完整配色绑定、配色所见所得、默认文字对比、定时主题模式、列表 50% 缩放及相邻模式边界；源码与文档变更已提交为 `2e608ec081effe28a9fd35d9c1e56b805e93fb83`。
- 已完成：Core／GPUI 回归、全目标全 feature Clippy、fmt、6 项主题窗口场景、独立进程恢复、7 项缩放窗口场景；build 60 App／ZIP 已构建并通过签名结构、Info.plist、arm64 与 ZIP 完整性检查。
- 已完成：验收报告和浅／深／雅色／定时截图归档，旧 build59 ZIP 移入废纸篓，过期 `target/debug` 构建缓存清理；`target/release` 保留。
- 待完成：切换真实用户 profile 上运行中的 build59 到 build60。build 60 已在隔离 profile 启动并捕获首窗截图，但当前系统返回 `screen_locked`，AX 读取和输入被拒绝；build59 与真实 profile 均保持原状。
- 边界：不改拼音、不覆盖用户设置、不清空废纸篓、不尝试正式发行。正式发行仍缺 Developer ID、notarytool profile、Sparkle 生产密钥和 HTTPS feed。
- DriftCheckDraft：needs-verification；实现与自动回归无偏移，唯一运行态缺口是解锁后在真实 profile 启动 build60。
- ResumeStateHint：解锁后先读取 `docs/evidence/plugin-platform/build60-delivery.json` 与当前窗口状态；安全退出 PID 20693 后，以 `dist/Aether Explorer GPUI.app` 在真实 profile 启动，确认设置和绑定，再更新状态记录。

## Checkpoint Update

- Current todo: 主题回归与 build60 本机交付收尾；解锁后切换真实 profile 运行进程
- Active slice: 记录 build60 产物、主题 runner、隔离启动和磁盘收尾证据
- Completed todos:
- 浅深独立完整配色绑定、配色所见所得与浅深默认白黑
- 对比度文字颜色、定时模式／跨午夜、兼容迁移及 Workbench 往返
- 列表缩放下限 50%，网格 50%，分栏 70%；三种视图端到端与缩放 runner
- Core／GPUI 测试、全目标全 feature Clippy、fmt、build60 App／ZIP、截图证据归档
- build59 ZIP 移入废纸篓；过期 target/debug 缓存清理并保留 build60 release
- Evidence refs:
- docs/evidence/plugin-platform/build60-delivery.json
- docs/evidence/plugin-platform/build60-theme-acceptance.json
- docs/evidence/plugin-platform/build60-theme-reload-acceptance.json
- docs/evidence/plugin-platform/build60-zoom-acceptance.json
- Blocked on: 系统当前 screen_locked；不能安全退出真实 profile 上的 build59 PID 20693 或读取新窗口 AX
- Next step: 系统解锁后观察 build60 隔离窗口；安全退出 PID 20693 并用 build60 沿原 profile 启动，验证设置页后更新 docs/STATUS.md

## DriftCheckDraft

- Scope status: Feature scope complete; no pinyin work added; package and evidence archived
- Compatibility status: Settings remains canonical owner; original profile unchanged; existing migration path preserved
- Retirement status: build59 distribution ZIP moved to Trash; old debug cache removed or moved to Trash; build60 release and plugin guests retained
- New risk signals:
- screen_locked prevents actual build60 start with the real profile; Developer ID/notary/Sparkle production inputs remain unavailable
- Advisory decision: needs-verification

## 2026-12-13 06:45 接续复核

- Fresh lock check: `orca computer list-windows --app 'Aether Explorer GPUI' --json` 返回 `screen_locked`；本次无法读写窗口。
- Live processes: build59 PID `20693` 沿默认用户 profile 运行；build60 PID `13155` 仅使用 `/tmp/aether-build60-isolated`。未停止进程、未改真实 profile。
- Automatic re-verification: `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=4 cargo test --release -p aether-core -p aether-gpui --all-features --locked --offline --quiet` 退出 0；主 GPUI 目标 326 passed，其他目标均通过，1 个可选 benchmark ignored。主题 runner 6/6、独立进程恢复 1/1、缩放 runner 7/7 的已归档报告均 `passed: true`。
- Package preflight: build60 Info.plist bundle version 60，arm64 executable，`codesign --verify --deep --strict` 和 `unzip -t` 通过；`dist/` 仅 build60 App/ZIP。
- Data readiness: 真实 profile SQLite 与 build60 recovery snapshot 的 `PRAGMA quick_check` 都为 `ok`；snapshot 位于 `/Users/macos/Backups/Aether Explorer GPUI/build60-recovery-20261213`。真实 profile 设置仍是旧值 `listZoom=70` 且无 `themeBindings`，确认解锁后必须从 App 启动并验证迁移，不可把隔离 runner 的新默认值当成真实用户状态。
- Safe-switch sequence when unlocked: 重读此检查点与 `build60-delivery.json`；确认 Aether 窗口和进程身份；从应用自身菜单正常退出 build59，等待 PID `20693` 消失；确认没有其他实例使用真实 profile；通过 Launch Services 启动 `dist/Aether Explorer GPUI.app`（默认真实 profile，不设置 `AETHER_GPUI_DATA_DIR`）；在窗口内复查浅色／深色槽绑定、雅色所见所得、文字对比与列表缩放 50%，然后读回实际设置并更新状态与交付证据。若窗口仍锁定、旧进程未退出或数据库检查失败，停止切换并保留 build59。
- Isolation dry-run: 将恢复快照复制到 `/tmp/aether-build60-real-profile-dryrun.eApwC0` 后直接运行 executable 没有保持进程运行，且没有写入副本；此尝试不作为启动或迁移通过证据，不重复此路径。
- Drift check: scope unchanged；已完成的自动验收全部复用，不重复；仅保留真实 profile 运行态启动/设置页实机检查为 `blocked / needs-verification`。

## 2026-12-13 07:21 锁屏复查

- `orca computer list-windows --app 'Aether Explorer GPUI' --json` 再次返回 `screen_locked`。
- build59 PID `20693` 仍运行；build60 PID `13155` 仍为 `/tmp/aether-build60-isolated` 隔离 profile，禁止将它当作真实 profile 已切换。
- 真实数据库与恢复快照 `PRAGMA quick_check` 均为 `ok`。此前自动套件和包检查继续适用，无代码、构建或证据前提变化，本次不重复。
- 本轮无安全的窗口级工作可推进；待解锁后按上方 Safe-switch sequence 完成，继续保护真实数据库不并发写入。

## 2026-12-13 08:32 文档与升级 runner 收尾

- Fresh lock recheck：`mcp__cua_driver__get_window_state` 对 build59 PID `20693`／window `168652` 返回 `screen_locked`（检查时间 08:32）。build60 PID `13155` 仍使用 `/tmp/aether-build60-isolated`；未向任一真实 profile 窗口发输入，也未结束任何进程。
- 新增雅色升级场景：将隔离 fixture 中的 bundled `official.chinese-elegance` 置为 `1.0.0`，经真实设置入口升级到随包 `1.1.0`；检查 `enabled=true` 且活动 palette 仍为 `star-sage`。完整 runner 7 项 `passed: true`。原始 JSON 和窗口 PNG 已归档至 `docs/evidence/plugin-platform/build60-theme-upgrade-acceptance.{json,png}`，并加入 evidence manifest。
- 文档逐项状态已补入 `docs/STATUS.md` 与本 work 的 `90-evidence.md`：浅深完整绑定、按实际背景计算文字对比、列表 50%、非活动样式和官方雅色升级的实现/自动证据均列明；升级 runner 只证明隔离 fixture，不将真实 profile 的旧值声称为已迁移。
- build60 delivery record 补录 GPUI 主测试目标 326 项全量结果，并增加 upgrade runner 报告、截图和真实 profile 最新锁屏记录。新鲜重跑 `cargo test --release -p aether-core -p aether-gpui --all-features --locked --offline --quiet` 退出 0；完整原始日志为 `docs/evidence/plugin-platform/build60-tests-release.log`。`cargo fmt --all -- --check`、12 项 `test_check_docs.py` 与 `git diff --check` 均通过。文档 checker 首次执行时仅因新证据资产尚未 stage 报告为 untracked；stage 精确文件后须重跑。
- 每项状态：浅深绑定 `done/isolated regression`；文字对比 `done/contrast tests`；列表 50% `done/7 scenario runner`；非活动控件 `implemented/isolated UI inspected; no standalone disabled-look assertion`；雅色升级 `done/7 scenario runner; fixture only`；真实 profile 迁移与实机设置复查 `blocked/screen_locked`。
- Aegis workspace helper 在仓库脚本与本机 PATH 均不存在，未虚报 helper 的 bundle/check。下一步完成 JSON 校验、stage 精确文件、重跑 docs checker 并复核 staged diff；通过后建立本地提交，不 push。真实 profile 切换仍等待解锁。
- Drift check：范围未扩张；未改变真实 profile、现有 release 包或用户数据；7 项升级 runner 和文档属于当前主题收尾；外部依赖准确留在唯一真实 profile 窗口验收。Decision：`needs-verification`，待本轮文档和测试检查完成后再提交；真实 profile 仍 `blocked`。

## 2026-12-13 08:38 提交前验证

- Fresh `cargo test --release -p aether-core -p aether-gpui --all-features --locked --offline --quiet` 退出 0；GPUI 主目标 326 passed，1 个可选 benchmark ignored，完整 stdout/stderr 在 `docs/evidence/plugin-platform/build60-tests-release.log`。
- `cargo fmt --all -- --check`、`python3 scripts/check-docs.py`、`python3 -B -m unittest discover -s scripts -p 'test_check_docs.py'`（12 passed）、全部变更 JSON 解析与 manifest 路径校验、`git diff --cached --check` 通过。首次 docs checker 在未跟踪资产尚未 stage 时如预期报未跟踪；精确 stage 后复跑通过。
- 已 stage 本任务源 runner、报告/PNG/测试日志、manifest、delivery、STATUS 与 Aegis 工作记录；新证据资产因 `docs/evidence/.gitignore` 被忽略而按具体路径显式 stage，没有修改忽略规则。
- 最后一步：复核完整 staged diff/文件清单，然后创建本地中文提交；不推送。真实 profile 仍保持 build59 原实例，待解锁后沿已记录的正常退出和单实例迁移步骤复查。
- Drift check：改动均为本任务 runner 回归与证据/状态记录；确认 manifest 收录所有新报告，兼容、原 profile 数据及 dist App/ZIP 未改。Decision：本地文档/证据收尾可提交；真实 profile 运行态仍 `blocked`。

## 2026-12-13 08:41 锁屏状态回切

- 08:40:45 build59 PID `20693` 的真实设置页短暂返回完整 AX tree；列表缩放为 `70%`。本次仅读状态，未保存或修改 profile。
- 随后尝试从应用菜单正常退出旧实例时，run-steps 在输入交付前返回 `screen_locked`。未打开菜单、未退出进程、未触碰 profile；build60 PID `13155` 仍为隔离 profile。
- 当前运行态结论更新为 `screen_locked`，原 build59 保持占用真实 profile。屏幕需保持解锁后才能经应用自身菜单安全退出并启动 build60；不要以强制终止或并行启动替代。
- 已把短暂读取及锁屏回切记录进 build60 delivery 和 `docs/STATUS.md`。其他 runner、326 项全量回归、文档门禁结果不受该运行态变化影响；继续精确提交本轮源 runner／证据／文档。
- 最终 staged diff 已逐项复核：14 个文件，均为升级 runner、归档证据、delivery/manifest/状态记录；无其他工作区改动。自动回归、JSON/docs 门禁、fmt 与 diff 检查通过；建立本地提交后，剩下只有真实 profile 运行态验收。
- Drift check：真实 profile 仅发生只读采样，无数据写入；桌面从可读回到锁定，未改变安全切换前提。Decision：主题自动验收与交付文档可落库；真实运行态切换 `blocked`。
