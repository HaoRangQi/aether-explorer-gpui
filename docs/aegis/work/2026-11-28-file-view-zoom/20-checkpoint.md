# Checkpoint

> 历史交付快照（2026-11-28—29）。当前版本与剩余验收见[STATUS](../../../STATUS.md)。下文PID、窗口保持要求及“不提交”等授权边界只属于原任务时点；本切片实现已交付，系统输入缺口仍保留。

状态：本轮修复已进入签名正常产品包，默认profile已启动，实际窗口已查看。网格50%下限、分栏拖宽、滚动条区域悬停、弹窗排版、原生面板异步化、自选终端名称和Otty最小化恢复均已完成实现与对应回归。

## 当前接续点（2026-11-29）

- 实际 repo 是 `/Users/macos/Downloads/Projects/aether-explorer/aether-explorer-gpui`，`feat/tab-window-drag`；保留全部既有未提交修改，不提交/推送。历史 transcript 仅作参考，未修改。
- `native-picker-name-final.json` 与 `layout-final.json` 均 passed=true；后者覆盖Miller真实拖动/松手保存、侧栏行悬停滚动条、Open With长路径及窄窗口相邻弹窗。原生确认选择尚未自动化，不以取消覆盖冒充。
- Otty 1.6.5 原 PID72370 / window37886：旧调用打开目录后active=true而onscreen=false，独立应用reopen后同窗口onscreen=true、tab_count不变。新派发仍在terminal/extension平台owner，普通Open With不变。
- 新增 `tests/terminal_reopen.rs` 和自有 AppKit fixture，真实派发连续两次从最小化恢复、可见、激活和目录传递GREEN。RED/GREEN日志 `/tmp/aether-terminal-reopen-{red,green}.log`。修复无 Otty特判、无新权限、无新实例。
- 正常产品 `dist/Aether Explorer GPUI.app` 已构建、签名验证通过，非visual-test；PID54356，window114196 onscreen=true；启动日志无错误。截图 `docs/evidence/terminal-reopen-product-native.png` 已实际查看。旧Tauri `com.aether.explorer` PID62263未操作。
- 最终 fmt、workspace169passed/0failed、Clippy `-D warnings` 通过。1项ignored是单独显式跑GREEN的原生终端fixture。`zoom-floor-final.json` 7组与独立进程 `zoom-floor-reload-final.json` 均 passed=true。
- 旧包和一致SQLite备份路径记录于 `terminal-reopen-product-package.json`。Core Settings API仅将gridZoom70→60，revision56→57；正常产品启动后读回Otty路径、grid60/list70/column70，见 `terminal-reopen-product-restart.json`。基础网格180×180、columnWidth280及其余设置保持。
- 无待实施步骤；等待用户反馈。真实鼠标跨窗拖拽与原生面板确认选择仍未自动化，不以本次回归替代。

ArchitectureReviewRequired: yes。TDD strict。Repair: terminal平台派发补标准reopen；Retirement: 自选终端仅开目录的旧路径已替换，普通Open With保留独立语义。Residual: Orca AX读取返回权限错误（权限清单却显示granted）；不绕过AX控制。原生fixture和WindowServer只读可见性元数据可验证当前问题，真实鼠标跨窗拖拽仍未验收。

## 请求与决策

请求：用户反馈网格卡片还可更小，并补充Miller分隔线可拖动加宽、滚动条应在所属视口悬停时出现、Open With对话框横向溢出；要求对相邻布局自查修正。

初始事实：默认profile的 `gridZoom=70`，为原下限；`gridWidth=180`、`gridHeight=180`。缩放spec原来让三个模式共用70–200下限。

决定：只将gridZoom下限扩到50，步进仍为10；list/column仍为70。当前profile通过Settings API从70调到60。resize复用共同columnWidth，只在松手提交；scrollbar以passive viewport hitbox避开子控件遮断父hover；Open With继续原MaterialDialog owner；所有原生panel以completion-handler future退出GPUI借用期。无新DB schema或第二套持久化owner。
