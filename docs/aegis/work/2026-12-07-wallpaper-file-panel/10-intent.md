# 文件区壁纸连续显示 - Intent

## TaskIntentDraft

- Requested outcome: 文件区壁纸可见，模糊 0 无默认底色，随模糊增加底色；玻璃不透明度作为上限，显式 alpha 优先。
- Goal: 文件区壁纸可见，模糊 0 无默认底色，随模糊增加底色；玻璃不透明度作为上限，显式 alpha 优先。
- Success evidence:
- 实际 Window RED 与 GREEN，三视图浅深、RGBA、无壁纸和玻璃 0／50／100 验证。
- 模糊 0 原图像素、50／100 底色增加和回零恢复；当前壁纸隔离截图、指南、build 31 签名启动且保持设置。
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- Windows、外部AX权限、原生玻璃引擎、壁纸缓存分辨率
- Scope: GPUI面板背景解析、根壁纸与玻璃Backdrop混色、操作指南和定向Window回归；macOS build31交付
- Change kinds:
- bug-fix
- Risk hints:
- medium

## BaselineReadSetHint

- docs/aegis/adr/implemented/architecture/2026-12-05-wallpaper-glass-port.md
- docs/aegis/plans/2026-12-05-appearance-transparency.md
- DESIGN.md

## ImpactStatementDraft

- Compatibility boundary: 普通壁纸默认去掉额外面板遮挡；壁纸玻璃只扩展现有中部槽；不改持久化schema、不自动改用户颜色或插件选择
- Affected layers:
- GPUI appearance and existing glass renderer
- Owners:
- root
- Invariants:
- Settings与GlassState保持唯一owner；显式RGBA、减少透明度/高对比度、无壁纸/失效回退保持
- Non-goals:
- Windows、外部AX权限、原生玻璃引擎、壁纸缓存分辨率

These records are Method Pack drafts / hints, not authoritative runtime decisions.
