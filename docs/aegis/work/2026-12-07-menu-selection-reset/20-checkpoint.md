# MD 菜单选择与初始设置还原 - Checkpoint

- Task ID: 2026-12-07-menu-selection-reset
- Current todo: 菜单选择Core RED→GREEN，随后实际Window与初始化
- Active slice: menu-red
- Blocked on: none
- Next step: 复现插件安装改变样式，修canonical Settings owner并接明示切换

## Checkpoint Update

- Current todo: 收尾控件回归并启动build34
- Active slice: release-validation
- Completed todos:
- Core17、GPUI268、Clippy/fmt/release通过；菜单与还原真实Window通过
- Evidence refs:
- /tmp/aether-build34-ui-latest.json
- Blocked on: none
- Next step: 诊断控件拖动失败，验证候选签名双启动后沿原profile部署

## DriftCheckDraft

- Scope status: 菜单与还原范围保持，build34已签名并通过双启动；最后定向控件回归待完成
- Compatibility status: 保留旧显式系统选择，使用原Settings/Store CAS；用户交付单独明确切回MD，其他偏好不变
- Retirement status: 已退役插件启用强选系统和唯一隐藏还原入口；无新配置schema/owner
- New risk signals:
- 原有控件拖动不稳定与窄窗分类点击读旧坐标；保留RED，测试滚动定位修正中
- Advisory decision: needs-verification

## Checkpoint Update

- Current todo: 交付验证完成；仅文档归档与源码提交收尾
- Active slice: delivery-complete
- Completed todos:
- Core菜单选择与显式UI、还原确认、多窗与数据保留、build34原profile启动全部完成
- Evidence refs:
- docs/evidence/plugin-platform/build34-checks.json
- docs/evidence/plugin-platform/build34-user-startup.json
- Blocked on: none
- Next step: 提交本轮源码与证据，保持build34运行供用户体验

## DriftCheckDraft

- Scope status: 菜单和初始化已随build34交付，全部本轮检查通过
- Compatibility status: 原Settings/Store/字段/schema保持；仅用户菜单显式切MD，其余偏好/代码/工作台不变
- Retirement status: 启用强改样式与隐藏唯一重置入口已退役，无未闭合替代路径
- New risk signals:
- none
- Advisory decision: continue

## Checkpoint Update

- Current todo: 实现、验收、启动与持久证据归档均完成，按用户授权提交推送
- Active slice: commit-and-push
- Completed todos:
- Core 362、GPUI 268、9 个 Window 场景 54 markers、112 个搜索目标以及 Clippy/fmt/release/签名/双启动通过
- 菜单选择与提供方解耦，初始化确认与多窗同步完成；用户 profile 未执行初始化，build 34 持续运行
- 最终控件测试脚本修正和 RED 保留；文档、反思与精确产物清理证据归档
- Evidence refs:
- docs/evidence/plugin-platform/build34-checks.json
- docs/evidence/plugin-platform/build34-ui.json
- docs/evidence/plugin-platform/build34-user-startup.json
- docs/evidence/plugin-platform/artifact-cleanup-build34.json
- Blocked on: none
- Next step: 核验文档与暂存差异后，正常 git commit 和 git push origin plugins，再读回远端提交
