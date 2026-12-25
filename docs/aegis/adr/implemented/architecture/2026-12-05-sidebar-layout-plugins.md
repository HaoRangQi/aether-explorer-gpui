# Agent Note: 侧栏布局使用声明式包，编辑与生效分离

Status: implemented

<spec-entry category="arch" keywords="plugins,sidebar,schema,store,provenance" date="2026-12-05" source="docs/aegis/plans/2026-12-05-sidebar-plugin.md；crates/aether-core/src/plugins.rs；crates/aether-core/tests/sidebar_plugins.rs；crates/aether-gpui/src/views/chrome/sidebar/projection.rs">

## 问题

用户希望通过插件调整左侧菜单的顺序及内容，并把官方提供与自己导入的插件分开管理。布局包可以保存、分享和更新，因此必须明确包 ID、安装来源、配置优先级和卸载后保留哪些设置。

## 决定

选择一个独立 UTF-8 JSON 包贡献 `contributes.sidebar`。包只描述分组、项目排序／显隐与目录入口，Core 校验 schema、版本、身份、数量和路径。官方包随应用提供，第三方包通过原生文件选择导入，走相同 parser、registry 与布局投影；来源由宿主安装入口记录，包不能声明自己的官方身份。分类不授予额外能力，也不改变激活状态。

同一时间只启用一个布局，避免多个包争抢同一条目的顺序。按[安装即启用的决定](../feature/2026-12-07-plugin-activation.md)，单独安装或导入侧栏包会切换到该布局。选择编辑对象不会更改活动布局，停用则恢复默认侧栏。

包、来源、活动 ID 和用户覆盖均由 Core Store 持有；初版写入 Settings，schema v5 起由独立 Registry 表保存，public Settings JSON 保留兼容映射，见[插件平台决定](2026-12-06-plugin-platform.md)。用户首次修改后保存完整布局快照，优先于包默认值；更新和重装保留，恢复默认才清除覆盖。卸载只移除包、来源和相应激活状态，保留配置。

原导航目录保持文件、标签、收藏和远程连接的身份来源，新增 projection 只排列已有行并追加声明的目录。将折叠数组的索引从显示位置改为稳定 Section 身份，防止重排把折叠状态转给别组；类型子项按父子关系排序，不允许游离。设置与底部恢复入口不属于包可隐藏区域。

## 备选方案

- 内置设置能直接调整顺序和显隐，却无法验证外部包的安装与替换。
- 完整 Wasm 宿主能运行插件代码，但纯布局不需要进程、任务和权限接口。配置包已经能独立编辑、安装，并以声明的贡献点限制能力。

## 后果与边界

布局包 v1 只能定制已公布的侧栏区域；代码插件另有执行与资源合同。

基线同步到 `DESIGN.md`、[开发指南](../../../../plugins/README.md)和[字段参考](../../../../plugins/sidebar-layout.md)。没有新增数据库、任务或浏览状态 owner，没有官方 ID 运行能力特例。退出旧路径的是按显示顺序读取折叠状态的逻辑，默认导航 catalog 继续作为未启用插件时的行为来源。

[12 月 5 日的侧栏验收](../../../../evidence/sidebar-plugins.md)中，`sidebar_plugins` 集成测试 7 项、`sidebar-plugins` 窗口检查 8 组及 `sidebar-plugins-reload` 独立重启通过，覆盖点击、导航、长列表、分类、启停、导出与持久化。当时文件选择和导出使用夹具，未验原生选择器或 Windows 桌面；首次安装后需再启用是当时的行为。

</spec-entry>

<spec-entry category="arch" keywords="sidebar,settings,appearance,ownership" date="2026-12-07" source="crates/aether-gpui/src/views/settings/sidebar.rs；crates/aether-gpui/src/views/settings/sidebar_editor.rs；docs/aegis/work/2026-12-07-sidebar-settings/10-intent.md">

侧栏配置入口迁入“外观 → 侧栏布局”，插件页只负责包安装、启停与本地卸载。外观编辑器可选择全部已安装布局，不受官方／我的插件分类限制；选择与激活仍独立，编辑停用包只保存配置。原 Registry、Store、projection 及导入导出合同保持不变，不创建第二份布局状态。原插件页内编辑器与名称选择按钮退役。入口调整和侧栏工作台恢复见 [build 29 验收](../../../work/2026-12-07-sidebar-settings/90-evidence.md)。

</spec-entry>
