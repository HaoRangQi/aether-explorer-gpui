# 十项追加反馈修复与 build 19 交付 - Evidence

2026-12-04 验收已完成，8 组 52 项原生、工作区及定向回归、默认包签名和实看证据见下方记录。交付提交 `bf6dacf` 已推送至 `design/ui-demo-review-20261202`，远端 HEAD 读回一致。SMB 的真实 NAS 认证、断连与网络兼容性尚未实测。

## EvidenceBundleDraft

- Artifact key: workspace-tests
- Type: command
- Source: cargo +1.99.1 test --workspace --locked --offline
- Summary: 2026-12-04 全工作区测试退出0；GPUI118与平台34通过，实际Trash文件/目录恢复通过；性能及两个真实终端场景按已有标记忽略。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: native-ui
- Type: native-ui
- Source: docs/evidence/ui-feedback.md
- Summary: 8组52项原生通过，通知/菜单Trash撤销/SMB隔离挂载/删除确认/预览/粘贴/结果/两种菜单，真实画面已实看。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: package
- Type: package
- Source: docs/evidence/ui-build19-package.json
- Summary: 默认build19 arm64 ad-hoc签名及plist通过，PID23940/window139994加载完成首页和菜单已实看；schema4/revision112完整设置保持，build18保留。
- Verifier: root
