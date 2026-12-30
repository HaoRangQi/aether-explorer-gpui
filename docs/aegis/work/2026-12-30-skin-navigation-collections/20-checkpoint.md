# P5.2 通用导航集合 - Checkpoint

- Task ID: 2026-12-30-skin-navigation-collections
- Current todo: P5.2 导航集合首个切片已验收并交付；P5 总目标仍进行中
- Active slice: P5.2 导航集合收尾
- Blocked on: none
- Next step: 后续扩展其余业务集合/容器，再推进完整画布与全窗口原版等权迁移。

## Checkpoint Update

- Current todo: 最终原生回归、隔离试用包和本地提交
- Active slice: P5.2 导航集合验收与收尾
- Completed todos:
- repeat/source/template 协议、共享导航绘制、外部样包和原生场景
- 宽窗、右侧重排、深色、900×720 窄窗、空状态五张截图已实际查看
- Evidence refs:
- target/p5-collections-final
- target/p5-collections-clippy.log
- Blocked on: none
- Next step: 收取原生与普通打包，完成解压验证、文档记录和本地提交。

## DriftCheckDraft

- Scope status: 限 favorites/devices/tags 真实导航集合，未扩展文件与窗口标签集合容器或完整画布。
- Compatibility status: 旧候选 46 项原生通过，当前含独立滚动/聚焦可见、dark/compact 与集合冷启动断言的候选复验中。
- Retirement status: SidebarRow/MaterialButton 保持唯一交互 owner，旧槽位和文件项兼容绘制仍服务已有包；P5.4/P5.5 再迁移退休。
- New risk signals:
- none
- Advisory decision: needs-verification

## DriftCheckDraft

- Scope status: P5.2 favorites/devices/tags 首个切片已验收；P5 总目标仍进行中。
- Compatibility status: 47 项当前候选原生、相关协议/GPUI/Core 回归均通过；原导航 owner 与旧包行为保留。
- Retirement status: 旧槽位/文件绘制/Shell 有消费者，不删除；P5.4/P5.5 由迁移证据触发退休。
- New risk signals:
- none
- Advisory decision: continue

## Checkpoint Update

- Current todo: P5.2 首个导航集合切片已验收并交付；P5 总目标仍在进行
- Active slice: P5.2 导航集合收尾
- Completed todos:
- repeat 协议、真实导航绑定、样例与指南、架构基线和 ADR
- 47 项原生、434 项 GPUI（4 忽略）及协议/CLI/Core/脚本回归；生产 Clippy、定向格式、文档与 Aegis 检查
- macOS arm64 隔离试用包、ZIP 解压签名与启动器验证；未启动新预览
- Evidence refs:
- target/p5-collections-final
- target/Aether-Skins-P5.2-macOS-arm64.zip
- docs/aegis/work/2026-12-30-skin-navigation-collections/90-evidence.md
- Blocked on: none
- Next step: 后续扩展其余业务集合/容器，再推进完整画布和全窗口原版等权迁移；旧文件绘制/Shell 分别在 P5.4/P5.5 有证据后退休。
