# 插件平台基座、框架与独立开发闭环 - Checkpoint

- Task ID: 2026-12-06-plugin-platform
- Current todo: 首版平台、第三款 metadata 插件开发回验、build 22 和磁盘清理已完成；系统桌面终验保留目标环境依赖。
- Active slice: 本地 `plugins` 增量交付，提交由 `git log -1 -- docs/evidence/plugin-platform.md` 定位；不推送或合并。
- Completed todos: 公开 SDK-only metadata 组件／真实 helper 两项／实际 GPUI 四 markers；三处状态与文案修正；macOS build 22 包内 helper、签名与隔离启动；Windows 原生 PowerShell 17 项和 Rust 78 项通过；按用户要求移除 x86-64 验收 VM 与专属缓存；最终 target 清理 5,124 个旧文件，27.575 → 24.559 GiB。
- Evidence refs: `docs/evidence/plugin-platform.md`、`plugin-platform/windows-native-tests.json`、`plugin-platform/windows-vm-cleanup.json`、`plugin-platform/artifact-cleanup.json`。
- Blocked on: macOS 外部 AX／系统合成／真实 picker 最新返回 Accessibility `permission_denied`；Windows release 主程序／ZIP／GUI 未完成，测试 VM 已按用户要求清除。
- Next step: 后续仅在可用目标环境继续原生终验；不自动重建本地 Windows VM，不将已通过的 17／78 项原生测试重记为待做。Developer ID／notarization 属于正式发行阶段。

## 历史检查点（以下按执行顺序保留，不作为当前待办）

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

## Checkpoint Update

- Current todo: 无权限插件回验、原生跨平台终验与build22交付
- Active slice: metadata场景通过；原生Windows测试输入消费；精确产物清理
- Completed todos:
- SDK-only metadata真实host2tests及GPUI4markers通过；1983旧target文件清理，目录/旧预览保留
- Evidence refs:
- /tmp/aether-plugin-metadata-ui-v3.json
- /tmp/aether-plugin-platform-artifact-cleanup-round2.json
- Blocked on: Mac fresh screen_locked；WindowsVM第三次以--no-spacesd启动，尚未执行原生测试/正式release
- Next step: 原生PowerShell和18test exe实际运行；定向lint/最终UI与build22；记录再提交

## Checkpoint Update

- Current todo: 完成原生跨平台终验和metadata增量交付
- Active slice: Windows官方运行库安装完成，72项非guest原生测试及17项PS通过；native shader16项已编译，接续release
- Completed todos:
- metadata公开组件/真实app4markers；macOS build22签名包与隔离启动；清理误删的4个deps副本由Cargo重建并补内容保护
- Evidence refs:
- docs/evidence/plugin-platform/metadata.json
- /tmp/aether-plugin-windows-native-results.json
- Blocked on: macOS fresh screen_locked，系统合成/AX/picker仍待解锁
- Next step: 读取native shader供xwin release消费；优化helper复验受运行库/TCG影响的6项guest测试，运行Windows真实GUI；最终清理与记录/提交

## DriftCheckDraft

- Scope status: 首版后继续metadata公开开发回验与跨平台实用验收，未扩功能范围
- Compatibility status: capabilities空集沿用已有合同；Core Store/任务/权限owner不变；release shader仅补目标环境验收产物，原生Windows构建脚本仍是公开入口
- Retirement status: 误导授权/侧栏空态文案退役；清理根二进制副本误判已修正内容保护并Cargo重建；不保留产品fallback
- New risk signals:
- Mac锁屏仍阻系统合成/AX/picker；Windows首轮6guest失败尚在定向复验，不改成通过
- Advisory decision: continue

## Checkpoint Update

- Current todo: metadata增量、build22交付与VM/target清理完成；原生系统终验待目标环境
- Active slice: plugins本地增量交付，平台剩余依赖明确保留
- Completed todos:
- SDK-only metadata组件、真实host2tests、GPUI4markers及3处界面修正；build22签名/包内helper/隔离启动通过
- Windows原生PS17与Rust78通过；按用户要求移除x86-64验收VM、专属daemon和缓存，保留导出证据
- target精确unlink5124旧文件，27.575→24.559GiB；8777保留文件identity及7629目录未变
- Evidence refs:
- docs/evidence/plugin-platform.md
- docs/evidence/plugin-platform/windows-native-tests.json
- docs/evidence/plugin-platform/windows-vm-cleanup.json
- docs/evidence/plugin-platform/artifact-cleanup.json
- Blocked on: macOS系统AX/合成/picker最新permission_denied；Windowsrelease主程序/ZIP/GUI待后续可用目标环境
- Next step: 后续仅在可用目标环境继续原生终验，不自动重建本地Windows VM；Developer ID/notarization属于发行阶段

## DriftCheckDraft

- Scope status: 首版后metadata公开开发回验和build22完成；按最新用户要求清除WindowsVM及过期编译文件，原生系统终验单独保留
- Compatibility status: capabilities空集沿用公开合同；Core Store/任务/权限唯一owner不变；当前debug/release/MSVC和测试/check所需产物保留
- Retirement status: 误导授权/侧栏空态文案退役；失败Windowsrelease字节及残余移除；任务VM与daemon/cache退役，不自动重建
- New risk signals:
- macOS最新Accessibility permission_denied；Windowsrelease主程序/ZIP/GUI尚无通过证据，已按要求移除目标环境
- Advisory decision: continue

## Checkpoint Update

- Current todo: 补齐六官方代码包与中国色主题，最终macOS build23
- Active slice: GPUI官方功能/主题安装应用重启路径及独立review
- Completed todos:
- 四新guest39tests及release；catalog3/Python4；六真实host+外部cleanroom；Core主题和方案72tests
- Evidence refs:
- /tmp/aether-official-cleanroom.92w1jT/evidence.json
- Blocked on: macOS外部AX/系统合成/picker最近Accessibility permission_denied；Windows按用户决定全部暂缓
- Next step: 真实3个GPUI场景和主题布局检查；修发现的问题，release签名包/包内helper/归档/隔离启动，再清理旧产物与本地提交

## Checkpoint Update

- Current todo: 完成六官方包、中国色主题、IPC恢复的最终macOS候选与交付
- Active slice: 主题7场景和独立进程重启GREEN；release链接与workspace回归
- Completed todos:
- 独立cleanroom/六host/Core72/GPUI243/最终Clippy通过；中国色浅深/本地包/工作台组合与独立重启通过
- Evidence refs:
- /tmp/aether-plugin-themes-green.json
- /tmp/aether-plugin-themes-reload.json
- /tmp/aether-plugin-final-clippy-v2.jsonl
- Blocked on: 外部AX/系统合成/picker最新permission_denied；Windows按用户决定全部暂缓
- Next step: 收workspace tests与现build23，独占重跑official，包签名/helper/归档/重启看效果；当前graphs精确清理后文档gate与本地提交

## Checkpoint Update

- Current todo: build23功能、独立开发回修、macOS本机验收与精确清理完成；最终索引和本地提交
- Active slice: 最终文档与本地plugins提交
- Completed todos:
- 六代码包/中国色32色/IPC恢复；workspace660、guest39、包内12、真实UI官方4+主题7+重启1+经典窄窗2；最终Clippy/fmt/Python19和签名归档启动通过；删除11773旧文件释放10.221GiB
- Evidence refs:
- docs/evidence/plugin-platform.md
- docs/evidence/plugin-platform/artifact-cleanup-build23.json
- Blocked on: macOS外部AX/系统合成/真实picker fresh Accessibility permission_denied；Windows全验收按用户决定暂缓，不作为本轮门槛
- Next step: 精确stage，docs gate、bundle/check和staged diff通过后中文本地commit；保留build23隔离预览，不push/merge

## DriftCheckDraft

- Scope status: 六官方SDK-only功能、中国色主题与真实开发回修已完成，macOS build23交付；Windows按用户决定全部暂缓
- Compatibility status: API0.1/WIT/sidebar v1不变；ThemeRegistry沿Settings CAS，profiles可选引用+seed；Core Store/TransferManager唯一owner不变
- Retirement status: 两个硬编码官方安装按钮、传统8色静态组、失败目录旧安装缓存、发送前消耗序号和固定240dp初始列宽已退役；旧颜色偏好及基础浏览保留
- New risk signals:
- 外部AX/系统合成/picker权限依赖明确外化；没有本轮代码阻断问题。已有大文件Settings/app仅接线，长渲染块继续监控。
- Advisory decision: continue
