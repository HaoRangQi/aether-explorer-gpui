# 插件平台完整版本实施计划

**Goal：** 在本地 `plugins` 分支交付可组合工作台、可选代码插件、SDK、管理/诊断/恢复与独立真实插件开发闭环。先完成基础平台，但最终验收不会停在 E0。

**Architecture：** 原生文件/任务/历史/操作/Store 保持唯一 owner；现存侧栏 JSON v1 迁入单次兼容路径；代码包由 Core Store 管理，声明式 profile 保存组合；`aether-plugin-protocol` 与 WIT 定义边界，GPUI 管 UI/broker，`aether-plugin-host` 独立监督 Wasmtime component；第三方外部工程只依赖公开 SDK。

**Tech Stack：** Rust 2024 workspace、rusqlite schema migration、serde、WIT/Rust guest、稳定 Wasmtime（先验证 pinned 51.0.1 与工具链/目标，版本无法兼容即在当前切片依证据改选）、stdio JSON-lines、有界 Core task broker、GPUI typed view/providers。

**Baseline/Authority Refs：** `0a954ae`；`docs/aegis/specs/2026-12-06-plugin-platform-design.md`；`DESIGN.md`；`docs/plugins/README.md`、`docs/plugins/sidebar-layout.md`；`docs/aegis/adr/implemented/architecture/2026-12-05-sidebar-layout-plugins.md`；`docs/research/2026-12-05-plugin-architecture.md`；`aether-core/src/plugins.rs`、`settings.rs`、`storage/{mod.rs,migrations.rs}`、`transfer.rs`；`aether-gpui/src/services/mod.rs`、`app.rs`、`views/chrome/toolbar.rs`、`views/shortcuts/bindings.rs`；`aether-platform` facade/macOS/Windows app paths and `scripts/build-app.sh`, `scripts/build-windows.ps1`。

**Compatibility Boundary：** Existing sidebar v1 package parse, installs, active provider, orphan configurations, defaults, profile/settings and migration backups must survive. Store revision CAS remains; old binaries fail closed on a higher schema. Never stage pre-existing `.DS_Store`, no force clean/reset, don't push. Do not migrate AI/remotes/terminals, or create duplicate file/task/history/operation owner. An unsupported helper must not block base browsing or plugin removal.

**Verification：** Per slice run an initially failing focused test, Core/Store producer-consumer tests, SDK smoke build from an external temp project, Wasmtime host integration with a real component, helper process boundary and resource limits, GPUI workflow tests including errors, macOS application package and host binary tests, Windows MSVC build/package script tests on available runner, `cargo fmt --check`, Clippy/workspace CI. Real window inspection and real macOS/Windows API/accessibility evidence are separate from compilation.

## Plan Pressure Test

- Owner / contract / retirement：Core owns persistent package/profile/grant/operation facts; protocol crate owns versioned IPC/types; runtime crate owns helper supervision; GPUI owns projections/broker interactions only. Existing settings plugin shape retires as canonical persistent state only at migration cut-over, while v1 parser/export remains the supported import bridge.
- Verification scope：data migration and CAS, package parsing/install/update transaction, helper start/crash/timeouts/quota/exit, no ambient IO, cancellation and pending operation persistence, two-window/late-event correctness, UI package flows, clean external developer build/run/upgrade/recovery, macOS/Windows package layout.
- Task executability：9 ordered slices; shared WIT/protocol/Store migration is one root owner before concurrent guest work. UI and SDK guest work become independent only after protocol fixtures and example manifest are frozen.
- Pressure result：proceed in slices; do not land host UI contribution until helper and broker tests exercise the real public protocol.

## Plan-Time Complexity Check

- Target files: Core `plugins*`, Store migrations, service injection in GPUI, runtime supervisor and platform paths/packaging.
- Existing size/shape signals: settings/storage/app and plugin views contain large existing modules with strict contract assumptions.
- Owner fit: add owner modules (`plugins/store`, `plugins/protocol`, `aether-plugin-host`, `aether-plugin-sdk`) and small adapters; do not inflate `app.rs`, `services/mod.rs`, `plugins.rs` or static toolbar registries with runtime logic.
- Recommendation: add owner files; preserve adapter retirement points explicitly.

## Tasks

### 1. Freeze and prove public package contract

**Files:** new `crates/aether-plugin-protocol` (with `tests/manifest.rs`), WIT package, `Cargo.toml`/`Cargo.lock`.
**Why:** one shared validated manifest/protocol should define third-party consumption before UI or helper guesses it.
**Impact/compat:** namespaced stable IDs and version/size/resource quotas; migration importer must retain v1.
**Verification:** `cargo test -p aether-plugin-protocol --locked`; `cargo fmt --all -- --check`.

1. [x] Record the input/output/limits matrix from spec.
2. [x] Cover manifest, handshake/IPC and archive rejection cases with focused tests.
3. [x] Implement typed manifest/handshake validation and public WIT bindings.
4. [x] Pass package/protocol cases, Clippy and format checks in the final workspace run.
5. [x] Consume the protocol from SDK-only guests and record clean-room evidence.

### 2. Store migration and recoverable package/profile model

**Files:** `crates/aether-core/src/storage/{migrations.rs,schema-v5.sql,mod.rs}`, new `crates/aether-core/src/plugins/store.rs`, settings import/export entry points, tests.
**Why:** install/update/permissions/profile state must be durable, conflict-safe, and recoverable.
**Impact/compat:** transactionally copy existing sidebar v1 state to one canonical plugin table and preserve provenance, active ID, package values and orphan overrides; add backup/rollback contract, protect `bundled` classification from imported JSON.
**Verification:** `cargo test -p aether-core --test plugin_storage --locked`; rerun `sidebar_plugins`, `settings_customization`, `settings_validation`, `storage`.

1. [x] Test v4→v5 copy, migration backup/rollback, CAS conflict and imported provenance; observe the initial duplicate-owner failure.
2. [x] Add schema v5 sidebar ownership and schema v6 code Registry/profiles with typed validated CAS APIs.
3. [x] Test actual sidebar A→B→A snapshots, export/import, reopen, missing packages and atomic rollback.
4. [x] Repair the independent review's open legacy-writer counterexample with transactional INSERT/UPDATE barriers, including null/REPLACE and existing v6 initialization.
5. [x] Pass 73 related Core tests and synchronize public Settings JSON compatibility and old-binary rejection policy.

### 3. App paths and isolated host supervisor

**Files:** new `crates/aether-plugin-runtime`; new `crates/aether-plugin-host`; platform `AppPaths`; GPUI service injection; macOS/Windows helper build scripts/tests.
**Why:** untrusted guest execution must not execute in the UI process and must not load until needed.
**Impact/compat:** child receives no ambient filesystem, network, credentials, shell or arbitrary environment; bounded stdio RPC, verified package directory; at most one process per active plugin; helper startup failure leaves app usable.
**Verification:** `cargo test -p aether-plugin-runtime`; helper integration launches/crashes/restarts on isolated data; `cargo build -p aether-gpui --locked`.

1. [x] Cover process environment, bounded IPC, startup/exit, timeout and cancellation with protocol/runtime tests and real Components.
2. [x] Fix lifecycle failures exposed by controlled helper fixtures; final runtime suite has 18 passing tests.
3. [x] Implement lazy supervisor, explicit sibling helper discovery, narrowed environment and bounded shutdown.
4. [x] Use existing AppPaths data authority for plugin storage; release idle startup has no helper child.
5. [x] Verify macOS bundle/helper execution and Windows MSVC sibling-helper build plus package contracts; native Windows package/desktop checks remain in the external-dependency table below.

### 4. Capability broker, jobs and typed contributions

**Files:** new plugin broker/extension modules; `aether-core` task model additive enum and query path; GPUI command bridge, toolbar, shortcut projection and task/result views.
**Why:** developer plugins must act through the same reviewed/applicable capabilities and user-visible tasks as native app features.
**Impact/compat:** preserve existing `OperationResult` and file operations; plugin compute jobs have their own typed result but are recorded by TransferManager; file reads are explicit user-selected stable IDs streamed with cancellation/backpressure; no write capability in initial SDK.
**Verification:** core task compatibility, broker identity/capability tests, GPUI keyboard/menu/button/window-close tests, no zero/multiple/remote/directory ambiguity.

1. [x] Cover typed task results, opaque selection grants, changed files, permission refusal and runtime revocation.
2. [x] Keep TransferManager as task owner and wait for real cleanup before terminal cancellation.
3. [x] Derive bounded contributions from the Core Registry; reject failed activation and remove disabled/uninstalled entries.
4. [x] Keep stable namespaced contribution IDs; route workbench shortcuts through the original registry with no default key and existing collision validation.
5. [x] Pass existing task/operation regressions and real-helper UI result/copy/history/navigation/window-release scenarios.

### 5. Public Rust SDK, package CLI and clean-room contract

**Files:** new standalone `sdk/aether-plugin-sdk`, `tools/aether-plugin-cli`, `examples/plugin-checksum`; SDK manifest/WIT fixture/ref docs.
**Why:** tests that only compile from this app workspace cannot prove third-party usability.
**Impact/compat:** SDK depends only on public protocol crates/locked versions, never Aether app internals; installs and permissions are visible/explicit; no local signing requirement but package path and hash are checked.
**Verification:** use temporary directory outside repo for `cargo build --locked`, `aether-plugin validate/pack/inspect`, negative test incompatible API, unknown permission, symlink escape, oversized artifact and truncated package.

1. [x] Provide standalone SDK Guest/Reader/table APIs and CLI validate/pack/inspect.
2. [x] Repair real native-export, Reader typed-error and duplicate-WIT failures found during independent guest development.
3. [x] Build real release Components and validated archives with pinned toolchain/lockfiles.
4. [x] Build SDK-only cleanroom.data-preview v0.1.1 outside the repository and inspect its dependency tree; no app-private crate path participates.
5. [x] Run documented CLI flow, package rejection tests and the final public guide/example link checks.

### 6. User-facing package lifecycle and composer

**Files:** `views/plugins.rs` and new `views/plugins/{runtime,workbench,permissions,diagnostics}.rs`, new GPUI UI scenario, i18n, public configuration references.
**Why:** install/activate/recover only count when ordinary users can discover and operate them.
**Impact/compat:** retain existing category sidebar and its editing workflows; user explicitly consents to requested permissions; sort/shortcut collisions visible; profiles reference packages by stable ID and render missing-package resolution with built-in default always available.
**Verification:** `AETHER_UI_SCENARIO=plugin-platform-lifecycle`, external plugin install/deny/enable/result/disable/reinstall/update error/recovery/restart, two concurrent features and two-window stale-result rejection.

1. [x] Implement event-driven lifecycle/reload scenarios with real guests; retain navigation, filter and default-preview RED diagnostics locally.
2. [x] Add package lifecycle, explicit permissions, composer and diagnostics using existing services.
3. [x] Repair all 8 independent review findings and close their limited re-review.
4. [x] Pass actual GPUI keyboard/narrow/light/dark, two-window save conflict, stale-result, task cleanup and independent-process recovery paths.
5. [x] Inspect and retain actual application rendering; external AX/system-compositor/picker coverage remains explicitly unverified while screen_locked.

### 7. Real plugin #1: streaming multi-file SHA-256

**Files:** standalone `examples/plugin-checksum`; Core stable file-read capability/task path; docs; integration fixture.
**Why:** proves algorithm moved into independent guest and exposes capability/cancel/multi-select gaps.
**Impact/compat:** no app checksum shortcut; task records each file/overall progress; per-file failure visible; file metadata identity before/after read; cancel marks cancelled only once underlying stream cleanup completes.
**Verification:** empty/large/multi-file/non-ASCII/remote/dir/permission/refused/read-failure/changed/cancel/reload/restart tests and actual app result display/copy.

1. [x] Build standalone checksum guest with public command/table schema.
2. [x] Test native hashing, per-file errors, cancellation and real helper/broker integration.
3. [x] Keep SHA-256 inside Wasm and all selected bytes behind capped identity-checked host reads.
4. [x] Exercise multi-select result/copy and a late real 16 MiB checksum completion after navigation; runtime fixtures cover revoke/cancel cleanup.
5. [x] Package it through the public CLI and distribute the same optional archive on both platform package paths.

### 8. Real plugin #2: streaming CSV/JSON preview

**Files:** standalone `examples/plugin-data-preview`, typed table provider, preview chooser/API docs, UI scenario.
**Why:** stress-tests interaction, paging, focus, stale-result and two-window provider surface—not merely a button/action.
**Impact/compat:** ordinary non-plugin preview stays default; explicit type preference chooses plugin; bounded chunks/row/text sizes, virtualized row display; no second filesystem path or silent whole-file buffering.
**Verification:** CSV quotes/newlines/large fields, JSON arrays/objects/malformed encoding, size quotas, search/sort, keyboard/focus, close, rapid file change, two windows, process crash and fallback.

1. [x] Run the public SDK in an external blank project and modify a component-owned JSON column title.
2. [x] Test malformed input, typed errors, limits and chunked table output through a real Component boundary.
3. [x] Stream input into bounded parser/table batches; use host filtering/sort/column widths over the bounded virtual table instead of an unnecessary reverse-page API.
4. [x] Exercise 10,000 rows through actual UI End/selection/filter/copy and inspect the final visible row; this is functional evidence, not a frame-time benchmark or external AX result.
5. [x] Install/run/restart the modified cleanroom package in app and rerun its 3 Component tests against the signed release-bundle helper.

### 9. Update/recovery, packaging, CI and independent developer rerun

**Files:** schemas, plugin runtime/store tests, GitHub workflows, both build/package scripts and automated tests, developer guide/API reference/templates, ADR/DESIGN/evidence.
**Why:** the deliverable needs operation after failure, platform distribution and docs matching the actual SDK.
**Impact/compat:** atomic staging of new package, permission change review, data migration snapshot, failure keeps known-good version, uninstallation revokes capabilities but preserves scoped data until explicitly removed; platform browser unaffected.
**Verification:** workspace tests/clippy/format/docs, `scripts/test_platform_boundaries.py`, `scripts/test_windows_build.py`, macOS app staging/sign smoke, Windows MSVC build/package smoke, independent external developer build/install/upgrade/recover/rollback.

1. [x] Cover invalid API/package, failed activation/migration, revoked grants, live tasks, update/rollback, tamper rejection and uninstall with controlled fixtures and real guest tests.
2. [x] Use isolated profiles for every destructive/error scenario; retain current real profile and existing preview process.
3. [x] Repair staging/GC/cancellation and known-good version recovery at their canonical owners.
4. [x] Pass local workspace tests/Clippy/fmt, SDK/guest/packaging fixtures, macOS release/sign/helper/startup and Windows MSVC; wire equivalent native CI paths without claiming an unrun remote workflow.
5. [x] Synchronize ADR/DESIGN/public docs, evidence and checkpoint; final index/bundle checks and local commit close the implementation handoff. No push.

### 10. 独立组件处理输出拒绝后的恢复

<spec-entry category="quality" keywords="plugins,ipc,recovery,public-sdk,regression" date="2026-12-06" source="crates/aether-plugin-host/src/main.rs:HostState::send；crates/aether-plugin-runtime/src/lib.rs:PluginProcess::send；docs/plugins/code-plugins.md">

目标：插件发现表格批次、cell、frame 或进度参数不合法，处理本地 API 拒绝后，合法输出仍能到达真实应用。现有 `write_frame` 在写任何字节前校验／编码，但两个发送 owner 预先递增序号，可能将尚未发送的数据计入序列。此项先验证该因果链，不扩展 WIT、公开权限或存储合同。

文件与边界：新增 `crates/aether-plugin-host/tests/fixtures/stream-recovery`（只依赖公共 SDK）和 `tests/recovery.rs`；修复仅落在 `HostState::send` 与 `PluginProcess::send` 的序号提交时机。复用既有 GPUI metadata 场景框架增加独立恢复场景；更新 API 说明和交付证据。两个生产 owner 当前均少于 800 行，发送块短且各自持有一个方向的序列；原地修复，不新增发送平台或 fallback。

1. [x] 新组件分别提交 129 行、超长 cell、超过 1 MiB frame 和不合法 progress，处理拒绝后发布合法完整表；从仓库外复制的公共 SDK 工程构建并经 CLI 校验、打包。
2. [x] `AETHER_RECOVERY_PLUGIN_PACKAGE=... cargo test -p aether-plugin-host --test recovery --locked -- --include-ignored` 记录真实 RED；既有 runtime 握手测试补充被拒绝请求后下一帧仍连续的反例并记录 RED。
3. [x] 两个发送函数先计算下一序号，只有 `write_frame` 成功才提交；保留真正传输失败的原错误。退役“编码／校验失败也消耗序号”的旧路径。
4. [x] 定向 host／runtime／protocol tests、Clippy／fmt；真实 GPUI 场景安装／运行／查看结果／卸载组件。复用既有 636 项和 13 场景有效证据。用户最新限定本轮专心 macOS，Windows 构建／打包／验收全部暂缓，不作为本轮完成门槛。
5. [x] 刷新 macOS build 23，验证包内 helper、签名和隔离启动；保留目标环境依赖；收取最新 Cargo 产物图后精确清理旧文件，文档 gate／Aegis bundle／check 后本地中文提交。

验证级别为 strict TDD，架构对齐需复核生产方／消费方和拒绝前后 wire 序列。真实 I/O 失败可能已写入部分帧，仍必须结束该连接；本修复不为损坏的传输承诺重试。macOS 外部 AX／系统合成／picker 目前为 Accessibility `permission_denied`；Windows 全部验收按用户最新决定暂缓。

</spec-entry>

### 11. 六款官方功能包与清单驱动目录

<spec-entry category="arch" keywords="plugins,official-packages,catalog,macos,composition" date="2026-12-06" source="用户纠偏官方功能包数量；2026-12-06-plugin-platform-design.md 官方功能包交付补齐">

- 职责：root 独占 protocol catalog、构建／macOS 包、GPUI 官方目录／实际应用验收；两个独立执行者各拥有两个新增 SDK-only guest。公开 WIT、权限、Core Store／TransferManager 不变。不运行 Windows 验收。
- Plan-time complexity：现有 `runtime.rs` 约 550 行，目录解析新增 protocol 独立 owner，GPUI 只消费后台加载的元数据；移除两个硬编码包的循环。四款算法各自独立工程，不把算法加进 GPUI 或 Core。
- [x] `selection-report`／`text-analysis`／`file-compare`／`archive-preview`：先覆盖空、边界、Unicode、限额、真实算法和 typed 错误的 RED，再实现、test／Clippy／Component 构建。
- [x] protocol `catalog` 先 RED 覆盖真实清单、不安全文件名、重复 ID／文件名、schema 和预算；解析复用现有 manifest 验证，不建立第二套信任模型。
- [x] `plugins/official.json` 作为明确构建输入，`scripts/build-plugins.py` 构建六款后生成目录，macOS 包精确复制；Python fixture 覆盖缺包／重复／输出排除；GPUI 后台加载并显示名称／说明／权限，保留管理恢复。
- [x] root 运行六款真实 host 集成和实际 GPUI 官方安装／运行／默认预览／停用／卸载路径，并实看画面；独立新功能仓库外构建。修开发使用中暴露的框架问题，不用宿主私有捷径。
- [x] 统一 macOS build 23、包内 helper、签名／归档／隔离启动、文档／ADR／基线、最新产物清理和精确本地提交。原 IPC 恢复38tests/5markers和独立限定审查证据继续适用，变更后仅补受影响回归。

备选只增加菜单调用原核心函数会保留算法耦合，拒绝；新增任意脚本／UI注入会增加无需求权限面，拒绝。采用既有公共命令／预览／表格承载六款独立算法，并以数据目录退役 Rust 中的官方包白名单。

</spec-entry>

### 12. 中国色声明式主题包与组合恢复

<spec-entry category="arch" keywords="plugins,themes,chinese-colors,settings,workbench" date="2026-12-06" source="用户要求扩展中国色主题作为插件；设计稿中国色主题插件">

- Core owner：独立 `theme_plugins.rs`、Settings 注册与验证／导入来源、WorkbenchProfile 可选主题引用及颜色快照；官方 `plugins/themes/chinese-colors.json` 和公开开发指南。先解析／有界／来源／启停／升级／持久化／方案反例 RED，再实现并跑相关旧合同。
- GPUI owner：新增 `views/plugins/themes.rs` 提供安装／选择／启停／卸载，本地 JSON 与官方包共用解析器；外观页显示已启用主题的色板，`apply_theme` 使用有效 seed，手动强调色解除主题。去掉外观页硬编码传统八色组，保留已有基础 seed 数值兼容。
- 分发 owner：主题 JSON 从公开数据文件随 macOS 包带入，开发模式使用同一数据。六代码包 catalog 与静态主题保持各自已验证 schema，不创建任意文件扫描入口。
- 验证：Core strict TDD 和原 Settings／方案／Store 回归；真实 GPUI 安装、浅深应用、细节覆盖保留、停用／卸载恢复、官方与本地来源、跨进程重启；公开 JSON 独立开发复验。最终统一 build 23、签名／helper／归档与当前产物清理。

ArchitectureReviewRequired: yes。兼容的可选 profile 字段不携带包、权限或当前导航；静态主题不启动 helper；Settings 沿用已有 CAS，没有新数据库表或来源旁路。

</spec-entry>

## 执行收敛与外部验收

首批插件都是只读计算，公开 API 没有发布插件任意持久数据或写操作；因此不预建通用 scoped-data/migration 平台。已有 Settings、代码包版本和授权、方案由对应 Store 表持有，包升级保留一个已知前版本。表格以有界增量行输出，筛选／排序由宿主处理；没有为 10,000 行使用场景再增加双向分页状态机。这些选择已体现在 API 0.1 和架构基线。

| 状态 | 验收与继续条件 |
| --- | --- |
| 已完成 | 完整平台、SDK／CLI、六款真实 guest、中国色 32 色主题、独立开发回修、实际 GPUI 生命周期与跨进程恢复、macOS build 23 release／签名／12 项包内 helper 测试／启动，660 项 workspace、39 项新 guest 和最新产物清理；详见[最终证据](../../evidence/plugin-platform.md)。 |
| 用户暂缓 | Windows 全部构建／打包／验收。本轮不重建已移除的 VM；前序原生 PowerShell 17 项与 Rust 78 项证据保留，未完成 release ZIP／桌面场景见[Windows 记录](../../evidence/plugin-platform-windows.md)。 |
| 待系统权限恢复 | macOS 外部 AX、系统合成观察与真实文件选择器；build 23 fresh Orca 返回 Accessibility permission_denied，已有应用自有渲染不代替该项。 |
| 发行阶段 | Developer ID／notarization；本轮提供的是经 ad-hoc 验证的本地开发包。 |

## Retirement

- Existing Settings sidebar data remains v1 format until v5 migration runs; after that one new Registry/table owns updates. Legacy code never writes in parallel. Keep v1 import/export until a named compatibility window and migration evidence justifies removal.
- Static command contribution paths replaced only for IDs proven available from the plugin registry; built-in fallback command remains until the same keyboard, accessibility, failure and no-plugin path is tested. Any retired ID path receives a deletion trigger and reference search.
- Runtime process tracks future periodic cleaning but no extra worker pool, daemon, HTTP server or per-plugin manager framework. A host process is created only for active executable code.
- No retained dummy permission, implicit path access, development bypass or secondary DB write path.
