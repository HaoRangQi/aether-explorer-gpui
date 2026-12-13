# 紧凑主题设置与独立雅色 2.0

<spec-entry category="quality" keywords="theme,appearance,time-picker,palette,elegance" date="2026-12-13" source="用户本轮四张设置截图与雅色2.0追加要求；plugins@4d414bb；DESIGN.md">
## Goal

主题切换、浅深绑定和配色选择置顶相邻；图标、标签布局及菜单放在配色后。浅深绑定在宽窗同一行，每槽名称、绑定与恢复动作相邻，窄窗自然换行。定时设置使用已有 Material TimePicker，24 小时制，保留原 HH:MM 持久合同、跨午夜和同值拒绝。新增独立雅色 2.0：每组三色中最浅色作背景，其余两色作点缀；浅色底正文用黑字，选中控件深色点缀用白字，但 `dawn-ash` 的 #7E8283 仅与白字形成 3.88:1，因此该强调背景仍用黑字达到 5.41:1。

## Architecture / Tech stack

Rust / GPUI / gpui-kit-material；Settings 与 ThemeRegistry 继续唯一持久 owner。时间选择器只有窗口内临时编辑状态，确认前不写设置。新增 `official.chinese-elegance-v2`／`2.0.0` 静态 JSON；已有 `official.chinese-elegance`／`1.1.0`（用户所称原版 1.0）文件、启停和选择不覆盖。两包可并存，只有明确选色才切换活动配色。

## Baseline / authority

`DESIGN.md`、`2026-12-13-theme-bindings.md`，现有 `views/settings/{appearance,theme_bindings,text_edit,search_catalog}.rs`、`theme/{plugin,exact}.rs`、Material `TimePicker` 和现有插件 install/enable/select 链路。参考已有偏好编辑、脚本编辑、雅色升级、独立 reload runner。工作树在开工时干净，HEAD `4d414bb`。

## Compatibility / pressure

不修改原雅色 JSON，不迁移用户当前配色，不改变调度/绑定/工作台快照。2.0 保留原十组三色及 palette ID，背景为最高相对亮度色，原色不重染；文本可用黑白并逐角色验证。白字仅用于对比度达标的深色点缀，浅背景保留深色字；中性灰背景按实际比例选黑字。旧非雅色包仍隐藏并拒绝新导入。补齐 macOS/Windows 打包与 catalog 白名单消费者。

`appearance.rs` 已较长，布局仅调序；选时的临时状态/labels/保存逻辑放独立 `theme_time.rs`，不让通用 text editor 拥有时间规则。`Settings` 校验是保存最后一关。TDD Route=strict（插件身份/色板/对比度）；布局和交互以真实 GPUI runner 验证。ArchitectureReviewRequired=yes：官方插件可发现名单增加原版/2.0双包，需同步设计与文档。

## Tasks / decisive checks

1. 在 `aether-core/tests/elegance_v2.rs` 增加读取新包、原三色/最浅背景、原版与2.0共存/选择互不覆盖测试。运行 `cargo test --release -p aether-core --test elegance_v2 --locked --offline` 观察 RED，再增加 JSON。GPUI 新对比度测试覆盖全部十套预览/应用/跨槽、正文与深色强调白字。
2. 外观调序并同步搜索导航分组顺序；浅深绑定改成两组紧凑横向控件，保留原按钮语义/探针，删除远离操作的长提示。
3. 在现有 Preference 对话框接入专用 TimePicker 分支，初值来自 Settings，取消无写入，确认用原校验及保存 owner。runner 通过控件编辑时间、保存/取消/相同时间拒绝及重启读回，退出保留原输入焦点协调。
4. 新包加入运行时支持名单、官方 catalog 与两端打包清单，保留其他历史主题隐藏。原雅色 runner 改为接受两款官方包，补2.0安装/逐套预览/应用/禁用与原版互不覆盖。
5. release Core/GPUI 相关测试、Clippy/fmt、Python 打包/文档门禁；使用隔离 profile runner 归档布局、时间选择器及2.0实际窗口截图。只保留最新本机 App/ZIP，用户真实 profile 不因测试切换。

## Retirement / completion

仅定时时间入口退役自由文本编辑，其他偏好文本编辑保留。旧雅色不退役、不自动升级到2.0。完成条件为上述交互、完整原色与原版保持证据，附实际截图及最新包；如真实 profile 仍被锁屏阻塞，只隔离验收，不将其声称为已迁移。
</spec-entry>
