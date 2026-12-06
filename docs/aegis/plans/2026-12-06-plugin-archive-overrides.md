# 压缩插件和显式替代实施计划

<spec-entry category="coding" keywords="plugins,archive,overrides,implementation,tdd" date="2026-12-06" source="用户在真实Wasm编码/Core事务/无静默回退说明后的继续指令；237e33b；docs/aegis/specs/2026-12-06-plugin-archive-overrides-design.md">

## Goal

完成[设计](../specs/2026-12-06-plugin-archive-overrides-design.md)的 1～7 验收链路，使用真实第三方开发和应用路径继续回修，交付 macOS 新包。任务开始时只有 build 24；2026-12-06 的执行结果为 build 25，具体证据和系统权限边界见下方执行结果。

## Architecture

协议持有类型，Core Registry 持有解析／影响计划，Store 持有 CAS 和提交串行化；Core 归档 I/O 持有文件树与暂存输出；Runtime 适配 Wasm 调用；Host 运行双 WIT；SDK 提供顺序 Reader／Writer；GPUI 和 AI 统一消费。退役产品 Core ZIP 编码，不增加插件管理插件、路径授权或自动 fallback。

## Tech Stack

Rust workspace／Wasmtime 51.0.1／WIT 0.1+0.2／SDK／zip 9.8.2 stream writer／SQLite／GPUI。当前工具链和 Cargo.lock 保持。Windows 不构建、不打包、不验收。

## Baseline/Authority Refs

`237e33b`、原平台设计／ADR、API 0.1 指南、新设计、`work/2026-12-06-plugin-archive-overrides`。研究 owner 的具体 anchors 已消费；不重启原 provider，不重复已通过 build 24 检查。

## Compatibility Boundary

七个旧包不重建可运行；现有 SDK 0.1 导出保留；profile 不携权；来源 manual／ai 保留。旧压缩执行签名保留但无 provider 明确失败；其他操作保持。schema 7 有备份和旧 writer 屏障。源码外原有五个 `.DS_Store` 保留。

## Verification

每个合同／核心变更先 RED→GREEN。协议 `cargo test -p aether-plugin-protocol --locked`；Core 用明确 integration tests；Runtime／Host 用真实组件；GPUI 用 unit 和实际 Window 流程。最终 workspace／Clippy／fmt、macOS release／签名／包内 helper／启动重启。GUI 外部权限仍以实际调用结果界定，不用 render 冒充。每用途只保留最新成功构建图，最终逐文件清理。

## Plan Pressure Test

- Owner／contract／retirement：新仲裁归 Core，归档接口归 Core；旧编码生产路径必须移除，旧入口明确失败。
- Verification scope：包括生产者、Core／Store、Runtime broker、UI／AI 消费者和独立 SDK 工程，不能止于单测。
- Task executability：先冻结协议/Core 公共形状，再让 Runtime/Host 消费；不同 owner 的文件分开。
- Complexity：`execute.rs`、`installation.rs`、Host main 和 GPUI runtime 已较长，新职责用 `operations/archive.rs`、`plugins/resolution.rs` 和 archive 模块承担；原文件仅接线。
- Result：proceed，按阶段同步接口；不做通用框架扩张。

## 任务 1：声明、解析与 reviewed change

Files：`aether-plugin-protocol/src/lib.rs` 与新 relations 模块及 tests；`aether-core/src/plugins/{code,resolution}.rs`、相关 Core tests。此 owner 不改 IPC／WIT／Store 迁移，除必要的 contribution struct literal 编译兼容。

公共形状：准确 `ContributionRef {kind, plugin_id, contribution_id}`；命令／预览／archive 贡献的 `replaces`；包 `conflicts`；Core 一个 archive binding 与准确 overrides，均绑定 hash。`PluginChangePlan` 由 Core 构造且持有 expected revision 和稳定影响；确认 apply 不接受清单直接停用，终态验证包含对称互斥和一层替代不变量。

- [x] 写 v1 回归、v2 解析、反序互斥、精确同 handler、过期 revision、hash、活跃环／链、原子失败测试。
- [x] `cargo test -p aether-plugin-protocol -p aether-core --locked` 定向观察 RED，保存 `/tmp/aether-archive-relations-red.log`。
- [x] 原 owner 最小实现，并先把准确导出形状通知后续 consumer。
- [x] 跑新增 tests、旧 code_plugins／plugin_storage／workbench_profiles，保存 GREEN；Core/协议 fmt／Clippy。
- [x] root 审查差异与真实消费者合同，纳入本轮精确源码提交。

Repair：包 ID 唯一不能代替语义仲裁。Retirement：不保留 UI 自行按标题判断或全包 enabled 代替贡献有效性的新捷径。

## 任务 2：Core 归档流与执行服务

Files：`aether-core/src/operations/archive.rs`、`archive.rs`、`operations/{execute,plan,mod}.rs` 和 archive／race tests；不改 Registry/Store/AI。先给 Runtime 冻结 `ArchiveEncoder`、输入条目流、append 输出、budget／provenance 合同。

- [x] 以 fake encoder 写真实文件事务反例：空／目录／链接／Unicode／输出在源内、错 token／offset／未 finish／遗漏或篡改内容、失败清理。
- [x] 定向 `cargo test -p aether-core --test archive --test operation_races --locked`，并观察新测试 RED。
- [x] 将 anchored 枚举与 stage 留 Core，迁出 ZIP 编码；新 provider-aware 执行入口，旧入口 provider-required。完整性验证仅解码，不回添 encoder。
- [x] 定向 GREEN、相关操作／取消／恢复 tests、Core fmt／Clippy。
- [x] root 审查并纳入本轮精确源码提交；任务 4 的真实 Wasm 证据已关闭编码正确性检查。

Repair：表格任务不承载压缩。Retirement：生产 `ZipWriter` 与无 provider 的压缩路径退役，测试编码器仅在测试源码。

## 任务 3：双 WIT／IPC／SDK／Host

Files：protocol `src/ipc.rs`、新 `wit-v02`；SDK 新 `v02`／archive 模块及 feature；Host main 与新 archive 模块；Runtime 新 archive 模块。root 负责合同集成，任务 1／2 owner 不写这些文件。

- [x] 写 frame／offset／序号及 SDK Reader／Writer 错误传播测试，真实组件拒绝越权读写／trap／无完成反例。
- [x] `cargo test -p aether-plugin-protocol -p aether-plugin-runtime -p aether-plugin-host --locked` 观察对应 RED。
- [x] 保留旧世界，添加 API 0.2、单请求 archive broker；Runtime 把 Core 流转为受监督消息，每次 I/O 重新校验准确 provider。
- [x] 跑协议／SDK／Runtime tests，后续真实新组件与七旧组件；Clippy／fmt。
- [x] root 审查无路径／WASI 旁路、无静默 world fallback，纳入本轮精确源码提交。

## 任务 4：官方 ZIP 与外部 SDK 使用

Files：`examples/plugin-zip-archive/**`、`plugins/official.json`、官方构建脚本必要接线、Host archive 集成 tests。先冻结可运行 manifest 及组件路径，再供 UI／打包消费。

- [x] 纯编码逻辑测试压缩空文件、重复名、目录／链接、Unicode、流式输出和取消；先观察失败。
- [x] 插件仅公共 SDK + zip，`ZipWriter::new_stream` 生成真实归档，不返回整包 Vec。
- [x] 各工程 `cargo test --locked`、`cargo component build --release --locked`、CLI validate／pack／inspect，真实 Host 验内容、授权／撤销／停用。
- [x] 仓库外只复制 SDK／WIT 新写 Stored ZIP 与 checksum 替代插件；实际构建／打包／安装／执行／更新／回退，问题回修正确 owner 并复跑。
- [x] root 审查并将 guest 与真实开发证据纳入本轮精确提交。

## 任务 5：schema、Runtime 生命周期与完整消费

Files：Core storage schema/migrations/plugin_platform、history/domain、AI plan；Runtime installation/invocation；GPUI plugins runtime／preview、file_tasks、network、dialogs/operations 与 UI runner。

- [x] 写 schema 6→7、旧 writer、plan revision/hash、准确贡献在途撤销、提交 barrier、手工／AI 无绕过测试，先 RED。
- [x] 新 Registry format／binding 沿原行 CAS；新历史 provenance 为可选；最终检查与 commit 串行化；不嵌套 Store 锁。
- [x] Runtime 准确贡献解析并取消失效调用；先 stage 的包安装／重载不越过审阅。
- [x] GPUI 使用 Core 影响计划的确认／取消；同名不抢占、预览多 provider、ZIP 明确选择和缺包入口；task paths 完整；AI 使用冻结 provider。
- [x] 真实 Window 安装／授权／互斥取消与确认／贡献替代／压缩／取消／历史／卸载／跨窗口陈旧确认／独立进程重启；看图后修复布局和输入问题。
- [x] 相关 unit/integration／旧回归通过，纳入本轮精确源码提交。

## 任务 6：整版验收与退役

- [x] 最终 `cargo test --workspace --locked --message-format=json`；显式真实组件项单独执行，不把 ignored 算通过。
- [x] workspace／all-targets／ui-profiler Clippy `-D warnings`、fmt、Python／docs 与 Aegis 检查。
- [x] macOS 默认 features release、ad-hoc／JIT、当前包内 helper、七旧包与新压缩组件、隔离启动和独立进程恢复。
- [x] 独立检查协议兼容、准确贡献撤销与最终 commit 权限 race；修复影响 acceptance 的问题。
- [x] 更新公开指南、DESIGN、实施 ADR、STATUS 和证据。新包通过后退役旧 ZIP；每用途最新成功图精确清理，读回当前文件身份／目录／空间。
- [x] 本地中文提交、汇报实际新包／证据和仍依赖系统权限的项；不 push／merge，不声称所有未来缺陷已穷尽。

## 2026-12-06 执行结果

macOS **0.1.0 build 25** 为本轮交付，包含八款独立官方代码包和中国色 32 色主题；新 ZIP 编码与仓库外 Stored ZIP／FNV 替代均使用公开 SDK 和真实 Host，Core 保留文件事务。workspace **730／0／25**、GPUI／SDK archive 补充 **296／0／1**；38 个真实 GPUI markers、29 项签名 helper 检查（含未经重建的七个 API 0.1 包）通过。独立审查的成员尾数据与失败重入两个反例均已修复，CLI inspect 合同遗漏也已回修。完整范围及日志见[验收入口](../../evidence/plugin-platform.md)与[结构化记录](../../evidence/plugin-platform/build25-development.json)。

release／签名／隔离 schema 7 启动与独立重启完成，ZIP 为 `dist/Aether Explorer GPUI-plugins-build25.zip`。旧 build 24 ZIP 已退役；debug 历史文件约 12.93 GiB 已清理，最终当前图复核后 `target` 约 16.90 GiB。原生外部 AX 调用仍 `permission_denied`，系统合成／真实 picker 未计通过，按外部权限依赖单独保留；Windows 全部继续暂缓。最大输入预算未作 20 GiB 耐久实测，Developer ID／notarization 留正式发行。

## 清理先行已完成

用户追加点名的 13 个临时／示例 target 已逐文件退役完成，41,770 个文件、约 11.047 GiB 文件占用；当前七 Component 与 build24 包逐字节一致，6,231 个目录保留。此项不代表产品任务完成，证据位于 `docs/evidence/plugin-platform/artifact-cleanup-build24-external.json`。根 target 未动；此后新构建使用最新成功图收尾。

</spec-entry>
