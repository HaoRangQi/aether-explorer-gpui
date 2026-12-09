# 访达服务插件 - Checkpoint

- Task ID: 2026-12-09-finder-services-plugin
- Current todo: 合同与注册表 RED
- Active slice: implementation
- Blocked on: none
- Next step: 先写 Core 注册表与 URL 请求解析测试

## Checkpoint Update

- Current todo: 文档检查与精确提交推送
- Active slice: git-delivery
- Completed todos:
- 官方插件与系统分区UI：安装/启用/加入开关/移除/禁用四条状态链通过
- NSServices服务包：四语言标题、pbs注册、签名helper与/tmp收件箱写入
- 应用消费：多目录请求打开、去重、1MiB/32路径边界；GPUI278/Core9/平台39
- 真实服务：pbs中文“在 Aether 中显示”，NSPerformService写入并由运行中build41消费
- build41 ZIP 502项、原profile PID4782、revision183/#C7EDCC保持
- Evidence refs:
- docs/evidence/plugin-platform/build41-checks.json
- docs/evidence/plugin-platform/build41-finder-services-ui.json
- docs/evidence/plugin-platform/build41-finder-service-real.json
- docs/evidence/plugin-platform/build41-user-startup.json
- Blocked on: none
- Next step: 检查文档、Aegis与暂存范围，中文提交并正常推送origin/plugins；保持build41运行

## DriftCheckDraft

- Scope status: 范围保持：官方访达服务插件、系统设置入口、服务包安装与收件箱回传
- Compatibility status: Settings新键可选；原profile与现有插件/文件操作不变；Windows未改
- Retirement status: URL scheme与插件页孤立集成块已退役；静态服务名单与Finder全量菜单假设不采用
- New risk signals:
- /tmp/aether-finder-inbox为用户级共享临时目录；已限制JSON大小、绝对路径与数量
- NSServices标题与类型静态，Finder菜单逐项视觉仍需用户实机确认
- Advisory decision: continue
