# 插件平台基座、框架与独立开发闭环 - Checkpoint

- Task ID: 2026-12-06-plugin-platform
- Current todo: 在本地 `plugins` 分支完成可运作的插件平台，并用外部开发者流程和真实 app/plugin 使用继续找问题、修框架。
- Active slice: Store v5 兼容切片已通过专测；正在编译 Wasmtime 51.0.1 Component 宿主。
- Completed todos: 两个只读调查；架构/规格/完整分片计划；协议 crate 与 WIT；可恢复的 v4→v5 Registry 迁移、设置 CAS/import/export 接口；协议与 Core 兼容回归。
- Blocked on: 当前无外部阻塞。Host 代码仍待编译验证；不能当作可运行功能汇报。
- Next step: 修完 `aether-plugin-host` 的编译与资源限额测试后，以真实 component 运行 host+IPC；随后构建 supervisor、公开 SDK/CLI 和 GPUI 消费路径。

## Evidence refs

- `docs/aegis/specs/2026-12-06-plugin-platform-design.md`
- `docs/aegis/plans/2026-12-06-plugin-platform.md`
- `docs/research/2026-12-05-plugin-architecture.md`
- `crates/aether-plugin-protocol/`（版本化 manifest/IPC/WIT）
- `crates/aether-core/src/storage/{migrations.rs,schema-v5.sql,mod.rs}`
- `crates/aether-core/src/import.rs`、`crates/aether-core/tests/plugin_storage.rs`
- `crates/aether-plugin-host/`（当前未验证的首次 Wasmtime host 实现）

## Current verification

- RED：增加 Store v5 专测后，旧实现因新库将 `plugins` 写入 settings 行、导入可抹掉合法 `bundled` 标记而失败。
- GREEN：`cargo test -p aether-core --test plugin_storage --locked` 6/6 通过；含 v4 迁移/备份/回滚、legacy JSON 形状、CAS、import provenance 与唯一 Registry 持久化。
- GREEN：`cargo test -p aether-core --test sidebar_plugins --test settings_customization --test settings_validation --test storage --locked` 34/34 通过。
- GREEN：`cargo test -p aether-plugin-protocol --locked` manifest 5 + IPC 4 通过；core/protocol Clippy 检查曾通过。
- GREEN：外部 `/tmp/aether-plugin-contract-probe` 固定仓库 Rust toolchain 后，`cargo component build --manifest-path /tmp/aether-plugin-contract-probe/Cargo.toml --locked` 成功。
- Wasmtime 51.0.1 `rust-version=1.97.0`，当前 rustc 1.99.1；`wasm32-wasip2` 已安装。
- Pending: `cargo check -p aether-plugin-host` 正在首次编译依赖与 bindings；尚无 helper supervisor、GPUI wiring、SDK/CLI 包闭环或真实 app 插件运行证据。

## Checkpoint Update

- Current todo: 完成插件平台首版、外部开发与实际应用闭环，修复发现的问题并交付可运行包。
- Active slice: 最后实际应用验收：首轮4项大场景已通过，补方案/重启与开发暴露的取消/GC问题。
- Completed todos:
- 公开协议/SDK/CLI与独立两款guest；Store v5/v6迁移与CAS；GPUI管理/结果表/方案；真实host安装更新回退篡改拒绝；Windows主app/helper跨编译。
- Evidence refs:
- /tmp/aether-plugin-platform-final/lifecycle.json
- examples/DEVELOPMENT.md
- crates/aether-plugin-host/tests/platform.rs
- Blocked on: Orca fresh screen_locked，系统窗口AX/屏幕观察暂不可用；Windows无原生runner。
- Next step: 修预览筛选遗留；重跑完整渲染场景和重启；最终tests/clippy/fmt、macOS包签名及包内helper；文档ADR与本地提交。

## Checkpoint Update

- Current todo: 完成plugins插件版本最后构建、包内运行、签名、文档与精确提交
- Active slice: 最终全量回归及macOS/Windows产物验收
- Completed todos:
- 框架/SDK/CLI/2款guest与外部SDK-only开发；Core/Runtime权限生命周期；8个独立review问题修复；真实GPUI13markers及独立进程重启PASS
- Evidence refs:
- /tmp/aether-plugin-platform-green/lifecycle.json
- /tmp/aether-plugin-platform-green/reload.json
- Blocked on: Mac screen_locked仅阻系统合成/AX观察；无Windows native runner，9项nativePS及GUI未验收
- Next step: 收取workspace tests、Clippy；macOS构建签名/包内helper，Windows最终增量MSVC；同步evidence/status/plan并精确stage/commit；仅unlink过期target文件

## DriftCheckDraft

- Scope status: 完整插件首版与独立开发/应用回修已交付；当前仅最终记录、索引验证、清理和本地提交
- Compatibility status: Core Store/TransferManager/原快捷键registry唯一owner；public sidebar v1/Settings JSON兼容；实际layout快照和数据库旧writer写屏障已验证
- Retirement status: 旧物理settings.plugins写路径、workbench硬编码快捷键、导航late-result重开与通配官方包复制已退役；v1 parser/内置默认/QuickLook保留
- New risk signals:
- screen_locked只影响系统窗口观察；Windows原生包/GUI需目标环境；ad-hoc不等于Developer ID或notarization
- Advisory decision: continue

## Checkpoint Update

- Current todo: 实现与本机可执行验收已完成；最终索引检查和本地提交，然后仅保留明确目标环境验收依赖
- Active slice: 最终文档、Git索引与本地交付
- Completed todos:
- 插件平台/SDK/CLI/两款guest、外部独立开发回修、8项审查闭口、GPUI13场景与重启、636tests、Clippy/fmt、macOS release/sign/helper/startup、Windows MSVC与包合同
- target逐文件过期清理：27.26→19.60GiB，无目录删除，当前产物保留
- Evidence refs:
- docs/evidence/plugin-platform.md
- docs/evidence/plugin-platform-windows.md
- Blocked on: Windows原生PowerShell9夹具/releaseZIP/GUI需Windows目标环境；macOS外部AX/系统合成/picker需解锁桌面；Developer ID/notarization属于发行阶段
- Next step: 精确stage本任务源文件/证据；docs gate、Aegis bundle/check、staged diff通过后中文本地commit，不push

## Checkpoint Update

- Current todo: 插件首版实现、独立开发回修与macOS本地开发预览验收已完成；原生跨平台终验保留目标环境依赖
- Active slice: 本地plugins分支交付；最终源码与验收入口已齐备
- Completed todos:
- Core/protocol/runtime/SDK/CLI/GPUI/两guest与cleanroom应用开发闭环；8项独立审查修复与复审
- 636 workspace tests、最终host真实集成、Clippy/fmt、GPUI13场景和独立进程恢复、macOS release/sign/包内helper/startup、Windows MSVC/包合同
- target过期文件精确清理，文档索引gate、Aegis bundle/check与交付记录已完成
- Evidence refs:
- docs/evidence/plugin-platform.md
- docs/evidence/plugin-platform-windows.md
- Blocked on: Windows原生PowerShell9项/releaseZIP/GUI需要Windows runner或桌面；macOS外部AX/系统合成/picker需要解锁桌面；Developer ID/notarization属于发行阶段
- Next step: 具备对应目标环境后按最终证据的复验入口完成原生终验；本轮本地提交用git log -1定位，不push或合并

## DriftCheckDraft

- Scope status: 完整插件首版、公开开发和应用回修、最终本机包验证及精确产物清理完成；交付范围与平台待验分开记录
- Compatibility status: Core Store/TransferManager/原快捷键registry唯一owner；v1/Settings JSON兼容；布局快照/DB旧writer屏障/多窗口真实消费已验证
- Retirement status: 旧物理Settings写插件、workbench硬编码快捷键、late-result重开与通配包复制已退役；保留公开v1映射/内置默认/QuickLook，并由ADR说明退出条件
- New risk signals:
- 无新增架构漂移；仅保留已公开的macOS锁屏和Windows原生目标环境依赖，正式签名留发行阶段
- Advisory decision: continue
