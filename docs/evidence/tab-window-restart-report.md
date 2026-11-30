# 最新正常产品已启动

2026-11-28 23:58 将最新标签拆窗/窗口合并及既有三模式缩放编入正常产品，沿用默认 profile。当前 PID 为 50796；实际1200宽原生窗口可见，截图已检查，启动日志为空。

- 应用：本地`dist/Aether Explorer GPUI.app`（不入库）
- 实际窗口：[tab-window-product-native.png](tab-window-product-native.png)
- 打包与重启：[package](tab-window-product-package.json)、[restart](tab-window-product-restart.json)、[windows](tab-window-product-windows.json)
- 本次构建：`cargo build --locked -p aether-gpui`，无 visual-test；fmt、构建及 codesign 验证均 exit 0。
- 同一候选已通过：workspace168项、Clippy全目标全特性；标签20组、标准15组、打磨16组、缩放7组及独立进程读回1组。

旧包保留在 `dist/Aether Explorer GPUI - before tab windows 20261128-235841.app`；SQLite backup 为 `dist/profile-before-tab-windows-20261128-235841.sqlite3`，quick_check=ok。回退应用时正常退出当前产品，将当前包另存，再将旧包移回正式路径；本次无数据库协议变更，无需主动覆盖当前数据。

尚未实机验收：真实鼠标出窗松手、标题栏拖入、重叠窗口命中、后台悬停置前、双屏不同缩放及全屏目标。最近原生环境检查显示 Orca Accessibility 未授权；自动事件派发不能确认这些系统行为。原生权限及显示环境可用后由 /root 补验；当前窗口保持运行供用户查看。
