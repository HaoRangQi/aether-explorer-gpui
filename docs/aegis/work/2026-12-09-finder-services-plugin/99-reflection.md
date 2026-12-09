# 访达服务插件 - Reflection

<spec-entry category="quality" keywords="finder,services,plugin,nsservices,architecture,compatibility,complexity" date="2026-12-09" source="crates/aether-core/src/finder_plugins.rs；crates/aether-platform-macos/src/finder_services.rs；crates/aether-gpui/src/views/settings/finder_services.rs；packaging/macos/finder-service/helper.m">

架构对齐：aligned。插件安装、启用与注入状态由 Core `FinderServiceRegistry`（Settings `finderPlugins`）唯一持有；原生服务包由宿主构建、签名和安装，第三方插件不能携带原生二进制。UI 按用户要求归入“系统”设置分组，“权限与诊断／访达服务／关于与更新／操作指南”保持同一层级；插件页不再出现孤立集成块。现有文件操作、主题、插件授权、工作台与 Windows 合同未改。

方案取舍：最初尝试 `aether://` URL scheme 回传，真实包中 LaunchServices 的 `application:openURLs:` 未稳定送达，已退役并改为 `/tmp/aether-finder-inbox` 收件箱。收件箱由 helper 写入、应用主线程轮询消费，冷启动与运行中都由应用主动读取；代价是固定用户级临时目录，但避免了 URL 长度、LaunchServices 缓存和回调时序问题。helper 尝试写 `~/Library/Application Support` 被系统服务环境拒绝，因此确认 `/tmp` 是实际可用的跨进程交接点。

复杂度：新增 Core 注册表约 300 行（含测试）、平台服务包管理约 220 行、设置页约 260 行、收件箱解析约 100 行、ObjC helper 约 110 行；均为单一职责的新 owner。`settings.rs` 仅增加键校验与导入清洗，`native.rs` 增加轮询消费，`build-app.sh` 增加服务包编译/签名。没有把服务逻辑塞进文件操作或插件页渲染大文件。

退役与兼容：退役 URL scheme、临时“系统集成”插件页块和静态服务名单假设。Settings 新键可选，旧 profile 不迁移；导入设置会去除 bundled/injected，避免自动安装系统服务。`NSServices` 菜单标题静态、由系统过滤，不承诺 Finder 全量菜单或 Finder Sync 动态项。

ADR 选择 skip：可逆的官方插件与 macOS 服务包安装，不改变持久数据合同或模块所有权；DESIGN 与可行性文档已同步。真实服务调用、真实 Window 与签名包已验证；Windows 与外部系统权限按原任务暂缓。信心 B（本机真实 pbs／服务调用和 GPUI 场景直接验证，Finder 菜单逐项视觉与外部权限未覆盖）。
</spec-entry>
