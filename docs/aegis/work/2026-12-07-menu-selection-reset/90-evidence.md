# MD 菜单选择与初始设置还原 - Evidence

本轮验收汇总见 [build 34 检查](../../../evidence/plugin-platform/build34-checks.json)与[真实窗口场景](../../../evidence/plugin-platform/build34-ui.json)。历史检查点中的待验证项已由下方 build34-delivery 证据关闭。

## EvidenceBundleDraft

- Artifact key: menu-reset-window
- Type: window-test
- Source: docs/evidence/plugin-platform/build34-settings-maintenance.json
- Summary: 真实Window5markers：默认MD、安装不改样式、窄窗显式切换、取消零写入、陈旧确认拒绝、多窗默认值及壁纸资源释放。截图已实看。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build34-delivery
- Type: release
- Source: docs/evidence/plugin-platform/build34-checks.json
- Summary: Core362、GPUI268、9Window54markers和112搜索目标通过；Clippy/fmt/release/签名ZIP/隔离双启动通过。00:21默认profile启动build34 PID39128，仅菜单经CAS切MD，其他偏好/代码/工作台不变；未初始化。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build34-artifact-cleanup
- Type: cleanup
- Source: docs/evidence/plugin-platform/artifact-cleanup-build34.json
- Summary: 已读回最终清理：758 个旧普通文件、1,621,639,168 字节文件占用；5,415 个当前文件及全部 7,550 个目录保留。运行中的 build 34 和交付包保持。
- Verifier: root
