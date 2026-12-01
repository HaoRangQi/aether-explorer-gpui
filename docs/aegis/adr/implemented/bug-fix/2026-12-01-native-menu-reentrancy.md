# Agent Note: 原生菜单在主事件循环追踪并异步交付动作

Status: implemented

## Problem

2026-12-01 19:05的build8崩溃报告记录：标签栏右侧三点按钮在Explorer更新内同步调用NSMenu，嵌套事件循环调度250ms状态轮询，后者再次借用GPUI AppCell并SIGABRT。隔离点击回归同样在NSMenu追踪中重入键盘布局通知并崩溃。文件原生右键菜单使用相同同步入口。

把同步追踪直接移入GPUI异步任务只释放AppCell，任务仍在main dispatch queue中执行；嵌套菜单循环无法保证继续调度同一串行队列。异步边界必须同时释放界面借用和主队列执行帧。

## Decision

`aether-platform-macos/menu.rs`继续唯一拥有NSMenu结构、图标、target、原生追踪和选中ID。`popup_for_view`在准备时retain view/window/menu/target和定位，返回不借用调用参数的owned future。future建立oneshot并在主线程当前run loop注册一次性NSTimer，然后让出主队列。timer回调追踪原生菜单，仅写入target的ID；追踪结束后交付结果。

两个消费者共用既有`native_dialog_in`：等待期间不持有App、Window或Explorer借用，完成后通过原窗口句柄与弱实体派发。标签动作继续经过稳定Tab ID及原转移commit；文件动作继续经过原FileAction目录和验证。原窗口失效时句柄更新失败，不向其他窗口投递结果。

## Alternatives considered

- 直接在GPUI任务内同步追踪：改动最少，也消除了最初的AppCell借用，但仍占用main dispatch queue，隔离试验出现菜单停留期间任务无法完成，退役该路径。
- `cx.defer`后仍在App更新内追踪，或状态轮询忙时跳过：前者仍持有AppCell，后者只能遮住一个重入来源；实际RED还出现键盘布局通知重入。
- 在后台线程追踪：可以释放主队列，但AppKit菜单及view属于主线程，拒绝。
- 全部改成Material菜单：可避开NSMenu追踪，但改变既有系统菜单偏好和外观，超出本次缺陷修复范围。

## Consequences

同步popup返回值路径从两个消费者中移除，没有捕获panic、禁用动画或跳过后台工作的分支。菜单动作ID、结构、原Tab/任务所有权和数据库格式保持。代价是平台桥接持有一组原生对象和一个短期timer/oneshot，生命周期在菜单关闭后结束。

菜单回归使用本测试应用窗口的AppKit事件打开三点按钮、真正Escape取消，并在菜单停留超过250ms时执行GPUI更新；选择动作经过真实NSMenuItem target，测试只协助结束追踪。三点按钮不能混用不更新NSApplication.currentEvent的GPUI合成鼠标：NSMenu会消费旧原生事件。选择动作后也不能额外发送Escape，否则它可能进入正文清空选区。测试探针均受test-support限制，正常产品不包含。

本记录与[原生选择框重入](2026-11-29-native-picker-reentrancy.md)共享无AppCell借用约定，但菜单没有面板completion API，采用run-loop启动；不改写面板实现。与[标签转移](../architecture/2026-11-28-tab-window-transfer.md)、[打开方式](../feature/2026-11-30-open-with-submenu.md)部分重叠，仅约束原生菜单调用时序，原状态与动作owner保持。审计未发现需删除或替换的其他决策。

验证与未覆盖范围统一记录在[本轮证据](../../../work/2026-12-01-native-menu-reentrancy/90-evidence.md)。

## Baseline sync

本记录沿用项目Agent Note归档，保存两个消费者共享的异步API与主线程约束。直觉上的GPUI任务内追踪仍会阻塞同一串行主队列，未来回退会同时破坏标签及文件菜单的活性；真实比较过直接future、defer/轮询绕过、后台追踪及替换菜单组件。保留已执行的run-loop取舍与失败原因。

DESIGN.md已同步menu.rs唯一owner、无GPUI借用且不占主队列的生命周期不变量；STATUS和证据入口区分源码修复、QA候选与未更新的正常应用。既有picker异步契约仍有效，没有独立架构快照需复制，也无待退役同步菜单入口。架构对齐aligned。
