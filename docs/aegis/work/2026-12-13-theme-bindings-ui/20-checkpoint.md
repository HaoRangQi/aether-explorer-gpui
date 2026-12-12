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
