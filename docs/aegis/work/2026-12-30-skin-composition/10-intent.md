# 皮肤区域组合与独立交付 - Intent

## TaskIntentDraft

- Requested outcome: 不改宿主即可装入第六套结构不同的皮肤，兼容已有包
- Goal: 不改宿主即可装入第六套结构不同的皮肤，兼容已有包
- Success evidence:
- 用同一个二进制加载外部包，核验宽窄布局、旧包、更新及重启恢复
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- 独立终端文件管理、执行皮肤脚本、Windows 实机验证
- Scope: aether-skin 协议、GPUI 组件、第三方示例和场景门禁
- Change kinds:
- architecture
- Risk hints:
- none

## BaselineReadSetHint

- 7030f63

## ImpactStatementDraft

- Compatibility boundary: 未声明 composition 的旧包沿用原布局；同 ID 更新仍遵守原有校验和启停规则。
- Affected layers:
- 文件模型、皮肤协议、应用设置和桌面界面
- Owners:
- aether-files、aether-skin、aether-core、aether-gpui
- Invariants:
- 插件只声明结构，浏览状态、授权和文件操作仍由宿主管理
- Non-goals:
- 独立终端文件管理、执行皮肤脚本、Windows 实机验证

These records are Method Pack drafts / hints, not authoritative runtime decisions.
