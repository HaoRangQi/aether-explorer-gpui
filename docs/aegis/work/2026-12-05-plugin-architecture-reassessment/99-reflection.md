# 插件体系的架构复审 - Reflection

<spec-entry category="learning" keywords="plugins,architecture-review,api,ui,lifecycle" date="2026-12-05" source="docs/research/2026-12-05-plugin-architecture.md；docs/plugins/README.md；5d1e157">

## 研究得到的修正

- 将运行时、进程隔离、UI 与分发分开判断。保留 Wasm 优先实验方向，撤回通用原生 UI 树的过早确定；窄 provider 与受限 WebView 由真实交互预览比较。
- 侧栏单 active 注册表是配置专用结构；兼容它，但不扩成通用包、运行状态和数据的混合容器。
- 从实际设置 CAS/AI 跨窗广播、单项 Rename 计划、TaskSnapshot 文件结果中找到通用 SDK 的边界缺口，给出负责层与失败时决定。
- 真正的轻量需要分别验界面、运行与分发；升级回退要保留新数据；插件退出后宿主操作仍有 owner。

## 架构对齐与交付边界

- Architecture Alignment: aligned。现有 DESIGN 的浏览、任务、操作和 Store 唯一 owner 保留；侧栏 v1 行为未修改。
- ADR Backfill: skip。此次修订研究建议与实验门槛，未实施或接受新的运行时/API 合同；不写 implemented ADR，不修改 DESIGN 的现行合同。
- Goal closure: 研究交付范围已覆盖源码、一手资料、六场景、E1–E3 及明确反例；最终文档检查结果记于 90-evidence。
- Confidence: B。源码和材料可直接核对；性能、故障盘和两平台富 UI 为后续实验依赖，无原型结论。
- TDD Route: skipped。只改文档，未运行产品构建或无关回归。
- Repair track: 主报告与开发指南已对齐；新增 G11–G15。
- Retirement track: 删除旧稿“通用原生 UI 为默认方案”的陈述；实现中的旧功能仅列迁出与退役条件，本轮没有删除生产代码。
- Evidence used: 当前源码和官方正文的相关段落；原 provider transcript 未重新打开，未恢复原会话。
- 阅读版 v3 已发布，桌面首页及职责表实际截图已查看；导航落点、4 个附件的 HTTP 与源文一致性已检查。尝试窄屏模拟后最终截图仍为桌面尺寸，因此不计作窄屏视觉证据；这不影响桌面研究报告使用。

## 下一步的实际 owner 与完成条件

本轮研究由 root 交付。后续实施需以 E1 → E2 → E3 为范围：实施者固定工具链、可重复输入和预算，再将通过/失败证据回写同一报告。E1 通过不能单独冻结 UI 或触发全量迁移。用户现有预览与此前暂停事项维持原范围。

</spec-entry>
