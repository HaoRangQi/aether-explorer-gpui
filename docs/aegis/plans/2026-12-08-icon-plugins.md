<spec-entry category="arch" keywords="icons,plugins,settings,svg" date="2026-12-08" source="user:icon插件;crates/aether-gpui/src/views/appearance/file_icons.rs">

# 文件图标插件实施计划

保留原 SVG 字节、文件类型映射与扩展名徽标，内置原版始终可恢复。新增“轻彩”完整 19 类 SVG 图标包，可由官方目录安装，也可导入第三方 JSON。包安装/启用只提供选项，显式“使用”切换唯一活动包；禁用或卸载活动包恢复原版。官方包只能禁用，第三方可卸载。图标不影响真实缩略图、文件夹标签着色、七色圆点、操作图标或主题。

- 合同：`contributes.fileIcons` 包含完整固定角色的 SVG 与徽标开关、可选文件夹换色表。静态 SVG 白名单，禁止外部引用、脚本、文本、实体与动态内容；每图 32 KiB、每包 512 KiB、注册表 2 MiB/16 包。沿现有 quick-xml 校验，无新依赖。
- Settings 的 `iconPlugins` 保存包/启停/选择；导入去除 bundled。Workbench 只保存包 ID，不携带/安装图标数据，缺依赖回原版并报告。官方批量安装启停接入既有双 CAS。
- 原版包从原 SVG 构建为 JSON；两套完整 JSON 随应用分发，生成源保留在仓库，测试保证原版字节一致。原版内置恢复入口独立于用户包安装生命周期。
- 渲染：每窗在 apply_theme 设置同步点解析一次，文件项只读 Arc 包；缓存按 SVG 内容和标签色有界管理，版本号相同的更新也生效。沿两个共享文件图标入口接入。
- UI：复用插件行，提供实际预览、安装、启停、使用、恢复；增加设置搜索目标与开发文档。

TDD Route: strict。ArchitectureReviewRequired: yes。
Pre-Edit Complexity Check: 新建 icon_plugins / svg / registry owner；Settings、Workbench、official 仅增加合同消费；新建 GPUI icons 行与共享 renderer 消费；不扩张 generic owner。

1. RED：旧 Settings 拒绝图标偏好；完整包校验/原子性/生命周期/CAS/导入/Workbench/批量测试。实现 Core 后 GREEN。
2. 新制轻彩 SVG；保留原资产，构建分发 JSON。验证完整角色与原版字节。
3. 接入共享 renderer、插件 UI 与设置同步；实际 Window 验证原版、轻彩、List/Grid/Miller、标签、媒体、更新/恢复、多窗与独立重启。
4. 文档、格式/Clippy/相关测试；build 38 签名 ZIP/隔离启动；原 profile 重启；精确中文提交和正常 push。

验收证据记录到 `docs/aegis/work/2026-12-08-icon-plugins/`。Windows、Finder Services、冻结配色与原 DS_Store 不在范围。
</spec-entry>
