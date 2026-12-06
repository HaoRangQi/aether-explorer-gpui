# 压缩插件与显式替代冲突机制 - Evidence

当前持久证据由 [build 25 开发记录](../../../evidence/plugin-platform/build25-development.json)及[验收入口](../../../evidence/plugin-platform.md)索引。下列前序 `/tmp` 路径是当时的直接证据来源；最终包、关键日志、RED／GREEN、UI 报告及代表截图已复制到 `docs/evidence/plugin-platform/`。

## EvidenceBundleDraft

- Artifact key: core-runtime
- Type: tests
- Source: /tmp/aether-archive-core-integrated-green.log
- Summary: Core archive23/race13、AI6通过；成员压缩流隐藏尾数据和重入session两反例先RED后GREEN，独立spec/quality复审PASS
- Verifier: root

## EvidenceBundleDraft

- Artifact key: external-sdk
- Type: integration
- Source: /tmp/aether-external-plugins-20261206-XZ4ta7/evidence.json
- Summary: 仓库外SDK-only Stored ZIP和FNV准确替代，三版本11算法tests、5真实Host/Runtime事务E2E通过；CLI inspect遗漏已回修并5testsGREEN
- Verifier: root

## EvidenceBundleDraft

- Artifact key: gpui-and-workspace
- Type: integration
- Source: /tmp/aether-build25-archive-complete-ui.json
- Summary: GPUI主场景9组完整通过；workspace730/0/25；SDK archive与GPUI补充296/0/1；all-features Clippy通过。剩余新包内组件和独立重启
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build25-delivery
- Type: integration
- Source: docs/evidence/plugin-platform/build25-development.json
- Summary: build25八官方包/主题、730工作区/296补充/38 UI markers/29签名helper全部通过，含未重建七旧包；新ZIP/签名/schema7独立重启和安全逐文件清理通过，系统外部AX仍拒绝
- Verifier: root
