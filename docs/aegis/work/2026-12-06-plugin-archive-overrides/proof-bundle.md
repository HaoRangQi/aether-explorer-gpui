# Proof Bundle - 2026-12-06-plugin-archive-overrides

## Method Pack Boundary

This proof bundle is an advisory Aegis Method Pack record. It does not determine evidence sufficiency, produce authoritative `GateDecision`, or grant `completion authority`.

## Task Intent

- Requested outcome: 在plugins分支交付真正由插件编码的压缩功能及可确认、可撤销、可验证的第三方替代与互斥机制，并以独立插件开发/实际应用回修问题
- Scope: manifest关系、Core仲裁/归档I/O、双WIT宿主与SDK、官方ZIP插件、GPUI和AI接线、独立开发验证、macOS交付与用户点名历史产物清理

## Impact

- Compatibility boundary: 旧七包不重建也继续运行；压缩签名兼容与provider缺失语义在设计中显式审阅；Windows全范围继续暂缓
- Non-goals:
- Windows构建与VM、通用hook/中间件链、任意路径/网络/shell、插件管理其他插件、真实用户profile、push/merge

## Evidence Bundle Refs

- docs/aegis/work/2026-12-06-plugin-archive-overrides/evidence-bundle-draft-build25-delivery.json
- docs/aegis/work/2026-12-06-plugin-archive-overrides/evidence-bundle-draft-core-runtime.json
- docs/aegis/work/2026-12-06-plugin-archive-overrides/evidence-bundle-draft-external-sdk.json
- docs/aegis/work/2026-12-06-plugin-archive-overrides/evidence-bundle-draft-gpui-and-workspace.json

## Drift Check

- Scope status: 功能和开发应用闭环按原范围完成，仅macOS；未扩通用hook、任意路径写入或新任务/历史owner
- Compatibility status: 签名helper运行未经重建的七API0.1包通过；0.2独立world；schema7与旧writer屏障回归通过
- Retirement status: 生产Core ZipWriter和无provider隐式压缩已退役；build24 ZIP已删；最新成功图复核无过期根产物；保留API0.1兼容world
- Advisory decision: continue
