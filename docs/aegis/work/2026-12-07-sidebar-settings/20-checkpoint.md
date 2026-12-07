# 侧栏设置归位与工作台方案排版 - Checkpoint

- Task ID: 2026-12-07-sidebar-settings

## Checkpoint Update

- Current todo: 实现与验收完成，Git 交付由本轮提交记录确认
- Active slice: macos-build29
- Completed todos:
- 侧栏归位、工作台排版、语言与菜单插件、勾选批量、字体搜索、主题优先级与色差、禁用态、滚动条稳定性
- 设置搜索研究和壁纸操作指南；macOS build29 保留用户 profile 启动；旧产物精确清理
- Evidence refs:
- docs/evidence/plugin-platform/build29-checks.json
- docs/evidence/plugin-platform/build29-ui.json
- docs/evidence/plugin-platform/build29-user-startup.json
- Blocked on: none
- Next step: 按已有授权提交推送；本轮实现无剩余，后续反馈另开切片

## DriftCheckDraft

- Scope status: 所有获准实施项已完成，设置搜索和壁纸合成保持研究边界，壁纸指南已交付
- Compatibility status: Settings和双CAS唯一持久来源；旧菜单bool、imported语言、工作台恢复兼容；19个Window场景及重启通过
- Retirement status: 插件页侧栏编辑、无勾选全开UI、滚动外层透明度已退役；2313过期构建文件、旧build28 ZIP和恢复副本普通文件已精确清理
- New risk signals:
- 外部AX仍依赖权限，Windows继续暂停；原16MiB迟到结果夹具的流关闭根因未证实，当前8MiB导航合同通过
- Advisory decision: continue
