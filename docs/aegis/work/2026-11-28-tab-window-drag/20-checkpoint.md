# 检查点

> 历史交付快照（2026-11-28—29）。当前版本与剩余验收见[STATUS](../../../STATUS.md)。下文PID、窗口保持要求及“不提交”等授权边界只属于原任务时点；本切片实现已交付，系统输入缺口仍保留。

当前：实现、独立复核、自动回归、正常产品打包和启动完成。2026-11-28 23:58 启动无 visual-test 产品，PID 50796；实际窗口截图已检查，启动日志为空，沿用默认 profile。旧包和 SQLite backup 均保留。
已完成：目录/投影原子提交、CmdN 偏好、取消与源失效、单窗口复用、整窗失败恢复、10 标签溢出与自动滚动。workspace 168 项、Clippy 全目标全特性通过；bundle 标签20组、标准15组、打磨16组、缩放7组及独立进程读回1组通过。
未验收：真实鼠标出窗松手、标题栏事件、重叠层级、后台悬停置前、双屏不同缩放与全屏目标。Orca 原生辅助功能权限未授予，自动派发不替代这些证据。
下一步与所有者：/root 在原生输入权限和相应显示环境可用后补上述实机验收；保持当前窗口供用户查看，不再为回归关闭它。
证据入口：90-evidence.md、docs/evidence/tab-window-restart-report.md、tab-window-product-restart.json。
ResumeStateHint：代码位于 Downloads/Projects/aether-explorer/aether-explorer-gpui；保留当前默认 profile、旧包、原有缩放改动和未跟踪证据。
DriftCheckDraft：范围一致，旧 TabDrag/receive_tab_drop 和 chrome 标签分支已退休；原生未验收项单列，不扩大通过结论。

修复边界：entries/projection 的所有者是目录提交处，不能用每个渲染消费者的 get/skip 掩盖错误。PatchShape=fix owner；CanonicalOwner=Explorer directory/projection pipeline；UpwardDrillSignal=异步生产者提交非原子；Decision=fix owner。
复杂度检查：app.rs 已超过 1400 行，目录/投影已有一致职责；抽到 app/directory.rs，保留 public 调用和错误处理，不建立第二份浏览状态。普通 reproject 校验 Arc 身份，目录更新按最新 query/sort/group 重算后提交。
