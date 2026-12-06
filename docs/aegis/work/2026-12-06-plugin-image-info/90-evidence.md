# 图像信息插件与真实输入开发回验 - Evidence

当前完成证据入口为 `docs/evidence/plugin-platform/build24-development.json`，包括本轮命令、真实 UI、签名包内组件、独立重启和清理结果。以下按执行顺序保留 RED、GREEN 和最终交付证据；早期“待运行”是当时状态，以最后一项和完成检查点为准。

## EvidenceBundleDraft

- Artifact key: csv-bom-red-green
- Type: regression
- Source: /tmp/aether-build24-csv-green.log
- Summary: 旧真实组件拒绝BOM quoted header；单字节反例揭示下游首块假设；统一入口规范后12parser+4real Component通过
- Verifier: cargo tests与签名build23真实helper

## EvidenceBundleDraft

- Artifact key: ui-red-and-cleanup-readback
- Type: test
- Source: /tmp/aether-build24-mid-cleanup.json；/tmp/aether-build24-header-red.json；/tmp/aether-build24-bundled-version-red.log；/tmp/aether-build24-gpui-tests.jsonl
- Summary: 精确清理已成功读回；标题宽度和旧版本目录入口真实RED；最小修复后GPUI244tests通过，真实UI待运行
- Verifier: root

## EvidenceBundleDraft

- Artifact key: final-ui-and-regression
- Type: test
- Source: docs/evidence/plugin-platform/official-ui.json；/tmp/aether-build24-final-workspace-tests.jsonl；/tmp/aether-build24-final-clippy.jsonl
- Summary: 实际UI七场景90.757s通过，图片标题和随附版本入口画面已查看；workspace660/0/16与全workspace/feature Clippy通过
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build24-package-and-cleanup
- Type: integration
- Source: docs/evidence/plugin-platform/build24-development.json；docs/evidence/plugin-platform/build24-bundled-tests.json；docs/evidence/plugin-platform/macos-package.json；docs/evidence/plugin-platform/package-startup.json；docs/evidence/plugin-platform/artifact-cleanup-build24.json
- Summary: build24默认release/ad-hoc/JIT/arm64与427entries ZIP通过；18真实组件与12CSVnative通过；隔离独立进程重启/schema6/integrity通过；最终3427文件4.92GiB精确清理结果已读回，5624当前文件与6050目录保留，旧build23ZIP退役
- Verifier: root
