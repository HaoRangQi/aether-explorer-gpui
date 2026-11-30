# 标签转移收尾

转移继续移动原 Tab，Windows 只拥有临时 DragSession，任务仍由 AppServices 持有。旧 TabDrag、receive_tab_drop、空源补收藏及 chrome 标签实现已退休。目录/投影错配修在生产者提交处，app/directory.rs 统一原子替换，没有给渲染消费者添加跳过坏索引的分支。

独立审查与加强后的 runner 暴露了目录配对、CmdN 偏好、整窗取消恢复及溢出标签可见性问题。修复后原始失败与最终通过报告一起保留。新测试必须确认实际目标、活动手势和状态变化，避免只验证调用没有报错。

架构对齐：符合 Explorer/Tab、Windows、AppServices 的现有所有权。决定记录在 docs/aegis/adr/implemented/architecture/2026-11-28-tab-window-transfer.md；README、DESIGN、F115/F116 已同步。手势/绘制/提交分别收拢到 views/tabs，目录管线从 app.rs 抽出；没有在大 app 文件内继续扩展手势机。

正常产品已编译、签名并启动，真实窗口可见，旧包和数据备份保留。自动派发覆盖通过；原生鼠标事件受辅助功能权限限制，双屏及全屏环境项继续待验。当前停止点是已启动可查看的产品，不将实机缺口记为通过。
