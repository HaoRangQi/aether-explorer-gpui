# 侧栏设置归位与工作台方案排版 - Intent

## TaskIntentDraft

- Requested outcome: 侧栏编辑移到外观；工作台表单和保存列表清楚整齐；交付并运行 build29
- Goal: 侧栏编辑移到外观；工作台表单和保存列表清楚整齐；交付并运行 build29
- Success evidence:
- 实际外观编辑和重启；工作台保存/恢复；浅深窄宽截图；新包启动
- Stop condition: Stop when success evidence is satisfied or a blocker/risk requires pause.
- Non-goals:
- Windows；外部 AX 权限；数据模型变更
- Scope: GPUI 设置与插件 UI、实际 Window 回归、macOS 打包
- Change kinds:
- none
- Risk hints:
- medium

## BaselineReadSetHint

- docs/aegis/adr/implemented/architecture/2026-12-05-sidebar-layout-plugins.md

## ImpactStatementDraft

- Compatibility boundary: Compatibility boundary not yet refined.
- Affected layers:
- GPUI
- Owners:
- root
- Invariants:
- Registry、激活、配置保存与工作台 CAS 不变；停用包可编辑但不隐式激活
- Non-goals:
- Windows；外部 AX 权限；数据模型变更

## 执行方案

1. 将侧栏编辑 renderer 移到 settings；外观页选择所有已安装布局，插件页保留安装与启停。
2. 沿原 Registry 保存、导出、恢复与自定义目录逻辑，停用配置可编辑但不隐式启用。
3. 工作台名称可见标签、48dp 输入与保存同行；导入和恢复独立一行，已存方案统一操作区；隐藏没有插件的空分组。
4. 复用 sidebar/platform 实际 Window 旅程检查新入口、浅深窄宽几何和保存恢复；查看截图后修正。
5. 定向 Rust tests、Clippy/fmt；macOS build29 打包、签名和默认 profile 启动；归档证据并提交推送。

TDD Route: 布局与字体使用 light，以真实 Window 旅程、几何和像素断言验证；新增插件合同和颜色优先级使用 strict。ArchitectureReviewRequired: true；Core Store、Registry、Workbench CAS 保持唯一事实来源。

## 同轮追加范围

- 系统右键菜单声明式插件，保留旧布尔设置兼容；法文、俄文插件复用 languageOptions，中文、英文内置。
- 默认空选，按勾选统一审阅和启停，未选包不变，已安装第三方参与。
- 显式选主题清旧细节覆盖，后续细调仍优先；中国色 0.3.0 区分 12 种传统色和 12 种撞色。
- 字体默认收起，打开后按名称搜索，选择后收起。
- 不可用最近记录只置灰文字；滚动条统一使用组件滚动/拖动/淡出状态。
- 全局设置搜索只研究；壁纸、玻璃与主题层级研究写入操作指南，合成引擎重排不在本次实施范围。
