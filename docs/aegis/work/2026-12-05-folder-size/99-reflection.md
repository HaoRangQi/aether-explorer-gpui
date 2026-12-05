# 预算、异步状态与验收经验

<spec-entry category="learning" keywords="folder-size,budget,cancellation,verification" date="2026-12-05" source="core pending 预算失败回归；folder-size 窗口场景；crates/aether-core/src/fs/mod.rs">

限制待扫描目录必须在入栈处检查。出栈后再判断 pending 长度可能让超限队列继续跑完，甚至错误宣称精确。粗算只承诺可读内容的下界；详情无预算遍历仍需保留无法读取的部分状态。Windows 逻辑长度不能充当磁盘分配值，必须查询平台句柄属性。

统计结果与列表投影需要作为一对快照提交；不能直接在已显示 entries 上逐项写入。详情还需独立请求代数，避免选区 A → B → A 时接纳首轮 A 的迟到结果。

静态窗口测试的状态等待不会自动推进 render。复用现有 draw/simulate_next_frame 后，动画可以按实际 scene 像素比较；不能据此声称原生 VSync 通过。关闭面板后文件焦点条件不再满足，测试应通过可见工具栏入口重开，不借本任务放宽快捷键焦点边界。失败 JSON 均按原因保留。

清理时发现前轮仅恢复二进制的 target 缺少 CACHEDIR.TAG，Cargo 因此拒绝 clean。检查目录确属本轮 Cargo 输出后补回标准所有权标记，再由 Cargo 清理；最终恢复二进制时一同保留标记，避免下轮重复此问题。

</spec-entry>
