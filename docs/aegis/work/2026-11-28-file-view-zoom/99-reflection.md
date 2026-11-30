# Reflection

2026-11-29：本轮的Otty问题停在平台事件契约层：打开目录会激活应用，却不保证恢复最小化窗口；目标应用的reopen负责恢复。实际Otty和独立原生fixture均区分了这两种事件，修复放在terminal派发分支，替换原来的仅开目录路径；普通Open With保持原职责。DeeperCause: no（本案所需标准reopen由Otty正常响应）。Confidence: B；未将受AX权限限制的真实鼠标按钮链路说成已验。

Complexity Delta：产品源码仅净增6行，无分支、配置、状态机、依赖或重试；测试fixture独立拥有自己的AppKit窗口，退出只终止该fixture。Architecture Review：canonical owner、目录安全传参、错误传播、既有扩展确认与会话边界均保持；没有新持久化owner。普通文件打开保留，不是待退役的终端fallback。无额外抽象或拆分需要。原生面板reentrancy修复与本问题不同根因，各自保有测试与决定记录。

Repair：自选终端先接收目标目录，再标准reopen；最小化两次均恢复、可见、激活。Retirement：终端仅发送目录的旧主路径已替换；不添加AppleScript/AX强制操纵窗口、Otty专用适配或第二实例。Residual：原生面板确认、真实鼠标跨窗拖拽仍未自动验收。正常包、签名、真实截图及默认profile读回已完成；本请求无待实施工作。

Settings与Store继续拥有偏好，文件视图只消费倍率。原有row_pitch、GridMetrics和Pane scroll anchor保持同一几何路径；只新增一个视口capture owner，避免内部滚轮先消费Command组合。app.rs没有新增业务状态，只清理visual-test分支两个unit let lint；Settings未跨800行，files.rs净增9行。新增规则、文件视口和设置UI分别位于有明确用途的小模块。

运行回归暴露的错误都来自runner目标/生命周期假设：普通滚轮应命中分栏实际列，菜单序号依赖当前选区，已关闭窗口不能再draw。依据实际bounds和截图修正runner，未新增产品fallback。收紧实体+键后同步使用Shift+=测试，防止裸=悄悄改变尺寸。

架构对齐：符合当前Settings/Store、Material控件、EntryKey和派生几何边界。ADR采用现有docs/aegis/adr的轻量决定记录；DESIGN、README、设置字段合同已同步。旧迁移60字段清单保留旧来源含义。完整历史迁移/安全验收未纳入本功能，未因本次回归通过而关闭。
