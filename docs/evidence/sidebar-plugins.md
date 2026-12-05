# 侧栏插件与分类验收

<spec-entry category="quality" keywords="plugins,sidebar,provenance,verification" date="2026-12-05" source="docs/aegis/plans/2026-12-05-sidebar-plugin.md；crates/aether-core/tests/sidebar_plugins.rs；crates/aether-gpui/src/ui_test/runner/sidebar_plugins.rs">

本轮在 `HaoRangQi/Windows` 的 `69790ca` 上实现首个公开配置插件。设置新增“插件”，分“官方提供”和“我的插件”；官方侧栏自定义包与本地 JSON 包共用校验、安装、启停及布局编辑。进入分类或选择配置不切换活动包，启用开关才切换当前侧栏。

## 用户可以完成的操作

- 调整六个侧栏分组及组内项目顺序，隐藏／恢复内置入口，添加／删除自定义文件夹入口。
- 同时启用一套布局，修改立即生效并自动保存；停用恢复默认侧栏。
- 导出当前有效配置；同 ID 更新、卸载再装保留用户配置，“恢复插件默认”清除覆盖。
- 从官方入口安装的包归官方，本地导入归我的；本地导入同 ID 官方包也改为我的，保留覆盖与激活状态。分类依据由宿主保存，包文件不能声明来源。

安装按钮与分类同排。已安装列表最高 176dp，侧栏项目列表最高 320dp、行高 44dp；长列表内部滚动。内置类型保持父子关系，分组折叠按稳定身份保存。增删入口不修改文件、收藏、标签或连接。

## 实际窗口证据

[交互报告](sidebar-plugins/report.json)最终 `passed=true`，8 组检查、20211 ms：独立第三方 JSON 安装与启用；分组／项目重排、显隐及折叠身份；自定义目录导航与删除入口保留文件；类型层级；导出、无效更新、停用、卸载重装及重置；官方／我的分类与显式切换；浅色宽窗、深色 900×600 窗口与 26 项列表末项可达；原 Store 保存重载。

[独立进程重启报告](sidebar-plugins/reload-report.json)最终 `passed=true`、2255 ms，确认包、安装来源、活动布局、排序与显隐跨进程保留。报告输入为真实 GPUI 窗口事件及按键；文件选择／导出使用平台现有测试夹具，安装仍经过生产读取、parser、registry 和 Store。原生文件选择器的系统交互不在本场景覆盖范围。

已查看的代表画面：[官方提供](sidebar-plugins/official.png)、[我的插件与布局编辑](sidebar-plugins/mine-light.png)、[深色窄窗](sidebar-plugins/mine-dark.png)、[重排后的侧栏](sidebar-plugins/reordered.png)。截图来自隔离 profile，日常配置及原预览窗口保留。

复验使用新的空 profile；重启场景使用同一个 profile：

```sh
env AETHER_GPUI_DATA_DIR=/tmp/aether-sidebar-check \
    GPUI_A11Y_ACTIVE=1 AETHER_UI_SCENARIO=sidebar-plugins \
    AETHER_UI_POLISH_CAPTURE_DIR=/tmp/aether-sidebar-check-ui \
    target/debug/aether-gpui --ui-smoke /tmp/aether-sidebar-check-ui/report.json
env AETHER_GPUI_DATA_DIR=/tmp/aether-sidebar-check \
    GPUI_A11Y_ACTIVE=1 AETHER_UI_SCENARIO=sidebar-plugins-reload \
    AETHER_UI_POLISH_CAPTURE_DIR=/tmp/aether-sidebar-check-ui \
    target/debug/aether-gpui --ui-smoke /tmp/aether-sidebar-check-ui/reload-report.json
```

## 自动检查与范围

| 检查 | 结果及范围 |
| --- | --- |
| `cargo test -p aether-core --test sidebar_plugins --locked --quiet` | 7 项通过；公开格式、原子拒绝、来源、配置生命周期、路径与父子排序 |
| `cargo test -p aether-core -p aether-gpui --locked --quiet` | 全部通过，GPUI 240 单元测试，1 项既有忽略；后续来源字段由上述 7 项专项及最终窗口／重启场景覆盖 |
| `cargo build -p aether-gpui --features ui-profiler --locked --quiet` | macOS 宿主构建通过 |
| `cargo clippy --workspace --all-targets --features aether-gpui/ui-profiler --locked -- -D warnings` | 通过；最后安装按钮仅调整布局，另以 GPUI 定向 Clippy 覆盖 |
| `cargo clippy -p aether-gpui --all-targets --features ui-profiler --locked -- -D warnings` | 最后按钮布局候选通过 |
| `cargo xwin build -p aether-gpui --target x86_64-pc-windows-msvc --locked --quiet` | Windows x64 编译与链接通过 |
| `cargo fmt --all -- --check`、`python3 -B scripts/check-docs.py`、Aegis workspace check、`git diff --cached --check` | 均 exit 0；格式、文档／证据清单及工作区结构检查通过 |

Windows 尚无原生桌面运行证据。此轮完成 JSON 配置插件；代码 SDK、Wasm 宿主、通用 UI 与插件任务仍按开发指南列为后续能力。置信度 B：宿主实际交互与持久化已验，Windows 仅构建覆盖。

新预览以独立 `/tmp/aether-sidebar-plugin-preview-profile` 启动，日志 `/tmp/aether-sidebar-plugin-preview.log`。交付时系统锁屏，Orca 返回 `screen_locked`，未继续操作窗口；解锁后从设置进入插件页安装官方包。该状态不影响以上已完成的隔离窗口场景，原用户预览 PID 55380 保留。

## 架构与复杂度

架构对齐：Core 拥有公开包格式与布局规则；现有 Settings/Store 仍是包、来源和覆盖的唯一持久化来源。GPUI 从原导航 catalog 做投影，原导航和文件操作 owner 不变。[架构决定](../aegis/adr/implemented/architecture/2026-12-05-sidebar-layout-plugins.md)、`DESIGN.md` 和[指南](../plugins/README.md)已同步。

复杂度增量：没有新文件跨过 800 行。`sidebar.rs` 从 806 降到 646 行；新增生产模块最大 254 行。原有大文件 `app.rs` 1406→1408、core `settings.rs` 928→934、UI runner 865→868，仅增加状态／校验／场景注册。新增编辑行函数约 150 行，沿既有控件组合模式承载同一行的排序、显隐和删除；后续新增第二贡献能力时再拆公共管理控件，当前不建立通用 UI 框架。

退出旧路径：删除按显示位置读取分组折叠状态的逻辑，改用稳定 Section 身份；固定导航构造迁到 catalog，作为默认布局及插件投影的共同输入。无插件／停用路径继续使用默认 catalog，这是用户恢复默认的长期合同。净复杂度因公开插件能力而增加，所有权边界明确，治理建议为观察后续能力增长。

</spec-entry>
