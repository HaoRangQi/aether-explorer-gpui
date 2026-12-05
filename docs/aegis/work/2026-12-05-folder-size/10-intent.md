# 文件夹大小修复意图

用户要求列表快速粗算、详情精确计算，并在详情等待期间显示动画 logo。范围是当前 `HaoRangQi/Windows`，基线 `0737122`；玻璃移植及研究归档保留，之前暂停的 Windows 审查和 AI CI fixture 不在本次范围。

基线读取：`DESIGN.md`、目录交付与配对提交 ADR、core 目录统计、Pane/ProjectionQueue、预览 UI、文件访问诊断/通知/LoadingIndicator 模式。根因与文件责任见[计划](../../plans/2026-12-05-folder-size.md)。TDD Route 为 strict，ArchitectureReviewRequired 为 yes。

修改 core 统计合同、Pane 派生快照和详情请求状态；不增加数据库、另一套遍历器、另一套文件操作执行器或持续统计服务。原来只有 5 个未跟踪的 `.DS_Store` 文件，本次不处理。
