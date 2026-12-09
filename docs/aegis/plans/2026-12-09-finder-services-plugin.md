<spec-entry category="coding" keywords="finder,services,plugin,nsservices,settings,macos" date="2026-12-09" source="用户要求：做一个加入 Finder 服务的插件，启用后设置中出现开关，打开开关塞入访达服务；后续要求入口放进“系统”分组">

# 访达服务插件

目标：新增官方插件 `official.finder-services`。在“设置 → 系统 → 访达服务”中安装/启用插件后，出现“加入访达服务”开关；打开时把“在 Aether 中显示”加入 Finder 的“服务”菜单，关闭时移除。服务接收当前 Finder 选区并唤回 Aether 打开。

架构与技术：macOS `NSServices` + 宿主拥有的 `.service` 包。服务包随应用构建、签名并放在 `Contents/Resources/FinderServices`；开关把它安装到 `~/Library/Services` 并刷新 `pbs`，关闭/禁用插件时移除。服务可执行文件只读取 pasteboard、把文件路径写入 `/tmp/aether-finder-inbox`、激活 Aether；应用主线程轮询消费，按父目录打开/复用标签页，最多 8 个目录、32 条路径。插件状态由 Core `FinderServiceRegistry`（Settings `finderPlugins`）唯一持有；UI 在系统设置分区（索引 9），不放入插件页作为孤立的“系统集成”块。不新增 URL scheme、不引入 Finder Sync 扩展，也不允许第三方插件携带原生二进制。

TDD Route strict；ArchitectureReviewRequired yes。先 RED：注册表安装/启用/注入约束、服务包路径校验、收件箱请求解析；实现后覆盖真实 Window 与真实服务调用。

1. Core：`FinderServicePackage`/`FinderServiceRegistry` 解析、安装、启用、注入与路径安全；Settings `finderPlugins` 校验与导入去除 bundled/injected。
2. 平台：`finder_services` 安装/移除/刷新，临时目录测试覆盖复制、同名冲突与外来包保护。
3. 服务包：ObjC helper + `NSServices` + `ServicesMenu.strings` 四语言；`scripts/build-app.sh` 编译、嵌入与签名。
4. UI：系统分组新增“访达服务”页（安装、启用/禁用、加入开关）；UI 场景覆盖四条状态链。
5. 回传：helper 写入 `/tmp/aether-finder-inbox`，应用轮询、解析、去重打开；UI 场景覆盖多目录请求。
6. 真实服务：安装到 `~/Library/Services`，`pbs -dump` 确认中文标题，`NSPerformService` 写入收件箱并由运行中的应用消费；随后移除服务并刷新。
7. 检查：GPUI 278、Core 9、平台 39、Clippy/fmt、签名 build41 ZIP、原 profile 重启与 Settings/Registry/Workbench 保持。

风险与边界：服务进程对 `~/Library/Application Support` 的写入被系统服务环境拒绝，交接目录固定使用 `/tmp/aether-finder-inbox`；这是本机用户级目录，应用解析时仍限制 JSON 大小、绝对路径和数量。`NSServices` 菜单项为静态声明，只由系统按类型与用户启停筛选；不做 Finder 全量菜单复制或 Finder Sync。Windows、外部系统权限和第三方原生插件不在本轮范围。原 profile 当前为 revision 183、豆芽绿 `#C7EDCC`；交付重启不得改写设置。
</spec-entry>
