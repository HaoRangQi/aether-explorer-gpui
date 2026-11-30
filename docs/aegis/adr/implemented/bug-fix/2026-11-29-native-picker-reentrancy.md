# Agent Note: 原生文件选择框退出 GPUI 同步监听器

Status: implemented

## Problem

2026-11-29 21:30:22 的 macOS 崩溃报告记录：终端自选按钮在Explorer实体更新中调用NSOpenPanel.runModal，嵌套主事件循环调度RippleState.release，后者再次借用GPUI AppCell，触发Rust panic和SIGABRT。同一同步封装用于打开方式、导入导出、选择目录、壁纸与脚本。

## Decision

platform dialogs继续唯一拥有面板配置、筛选、多选、初始目录、响应读取和取消语义；使用AppKit completion handler和oneshot交付结果，不启动嵌套runModal循环。存在本应用keyWindow时附着为sheet，否则使用异步独立面板。Explorer的native_dialog/native_dialog_in在不持有实体或窗口借用时等待，只在结果到达后更新仍存活的owner。窗口关闭后不写入失效界面。所有现有消费者迁移，退役全部同步runModal路径，不禁用按钮动画、不捕获并忽略panic。

## Alternatives considered

- 在按钮上关闭波纹或延迟一帧后仍同步弹窗：未消除其它主线程任务重入，拒绝。
- 后台线程运行AppKit：违反主线程要求，拒绝。
- 仅换成GPUI通用路径选择器：现有接口不能保留应用/JSON/图片等筛选，拒绝。

## Consequences

仅打开或取消面板不会修改设置；确认后的路径继续使用Settings与现有操作预览/持久化。无数据库迁移。visual-test特性提供面板存在/取消观察，仅用于隔离原生回归，不进入正常产品。自动化覆盖真实终端按钮、反复打开/取消，以及目录、多选文件、保存面板取消。macOS远程面板没有可用的NSWindow默认按钮；不把测试辅助函数伪造确认响应算为真实选择验收。
