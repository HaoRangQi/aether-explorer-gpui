# 顶部设置与原版工具栏恢复 — 2026-11-28

## 当前实施计划

用户确认：侧栏顶部原新建文件夹位置改为醒目的设置入口，去掉重复设置行；地址输入原位替换面包屑；按原版上排路径/搜索、下排目录标题/常用功能/视图切换的布局恢复直接入口。沿用现有炭灰主题和真实服务。

基线：PRODUCT.md、DESIGN.md；原版 `src/components/explorer/ExplorerShell.tsx:316–645`；当前 chrome.rs、mod.rs、app.rs、file_actions.rs、operations.rs。原生 RED 已观察到 Cmd+L 增加一行并把搜索向下推。

1. 侧栏将现有设置操作移到顶部 filled 按钮；保留文件操作菜单中的新建文件夹。
2. 将工具栏渲染从已达799行的chrome.rs移至独立toolbar.rs，不新增后端状态机。上排40dp固定高度，输入与面包屑互斥，搜索固定于右侧；下排恢复现有服务的直接入口。
3. 地址编辑共用begin_path_edit，预填当前地址；Enter导航、Escape取消、失焦收起。
4. `cargo fmt -p aether-gpui -- --check`、`scripts/build-app.sh --debug`，签名验证后正常退出并启动最新包。实际native检查按钮、菜单、搜索、路径Enter/Escape与高度，保留用户预览。

TDD Route：light局部呈现；路径交互使用已观察的真实native RED及修改后的真实GREEN。不会为布局建立重复源码断言。现有文件操作仍经过prepare/确认，原安全和整体功能待办不在本slice关闭。

复杂度边界：chrome.rs保留标签/侧栏/状态栏，toolbar.rs只拥有工具栏呈现及其薄事件接线；文件操作执行仍归现有服务。ArchitectureReviewRequired=no（无数据/API/安全边界变化）；整体工程保持yes。

## 验收

待统一构建及实际native检查后补充。
