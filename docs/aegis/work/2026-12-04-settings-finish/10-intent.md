<spec-entry category="coding" keywords="settings,AI,continuation,verification" date="2026-12-04" source="docs/aegis/plans/2026-12-04-settings-finish.md">

# 设置、AI 与首页续作

用户追加授权完整实现 AI 软件管控，取代此前仅设计。交付包括宽窗两列快捷键、标签复制、AI 四类显示偏好的差异确认／备份／记录／回退，以及此前首页八磁贴、驱动器胶囊、最近打开单行记录、终端历史、逐行脚本、统一配置与双语 README。最终沿原 profile 启动 build 15，中文提交并推送当前设计分支。

成功依据为核心设置／迁移测试、真实原生关键路径与独立进程重启、宽窄浅深截图、Clippy／格式／构建／文档检查，以及实际签名包启动。root 负责唯一产品树和验收，不恢复原 provider 会话、不修改会话 cwd 的 UI-demo，不动其他应用。

基线为 `DESIGN.md`、续作计划、设置定制与 AI implemented ADR。持久化唯一来源仍为 Settings，脚本导入需审阅，启动终端前确认；新增 schema 4 先一致性备份再迁移。AI 不开放终端、密钥或任意配置，不重构全部手动设置日志，不实施设置记录自动清理。

TDD Route：strict。ArchitectureReviewRequired：yes。生产职责按 core 计划／事务、GPUI 审阅／资源准备、平台下载／原生面板划分；schema 和跨窗口保存需整体验证。旧 profile 字段与导出合同保留，旧二进制恢复使用迁移前备份的独立 profile。

</spec-entry>
