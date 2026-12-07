# 壁纸独立开关 - Intent

## TaskIntentDraft

- Requested outcome: 关闭壁纸显示但保留已选图片与参数，重新开启恢复
- Goal: 关闭壁纸显示但保留已选图片与参数，重新开启恢复
- Success evidence:
- Settings 与工作台回归、真实开关点击与像素、折射资源撤销、独立重启恢复、签名 macOS 包启动
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- 不改图像分辨率、公共AI字段或插件执行合同
- Scope: Settings、工作台、现有壁纸加载和玻璃仲裁、外观开关、真实Window与macOS打包启动
- Change kinds:
- feature
- Risk hints:
- none

## BaselineReadSetHint

- docs/aegis/adr/implemented/architecture/2026-12-05-wallpaper-glass-port.md
- crates/aether-core/src/storage/settings_io.rs
- crates/aether-gpui/src/views/settings/presentation.rs

## ImpactStatementDraft

- Compatibility boundary: 旧profile缺字段默认true；原生玻璃不依赖应用壁纸；Windows仍暂缓
- Affected layers:
- Core Settings／Workbench 与现有 Explorer 壁纸加载／玻璃仲裁／设置展示
- Owners:
- Settings持久行/Explorer::load_wallpaper/configured_glass
- Invariants:
- wallpaperUrl和wallpaperBlur不被开关改写
- Non-goals:
- 不改图像分辨率、公共AI字段或插件执行合同

These records are Method Pack drafts / hints, not authoritative runtime decisions.
