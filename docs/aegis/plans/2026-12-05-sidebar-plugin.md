<spec-entry category="arch" keywords="plugins,sidebar,layout,settings" date="2026-12-05" source="用户要求尝试开发侧栏顺序及内容增减插件；69790ca；DESIGN.md；docs/plugins/README.md">

# 侧栏自定义插件

Goal：交付一个可独立导入、启用、停用、导出和卸载的侧栏布局插件，调整六个分组及组内项目顺序、隐藏/恢复内置项目、添加/删除文件夹入口，重启后保留配置。
Architecture：数据型插件包提供声明式侧栏布局。Core 拥有公开包格式、验证与有层级的排序规则；现有 Settings/Store 拥有已安装包、活动布局和按插件 ID 保存的配置；GPUI 只提供通用安装/布局编辑与侧栏投影。导航、标签、远程连接、文件和折叠状态仍由原 owner 持有。此切片不需要 Wasm 执行。
Tech Stack：Rust、serde JSON、既有 Store 与 Material 控件，不增加依赖。
Baseline/Authority Refs：69790ca；DESIGN.md；插件架构研究与指南；sidebar.rs/model.rs/categories.rs、settings/list_columns.rs、state/extensions.rs、Settings::set 和 settings_controls 窗口验证模式。
Compatibility Boundary：默认未安装插件时侧栏与旧设置相同；删除/隐藏入口不删文件、收藏、标签或连接。类型子项跟随父组，排序不改变层级；分组折叠按稳定身份保持。设置和底部恢复入口保留可达。旧 Windows 审查/CI 保持暂停，现有用户窗口和 profile 保留。
Verification：core 先用 Settings 接受新包状态的测试确认 RED；包格式、原子拒绝、升级/卸载保留配置、层级排序及目录路径测试；GPUI 实际窗口验证安装、重排、隐藏/恢复、增删入口、导航、停用恢复、Store 重载与窄窗。宿主测试/build/Clippy、Windows build、fmt/docs/diff；指南按真实包重写快速开始。

## 方向与所有权

选择声明式插件包：此次功能改变导航布局，无需代码沙箱。直接内置设置无法验证外部包安装与替换；先造完整 Wasm 宿主会把无关计算/任务接口带入本功能。包使用公开 schema，官方包没有特殊 ID 分支；另一个 ID 的包同样可用。

同一时间启用一个侧栏布局提供方，避免多个插件抢占顺序；切换是用户明确选择。安装不自动启用。同 ID 导入更新包、保留用户覆盖；停用恢复默认投影，卸载保留配置，再装同 ID 可恢复。重置将该插件配置恢复为包内默认。

追加要求：插件页用“官方提供”和“我的插件”分类分别展示。来源由安装入口写入 registry，包文件和 ID 前缀不能声明官方来源；本地导入同 ID 会改为我的插件并保留配置。分类切换不自动激活，两区共用配置与生命周期。补来源持久化、导出再装及实际双分类切换测试。

包只描述分组、排序、显隐与本地目录入口。目录目标支持绝对路径/file URL 和 home-relative 路径；不执行程序或自动读目录。未知字段、版本、重复 ID、无效路径和超限包在安装前明确拒绝，旧状态不变。未出现的动态项目 ID 保留，设备/连接/标签重新出现时继续应用。

Pre-Edit Complexity：sidebar.rs 已约 800 行，抽出原有目录构造为 catalog.rs，并用 projection.rs 对渲染做唯一布局投影。插件核心分为包/注册与 sidebar 规则，UI 分为管理和布局编辑；app.rs 只加窗口局部编辑状态，settings.rs 只加验证入口。

## 实施顺序

1. `crates/aether-core/tests/sidebar_plugins.rs`：通过既有 Settings 公共 API 写入包状态，执行 `cargo test -p aether-core --test sidebar_plugins --locked` 记录缺少能力的失败。实现 `src/plugins.rs`、`src/plugins/sidebar.rs` 与 Settings 验证；增加包解析、版本/路径/重复/体积拒绝、安装与配置生命周期、层级排序测试，再执行同一命令及 core 回归。
2. `plugins/sidebar-customizer/aether-plugin.json` 提供独立布局包；GPUI 新增 `views/plugins.rs` 和编辑器。设置增加插件分类，支持 JSON 安装、启停/选择、卸载、导出有效配置、恢复包默认；复用原生目录选择与 Settings 保存链。
3. 侧栏为分组/条目添加稳定 ID，catalog 保留原导航对象，projection 根据活动插件重排/过滤并追加目录；类型父子关系、选择胶囊几何、折叠身份和 Cmd 打开合同保留。
4. `ui_test/runner/sidebar_plugins.rs` 通过实际事件验证修改及恢复，使用隔离 profile 与截图；生产安装解析入口和 Store 重载参与场景，不借测试代码实现功能。执行 `cargo build -p aether-gpui --features ui-profiler --locked` 和场景 `AETHER_UI_SCENARIO=sidebar-plugins`，看实际截图并修正关键问题。
5. 运行针对性回归、`cargo clippy --workspace --all-targets --features aether-gpui/ui-profiler --locked -- -D warnings`、`cargo xwin build -p aether-gpui --target x86_64-pc-windows-msvc --locked`、fmt/docs/diff；同步开发指南、DESIGN 与证据。本地精确提交，不自动 push。

Retirement：移除侧栏用显示位置访问折叠状态的做法；原固定目录构造保留为默认 catalog，不再另建第二导航源。新增布局插件是首个公开数据能力，不声称已完成代码插件 SDK。主要反例：停用后仍隐藏条目、父类型与子类型错位、卸载删除真实数据、第三方包需要改主程序、无效更新破坏旧配置，均必须验收失败。

</spec-entry>
