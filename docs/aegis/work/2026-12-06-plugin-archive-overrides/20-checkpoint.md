# 压缩插件与显式替代冲突机制 - Checkpoint

- Task ID: 2026-12-06-plugin-archive-overrides
- Current todo: build 25 功能版、独立插件开发／实际应用回修和本机可执行验收完成
- Active slice: 无剩余功能实现；本地 plugins 分支交付
- Delivery: `dist/Aether Explorer GPUI.app` 与 `dist/Aether Explorer GPUI-plugins-build25.zip`；交付提交由 `git log -1 -- docs/evidence/plugin-platform.md` 定位
- Evidence: [当前验收入口](../../../evidence/plugin-platform.md)、[结构化记录](../../../evidence/plugin-platform/build25-development.json)
- Blocked on: 外部 AX 实际调用仍 `permission_denied`，系统合成／真实 picker 需 Accessibility 恢复；Windows 按用户要求全部暂缓
- Next step: 仅在相应系统权限或用户指定的平台范围改变后继续对应验收；不重跑历史施工步骤

## 历史施工检查点（已由上方最终状态取代）

- 任务开始时：完成源码调查整合、设计与用户点名历史产物清理，再进入实施。

## Checkpoint Update

- Current todo: 完成GPUI/AI消费与独立审查反例修复，再做macOS交付
- Active slice: 应用接线与边界审查回修
- Completed todos:
- Protocol/Core关系仲裁及独立审查
- 受限归档流、schema7、Runtime adapter和真实官方/外部组件闭环
- AI provider-aware入口与3项回归GREEN
- Evidence refs:
- /tmp/aether-archive-core-final-tests.log
- /tmp/aether-archive-storage-green.log
- /tmp/aether-archive-runtime-green.log
- /tmp/aether-external-plugins-20261206-XZ4ta7/evidence.json
- /tmp/aether-archive-ai-green.log
- Blocked on: none
- Next step: CLI inspect修复；Core压缩内嵌额外字节反例；Runtime重入生命周期反例；GPUI实际流程

## DriftCheckDraft

- Scope status: 仍按真实ZIP插件、显式贡献替代与互斥及macOS交付范围推进；不扩为通用hook/任意文件写入
- Compatibility status: API0.1保留，0.2独立world；新AI入口迁压缩，其他操作旧路径不变；待签名helper旧包兼容实测
- Retirement status: 生产Core ZipWriter已移除，无provider旧入口明确失败；UI/AI正消费冻结提供方，无native fallback
- New risk signals:
- 独立review两P2已RED→GREEN并复审PASS；macOS外部AX实际权限仍拒绝，应用内流程继续验收
- Advisory decision: continue

## Checkpoint Update

- Current todo: 完成独立重启与旧功能UI回归、默认release签名包、包内组件及当前图清理
- Active slice: macOS build25交付与最终集成验收
- Completed todos:
- 公开合同/Core/Store/Runtime/Host/SDK和独立开发者链路；AI/CLI接线；GPUI 9组完整实际场景；workspace730/0；GPUI+SDK archive296/0；all-features Clippy；首轮旧release/guest缓存清理
- Evidence refs:
- /tmp/aether-build25-archive-complete-ui.json
- /tmp/aether-build25-workspace-tests.jsonl
- /tmp/aether-build25-final-clippy.jsonl
- /tmp/aether-build25-explicit-cleanup-result.json
- Blocked on: none
- Next step: 消费archive reload；继续默认release构建和旧七包不重建兼容实测；更新ADR/证据后本地提交

## Checkpoint Update

- Current todo: build25 功能版、外部插件开发闭环与可执行验收完成；源码留在 plugins 本地分支
- Active slice: 交付记录与本地提交收尾
- Completed todos:
- ZIP 插件/API0.2、准确贡献替代与显式互斥、schema7、Core/Runtime/Host/SDK/CLI/GPUI/AI 全链路
- 独立 Stored ZIP/FNV 开发与应用回修：尾数据、重入会话和 CLI inspect 合同
- workspace730/0/25、GPUI/SDK296/0/1、38 UI markers、签名helper29、默认release/签名/隔离重启
- 新ZIP验证、旧ZIP退役、历史产物清理和当前图最终复核；公开指南/ADR/STATUS/证据同步
- Evidence refs:
- docs/evidence/plugin-platform.md
- docs/evidence/plugin-platform/build25-development.json
- docs/evidence/plugin-platform/build25-macos-package.json
- docs/evidence/plugin-platform/artifact-cleanup-build25-final.json
- Blocked on: 无功能实现阻塞；外部AX/系统合成/真实picker依赖实际Accessibility恢复；Windows按用户暂缓
- Next step: 仅在外部Accessibility实际恢复后继续对应系统验收；Windows等待用户重新指定；不重复构建已完成切片

## DriftCheckDraft

- Scope status: 功能和开发应用闭环按原范围完成，仅macOS；未扩通用hook、任意路径写入或新任务/历史owner
- Compatibility status: 签名helper运行未经重建的七API0.1包通过；0.2独立world；schema7与旧writer屏障回归通过
- Retirement status: 生产Core ZipWriter和无provider隐式压缩已退役；build24 ZIP已删；最新成功图复核无过期根产物；保留API0.1兼容world
- New risk signals:
- 外部Accessibility实际调用permission_denied，系统合成/真实picker待权限；最大输入额度未做满额耐久实测，Windows全暂缓
- Advisory decision: continue
