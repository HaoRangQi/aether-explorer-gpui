# 访达服务插件 - Intent

## TaskIntentDraft

- Requested outcome: 做一个官方插件：启用后在设置中出现开关，打开开关即把“在 Aether 中显示”加入 Finder 的服务菜单，关闭即移除
- Goal: 做一个官方插件：启用后在设置中出现开关，打开开关即把“在 Aether 中显示”加入 Finder 的服务菜单，关闭即移除
- Success evidence:
- 插件安装/启用状态、设置开关、~/Library/Services 服务包安装与移除、pbs 注册、真实服务调用唤回 Aether、签名包与原 profile 重启均通过
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- Finder Sync 扩展、第三方插件自带原生二进制、Windows 实现
- Scope: 官方 Finder 服务插件、原生服务包安装/刷新、aether:// 回传、设置开关、构建与 macOS 交付
- Change kinds:
- feature
- Risk hints:
- pbs 刷新与冷启动

## BaselineReadSetHint

- packaging/macos/Info.plist
- docs/finder-services-feasibility.md

## ImpactStatementDraft

- Compatibility boundary: macOS only；Windows、外部系统权限与现有插件包不变；服务包由宿主签名，不接收第三方原生代码
- Affected layers:
- none
- Owners:
- root
- Invariants:
- 插件开关只控制系统服务包；不改变现有文件操作、主题与插件授权
- Non-goals:
- Finder Sync 扩展、第三方插件自带原生二进制、Windows 实现

These records are Method Pack drafts / hints, not authoritative runtime decisions.
