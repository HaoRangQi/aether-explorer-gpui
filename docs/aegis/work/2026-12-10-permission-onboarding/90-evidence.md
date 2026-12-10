# 首次启动权限引导 - Evidence

No evidence has been recorded yet.

## EvidenceBundleDraft

- Artifact key: permission-onboarding-ui
- Type: ui-smoke
- Source: /tmp/aether-permission-onboarding.EBZfGg/first.json; /tmp/aether-permission-onboarding.EBZfGg/reload.json
- Summary: 隔离 profile 首次启动提示出现并跳转到权限与诊断；第二次进程启动读取 true 后不再提示。两个场景均 PASS。
- Verifier: target/debug/aether-gpui --ui-smoke + JSON report
