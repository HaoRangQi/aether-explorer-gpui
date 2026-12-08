# 六组灵感配色独立分类 - Evidence

当前修正版见 [build 36 检查](../../../evidence/plugin-platform/build36-checks.json)、[六组浅深实际点击](../../../evidence/plugin-platform/build36-inspiration-palettes.json)与[独立进程重启](../../../evidence/plugin-platform/build36-inspiration-palettes-reload.json)。[浅色](../../../evidence/plugin-platform/build36-inspiration-light-contact.png)与[深色](../../../evidence/plugin-platform/build36-inspiration-dark-contact.png)文件区按原图底色逐款实看，截图移开鼠标以展示选中背景。Core 368、GPUI 272、主题 5 场景／20 markers 与打包启动通过；未改变的工具栏与原生菜单复用 build 35 的 4 场景／28 markers。下方 build 35 条目保留历史：用户已否定当时的配色视觉，不代表当前配色验收。

## EvidenceBundleDraft

- Artifact key: build35-window
- Type: window-test
- Source: docs/evidence/plugin-platform/build35-ui.json
- Summary: 六组浅深真实应用、60色样像素、保存恢复与独立重启通过；旧24款冻结。 合并9场景48markers，实际卡片、浅深文件区和收纳菜单已实看。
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
