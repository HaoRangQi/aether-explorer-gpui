# 设置快速搜索与定位跳转 - Evidence

## EvidenceBundleDraft

- Artifact key: window-red
- Type: window-test
- Source: /tmp/aether-build33-settings-search-anchor-red.json
- Summary: 真实Window显示首次分类定位会在父滚动区布局完成前丢失；另一次Escape RED保留。目录单测5项通过，不当作UI完成。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: window-green
- Type: window-test
- Source: /tmp/aether-build33-settings-search.json
- Summary: 13个实际Window markers通过；110个可用目录目标逐项可视且零设置写入；覆盖Escape、录制退出、滚轮、窄窗和CmdF。lib268与Clippy通过，新增键盘回绕断言待最后场景。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: final-window-green
- Type: window-test
- Source: /tmp/aether-build33-settings-search.json
- Summary: 搜索13markers和110真实入口逐项通过，含回绕、滚轮、Escape、零Settings写入。控件8markers通过，先前43%滑块失败完整重跑未复现，保留几何诊断而未改生产滑块。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build33-delivery
- Type: release
- Source: docs/evidence/plugin-platform/build33-checks.json
- Summary: lib268、7Window62markers、110真实目标零写入、Clippy/fmt/release与签名448项ZIP全部通过；隔离两次启动后22:19沿原profile启动build33 PID49792，设置/插件/工作台保持。
- Verifier: root
