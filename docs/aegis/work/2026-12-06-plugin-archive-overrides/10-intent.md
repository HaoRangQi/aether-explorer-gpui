# 压缩插件与显式替代冲突机制 - Intent

## TaskIntentDraft

- Requested outcome: 在plugins分支交付真正由插件编码的压缩功能及可确认、可撤销、可验证的第三方替代与互斥机制，并以独立插件开发/实际应用回修问题
- Goal: 在plugins分支交付真正由插件编码的压缩功能及可确认、可撤销、可验证的第三方替代与互斥机制，并以独立插件开发/实际应用回修问题
- Success evidence:
- 公开合同审阅后RED→GREEN；SDK-only压缩和替代插件真实host/GPUI；手工与AI同一路由；文件事务/取消/恢复/跨窗口冲突；macOS签名包及精确清理
- Stop condition: 新公开合同先完成可审阅设计；审阅后实施与验收，权限或环境依赖独立记录；不声称穷尽全部问题
- Non-goals:
- Windows构建与VM、通用hook/中间件链、任意路径/网络/shell、插件管理其他插件、真实用户profile、push/merge
- Scope: manifest关系、Core仲裁/归档I/O、双WIT宿主与SDK、官方ZIP插件、GPUI和AI接线、独立开发验证、macOS交付与用户点名历史产物清理
- Change kinds:
- architecture
- Risk hints:
- 首次写入型插件合同、贡献替代撤销、审阅状态并发、旧执行API压缩语义迁移

## BaselineReadSetHint

- 237e33b
- docs/aegis/specs/2026-12-06-plugin-platform-design.md
- docs/aegis/adr/implemented/architecture/2026-12-06-plugin-platform.md
- docs/plugins/code-plugins.md

## ImpactStatementDraft

- Compatibility boundary: 旧七包不重建也继续运行；压缩签名兼容与provider缺失语义在设计中显式审阅；Windows全范围继续暂缓
- Affected layers:
- protocol/Core/Store/runtime/host/SDK/GPUI/AI/official distribution
- Owners:
- root
- Invariants:
- 文件身份/计划/事务/任务/历史/Store保持唯一owner；声明不是授权；不可静默抢占或回退；API0.1继续可用
- Non-goals:
- Windows构建与VM、通用hook/中间件链、任意路径/网络/shell、插件管理其他插件、真实用户profile、push/merge

These records are Method Pack drafts / hints, not authoritative runtime decisions.
