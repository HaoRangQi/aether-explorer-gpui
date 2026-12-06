# 压缩插件与显式替代冲突机制 - Reflection

<spec-entry category="quality" keywords="plugins,archive,overrides,verification,retirement" date="2026-12-06" source="docs/evidence/plugin-platform/build25-development.json；docs/evidence/plugin-platform/build25-bundled-tests.json；docs/evidence/plugin-platform/artifact-cleanup-build25-final.json">

## Outcome and evidence

本轮 macOS build 25 功能版与独立开发／实际应用回修完成。ZIP codec 真正在 Wasm，Core 保留锚定输入、预算、解码完整性校验与事务提交；准确贡献替代与包互斥在 Core／Store 统一确认。八个官方代码包与中国色主题分发，仓库外 Stored ZIP／FNV 与探针更新包经公开 SDK／CLI 和真实应用验证。

Evidence Card：workspace 730 passed／0 failed／25 ignored，末次 GPUI／SDK 296／0／1；38 个 UI markers 和 29 项当前签名 helper 检查通过。后者含未经重建的 API 0.1 七包；workspace 的 21 个组件忽略项已显式执行，4 个环境／性能检查未计通过。默认 release、ad-hoc／JIT、ZIP CRC／关键文件比对和隔离 schema 7 独立重启通过。最终 `cargo fmt --all -- --check`、`scripts/check-docs.py`、Aegis bundle／check、暂存 diff 空白检查与全部变更 JSON 读回均通过。

## Repair and retirement

Deflate 成员尾部隐藏数据和失败重入释放活动会话均以真实反例 RED 后原 owner 修复，CLI inspect 遗漏完整声明亦回修。没有增加第二套事务、历史、权限或 Registry owner。

生产 Core `ZipWriter` 与无 provider 隐式压缩路径已退役；旧 Rust 签名保留但明确 provider-required。API 0.1 兼容 world 保留，删除需要另行定义迁移窗口。build 24 ZIP 在新包检查后退役；旧 release／guest 和 debug 缓存逐文件清理，所有目录及当前图／占用产物保留。最终 target 约 16.90 GiB，未按 mtime 删除仍被当前图复用的依赖。

## Complexity and architecture

架构与原平台决定及本轮 archive-overrides ADR 对齐，基线／公开指南已同步；既有 ADR 已完整记录新增合同和取舍，无需重复新增决定。新生产 owner 最大为 resolution.rs 691 行与 operations/archive.rs 611 行；既有 app.rs 1467→1479 行仅接线，没有新越过 800 行的生产文件。新增受限流／确认／校验复杂度有公开写入边界需求支撑；监控较长仲裁、验证与渲染函数，后续功能继续由 guest 持有算法。

## Remaining conditions

功能和本机可执行验收满足本轮范围，外部系统验收保留真实依赖：build 25 实际外部 AX 为 permission_denied，系统合成与真实 picker 未通过。Windows 按用户要求全部暂缓；Developer ID／notarization 留正式发行；8 GiB 成员／20 GiB 总输入的满额耐久未实测。已读取当前源码、原始结果和所需截图；无需重读整段历史 provider transcript。置信度 B：直接功能与回归充分，外部系统边界明确。

</spec-entry>
