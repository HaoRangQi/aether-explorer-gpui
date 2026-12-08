# 工具栏收纳与常驻更多入口 - Evidence

当前交付为 [build 36](../../../evidence/plugin-platform/build36-checks.json)，已于 12:44 沿原 profile 启动 PID 42496。工具栏生产代码未被六组配色的数据修正改变，继续使用 build 35 的[真实交互](../../../evidence/plugin-platform/build35-toolbar-layout.json)、[独立重启](../../../evidence/plugin-platform/build35-toolbar-layout-reload.json)、[tooltip](../../../evidence/plugin-platform/build35-tooltips.json)与[原生菜单](../../../evidence/plugin-platform/build35-native-experience.json)，合计 4 场景／28 markers；未重复计为本轮新跑。[设置说明](../../../evidence/plugin-platform/build35-toolbar-settings.png)及[全部工具收纳](../../../evidence/plugin-platform/build35-toolbar-more-all-tools.png)已实看。build 35 的配色视觉被用户否定，当前配色采用 build 36 的独立证据。

## EvidenceBundleDraft

- Artifact key: build35-window
- Type: window-test
- Source: docs/evidence/plugin-platform/build35-ui.json
- Summary: 关闭13项按序收纳，More常驻；原动作、多窗、快捷键及独立重启通过。 合并9场景48markers，实际卡片、浅深文件区和收纳菜单已实看。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build35-delivery
- Type: release
- Source: docs/evidence/plugin-platform/build35-checks.json
- Summary: Core368、GPUI272、Clippy/fmt/default release通过；448项ZIP CRC、110普通文件比对、签名隔离双启动通过；12:24原profile启动PID12092，Settings/代码Registry/工作台逐字不变。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build36-delivery
- Type: release
- Source: docs/evidence/plugin-platform/build36-user-startup.json
- Summary: build36于12:44沿原profile启动PID42496；完整设置/代码Registry/工作台保持。中国色0.4.1按原图底色修正；签名、448项ZIP CRC、110普通文件比对与隔离双启动通过，默认release复用build35。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: build36-window
- Type: window-test
- Source: docs/evidence/plugin-platform/build36-ui.json
- Summary: build36六款浅深与卡片对照原图实看，移开鼠标显示选中背景；5个主题场景20 markers通过。原工具栏/tooltip/原生菜单4场景28 markers沿用build35，合计9场景48 markers并标明来源。旧24款与30源色样保持。
- Verifier: root
