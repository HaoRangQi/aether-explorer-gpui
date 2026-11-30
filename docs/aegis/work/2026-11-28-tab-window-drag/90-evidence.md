# 证据

- `cargo test --workspace --locked`：168 passed，0 failed；`docs/evidence/tab-window-workspace-final.log`。
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`：exit 0；`tab-window-clippy-final2.log`。
- 最终源码的 `cargo fmt --all -- --check` 和无 visual-test 的 `cargo build --locked -p aether-gpui`：本次均 exit 0；`tab-window-product-fmt.log`、`tab-window-product-build.log`。
- 最终加强版标签场景：`tab-window-overflow-final.json`，20组通过，包含实际新建10标签、活动拖拽、插入指示、边缘滚动、主题和 Reduce Motion。
- 签名 acceptance bundle：`tab-window-bundle-tab-windows.json` 20组、`tab-window-bundle-standard.json` 15组、`tab-window-bundle-polish-final.json` 16组、`tab-window-bundle-zoom-final.json` 7组、`tab-window-bundle-zoom-reload-final.json` 1组，全部 passed。runner 使用 GPUI 事件派发和隔离 profile。
- RED→GREEN：短目录替换导致 entries/projection 错配（pair-red→pair-green）；CmdN 忽略偏好（policy-red→final）；整窗目标变成 modal 时位置未恢复（edge-red3→final）；溢出新标签不可见（strengthened→overflow-final）。原始失败证据均保留。
- 独立窄复核确认目录原子提交与 CmdN 策略问题关闭，未发现新增 P1 或打包阻塞。
- 正常产品：ad-hoc 签名后 `codesign --verify --deep --strict` exit 0，SQLite backup 经 quick_check=ok。旧包保留后换入并启动 PID50796；真实窗口1200宽可见，启动日志为空，截图已人工查看。记录见 `tab-window-product-package.json`、`tab-window-product-restart.json`、`tab-window-product-windows.json`、`tab-window-product-native.png`。

原生环境缺口：`tab-window-native-permission-final.json` 记录 Orca Accessibility 未授予，截图权限可用。真实鼠标出窗松手、标题栏事件、遮挡层级、后台悬停置前、混合 DPI/双屏及全屏目标仍未验收。下一责任人为 /root，条件是原生输入权限和相应显示环境可用。

本次只重新构建、签名和启动正常产品，复用仍适用于同一候选的已通过回归；未修改实现，也未重复跑整套测试。当前停止状态：用户要求的重启已完成，原生交互验收保留待办。

工作记录检查：Aegis workspace check 通过；决定记录 tree/format/archive 三项校验通过。proof bundle 命令因该工作目录起初只有 Markdown、缺少 task-intent-draft.json 而未生成；这是方法记录格式缺口，不影响已运行的产品和原始回归证据。/root 后续续接原生验收时补齐机器 sidecar，再生成 proof bundle。
