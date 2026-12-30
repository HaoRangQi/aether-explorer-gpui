# 声明式皮肤组件树 - Intent

## TaskIntentDraft

- Requested outcome: 皮肤作者通过单个 JSON 自由组合原生组件、按钮和动态信息，无须修改核心。
- Goal: 皮肤作者通过单个 JSON 自由组合原生组件、按钮和动态信息，无须修改核心。
- Success evidence:
- 同一个构建预览第三方树，点击组件触发真实操作；改树、切换断点、无效回退和重启验证。
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- 终端文件管理、任意脚本或 Windows 实机验收
- Scope: aether-skin、GPUI、第三方样包、自动化验收与文档
- Change kinds:
- architecture
- Risk hints:
- none

## BaselineReadSetHint

- e6929c4

## ImpactStatementDraft

- Compatibility boundary: 旧布局与区域停靠保持原行为
- Affected layers:
- 展示协议、桌面渲染、作者工具与验收
- Owners:
- aether-skin、aether-gpui
- Invariants:
- 宿主拥有文件状态和命令；皮肤不执行代码
- Non-goals:
- 终端文件管理、任意脚本或 Windows 实机验收

These records are Method Pack drafts / hints, not authoritative runtime decisions.
