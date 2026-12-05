# 文件夹大小验证入口

<spec-entry category="quality" keywords="folder-size,evidence,architecture" date="2026-12-05" source="本轮测试命令及窗口场景；docs/evidence/folder-size.md">

[完整报告](../../../evidence/folder-size.md)记录实现、准确命令、519 项宿主回归、Windows 交叉检查、8 项窗口验收与截图。原始运行输出和失败记录位于 `docs/evidence/folder-size/`，由 evidence manifest 登记。

架构对齐：aligned。对照目录分片交付、entries/projection 配对提交、RequestKey 淘汰和现有 LoadingIndicator 合同，core 扫描器仍是唯一遍历 owner；粗算派生值进入 Pane 快照，详情临时状态由当前选区拥有。Enrichment 不释放目录读取责任，Replacement 优先；无新持久化 owner。

ADR 回填：skip。本次修复补齐现有统计能力的生产者到消费者接线，未替换目录交付或平台 owner；增量合同已写入[计划](../../plans/2026-12-05-folder-size.md)和根 DESIGN，不另建重复 ADR。

置信度 B：宿主运行、场景与跨目标编译有直接证据。Windows FileCompressionInfo 对照测试已编译，目标系统运行及 GPU/系统合成仍待 Windows 原生环境。依据当前源码、实际日志与续接摘要恢复进度，未读取旧 provider 会话。

</spec-entry>
