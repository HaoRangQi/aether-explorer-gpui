# 紧凑主题控件与雅色 2.0 - Intent

## TaskIntentDraft

- Requested outcome: 完成主题绑定与定时控件布局、雅色2.0及最新 build62 实机预览验收
- Goal: 保留浅深快照绑定与配色所见所得，交付紧凑可读设置、时间选择器、独立且对比度合格的雅色2.0，并启动最新本机 App。
- Success evidence:
- Core/GPUI/Workspace回归通过；真实GPUI runner检查宽窄布局、保存/取消/定时跨午夜、配色切换与进程重启；release包与签名/ZIP检查通过；build62在真实profile启动并设置页可读。
- Stop condition: done: 产品合同与测试通过且build62已正常启动真实profile；blocked: 仅启动操作遇到screen_locked或必要权限拒绝；needs-verification: 产物、测试或profile读回缺证；scope-exceeded: 需要清理或修改非本任务数据。
- Non-goals:
- Do not alter/upgrade the original Elegance package, profile data unrelated to theme settings, formal signing/release, or pinyin.
- Scope: 外观主题与颜色设置顺序/密度，Material TimePicker，独立official.chinese-elegance-v2包，跨平台打包清单，语言文案，测试、文档与build62本机交付。
- Change kinds:
- feature
- Risk hints:
- 主题配色包是随应用身份/discovery/update合同；配色表面和文字对比必须实际数值验证；不得覆盖原版或其他 profile 设置。

## BaselineReadSetHint

- plugins@4d414bb, docs/aegis/adr/implemented/architecture/2026-12-13-theme-bindings.md, docs/aegis/plans/2026-12-13-theme-controls-elegance-v2.md, DESIGN.md

## ImpactStatementDraft

- Compatibility boundary: Add unique official.chinese-elegance-v2 package; preserve old package IDs, existing user profile values and Windows/macOS packaging.
- Affected layers:
- Theme package discovery/distribution, appearance settings UI, Material dialog, translations, persistence and release artifact.
- Owners:
- Settings owns values; ThemeRegistry owns installed packages and active palette; TimePicker draft belongs to appearance dialog.
- Invariants:
- Old official.chinese-elegance package and user bindings remain unmodified unless explicitly selected; confirmed time uses existing settings validation; cancellation does not persist.
- Non-goals:
- Do not alter/upgrade the original Elegance package, profile data unrelated to theme settings, formal signing/release, or pinyin.

These records are Method Pack drafts / hints, not authoritative runtime decisions.
