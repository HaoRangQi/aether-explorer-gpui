# 紧凑主题设置与独立雅色 2.0

<spec-entry category="quality" keywords="theme,appearance,time-picker,palette,elegance" date="2026-12-13" source="用户本轮四张设置截图与雅色2.0追加要求；plugins@4d414bb；DESIGN.md">
## Goal

主题切换、浅深绑定和配色选择置顶相邻；图标、标签布局及菜单放在配色后。浅深绑定在宽窗同一行，每槽名称、绑定与恢复动作相邻，窄窗自然换行。定时设置使用已有 Material TimePicker，24 小时制，保留原 HH:MM 持久合同、跨午夜和同值拒绝。独立雅色 2.0 保留最浅底色和原始三色色样。「茶白 · 绿灰 · 青磁」保留黑色正文，其他九套在两个主题槽均用白色正文、辅助和悬停文字，选中文字均为白色。

## Architecture / Tech stack

Rust / GPUI / gpui-kit-material；Settings 与 ThemeRegistry 继续唯一持久 owner。时间选择器只有窗口内临时编辑状态，确认前不写设置。新增 `official.chinese-elegance-v2`／`2.0.0` 静态 JSON；已有 `official.chinese-elegance`／`1.1.0`（用户所称原版 1.0）文件、启停和选择不覆盖。两包可并存，只有明确选色才切换活动配色。

## Baseline / authority

`DESIGN.md`、`2026-12-13-theme-bindings.md`，现有 `views/settings/{appearance,theme_bindings,text_edit,search_catalog}.rs`、`theme/{plugin,exact}.rs`、Material `TimePicker` 和现有插件 install/enable/select 链路。参考已有偏好编辑、脚本编辑、雅色升级、独立 reload runner。工作树在开工时干净，HEAD `4d414bb`。

## Compatibility / pressure

不修改原雅色 JSON，不改变用户所选配色或调度。2.0 保留原十组三色及 palette ID，底色为最高相对亮度色。旧非雅色包仍隐藏并拒绝新导入。补齐 macOS/Windows 打包与 catalog 白名单消费者。

Build 63 修订以 `f5252f0` 为基线。先在 `elegance_v2.rs` 和 `inspiration_tests.rs` 复现字色错误，再更新 2.0 包。由 `theme/exact.rs` 共用阅读底色，白字对比不足时仅加深其下方的表面，预览、应用和独立快照一致，保留 4.5:1 对比测试。由官方目录加载入口修正同版本旧内置包及匹配的浅深绑定，保护第三方安装、原版和其他偏好。用 `chinese-elegance-v2` 及 `chinese-elegance-v2-reload` 验证两槽、新旧安装、色带和重启，检查解压后的签名和资源。

`appearance.rs` 已较长，布局仅调序；选时的临时状态/labels/保存逻辑放独立 `theme_time.rs`，不让通用 text editor 拥有时间规则。`Settings` 校验是保存最后一关。TDD Route=strict（插件身份/色板/对比度）；布局和交互以真实 GPUI runner 验证。ArchitectureReviewRequired=yes：官方插件可发现名单增加原版/2.0双包，需同步设计与文档。

## Tasks / decisive checks

1. 在 `aether-core/tests/elegance_v2.rs` 增加读取新包、原三色/最浅背景、原版与2.0共存/选择互不覆盖测试。运行 `cargo test --release -p aether-core --test elegance_v2 --locked --offline` 观察 RED，再增加 JSON。GPUI 新对比度测试覆盖全部十套预览/应用/跨槽、正文与深色强调白字。
2. 外观调序并同步搜索导航分组顺序；浅深绑定改成两组紧凑横向控件，保留原按钮语义/探针，删除远离操作的长提示。
3. 在现有 Preference 对话框接入专用 TimePicker 分支，初值来自 Settings，取消无写入，确认用原校验及保存 owner。runner 通过控件编辑时间、保存/取消/相同时间拒绝及重启读回，退出保留原输入焦点协调。
4. 新包加入运行时支持名单、官方 catalog 与两端打包清单，保留其他历史主题隐藏。原雅色 runner 改为接受两款官方包，补2.0安装/逐套预览/应用/禁用与原版互不覆盖。
5. release Core/GPUI 相关测试、Clippy/fmt、Python 打包/文档门禁；使用隔离 profile runner 归档布局、时间选择器及2.0实际窗口截图。只保留最新本机 App/ZIP，用户真实 profile 不因测试切换。

## Retirement / completion

Build 62、63 的原版共存策略由下方退役要求取代。原验收证据保留作历史记录。

## 雅色 1.x 退役（Build 63 后）

以 `f5252f0` 和 Build 63 白字修订为基线。TDD Route=strict，ArchitectureReviewRequired=yes。沿用 Settings / ThemeRegistry，目录与设置任一先到时都能处理。只在识别旧数据时使用退役 ID。无新持久字段，不改历史包和用户数据库。

1. 在 `app/theme_schedule.rs` 相邻测试和 `scripts/test_windows_build.py` 复现双版本残留。现有调度逻辑只负责触发迁移和保存，将包更新及绑定修订收在同一独立函数中。验证旧包独装、共存、禁用、两槽、细调、重复加载和目录未就绪。
2. 删除旧 JSON、专属 UI runner 和双包分支。修改 `theme/plugin.rs`、`views/plugins/themes.rs` 及两端构建入口。把现有色板、选择、保存、禁用与重启检查移至唯一的 2.0 包，更新指南。
3. 运行 `cargo test -p aether-gpui --lib --features visual-test --locked --offline`、核心主题测试及 `python3 scripts/test_windows_build.py`。用隔离配置检查唯一目录、两槽十套配色和独立重启，保留 9 白 1 黑及 30 个原色样。
</spec-entry>
