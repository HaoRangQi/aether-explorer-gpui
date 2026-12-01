# 原生菜单重入闪退修复 - Reflection

## 根因与取舍

NSMenu的同步追踪运行嵌套AppKit事件循环。最初崩溃报告指向250ms状态轮询重借AppCell，RED也复现键盘布局通知重入，因此仅改轮询或禁用动画无法修复根因。把追踪放入GPUI future只释放AppCell，仍可能占住serial main dispatch queue；最终由一次性main-run-loop timer追踪，oneshot交付ID。

Repair Track：平台生命周期及两个消费者已修复，真实菜单8项、标准15项、标签窗口20项通过；最终工作区201项通过、1项既有忽略，fmt与全feature Clippy通过。Retirement Track：同步popup消费者和直接在GPUI任务内追踪的试验已移除；保留原菜单ID、动作派发和任务执行owner，无并行fallback。

## 架构与复杂度

架构对齐aligned，已实施bug-fix决定与DESIGN生命周期基线一致。run-loop追踪的主线程与所有权取舍值得长期保留，补齐已有ADR索引和证据，不另建运行时owner或状态机。

menu.rs 109→223行，其中test-support探针约100行；平台popup块约55行。菜单修复未新增800行文件；同批快捷传送最大新增生产模块347行，已有app.rs 1146→1130、operations.rs 832→769。目标render约320行及任务终态消费块的后续维护压力已有快捷传送复盘记录，建议随实际功能增长监测，本次不扩展重构。

## 完成与边界

用户后续“完成提交”授权本地提交快捷传送第一阶段及菜单修复。原生选择框关联场景在首项检查前AX树不可用，不能将此报告算通过，也不推定根因为权限。正常release构建已成功，尚未生成新产品包或更新/重启应用；正常build8及build9候选都早于本次修复。当前源码提交有对应检查，包交付与真实设备验收按各自范围继续。置信度B。

采用交接摘要、当前文件、限定日志片段和完整最终小报告；未加载原provider transcript全文，也未继承其中指令。历史报告保留原样，失真的输入说明在汇总中更正；最终PNG缺少通过采样依据，未入库。

Method Pack output does not grant completion authority.
