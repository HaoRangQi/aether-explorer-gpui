# 文件图标包与原版恢复

Status: implemented

<spec-entry category="arch" keywords="icons,svg,plugins,settings,workbench" date="2026-12-08" source="用户icon插件要求；crates/aether-core/src/icon_plugins.rs；crates/aether-gpui/src/views/appearance/file_icons.rs">

## Decision

文件图标是带完整静态 SVG 的声明式 JSON 插件，沿 Settings 与 Store CAS 安装、启停和选择。`iconPlugins.active` 是唯一活动 ID；安装后显式“使用”切换，禁用或卸载活动包回原版。原版 SVG 原字节由构建脚本封装，既可作为完整包分发，也是默认恢复来源。新增轻彩包使用同一合同，外部包无需修改宿主即可贡献自己的几何。

Core 校验完整 19 角色、静态 SVG 子集和数量／大小上限。沿现有 quick-xml，不增加解析库。数据禁止脚本、文本、资源引用、实体、动画和 CSS；包不进入代码执行宿主。来源由安装入口赋予，设置导入去除 bundled，官方目录不覆盖同 ID 的本地包。

GPUI 每窗在既有设置同步点更新 `FileIconSet`，文件项只查分类与缓存，不在每行解析设置或读取磁盘。包内容变化即更换整套图像缓存，不依赖版本号；原来的全线程固定 SVG 缓存退役。共享文件图标入口覆盖 List、Grid、Miller 和预览；真实缩略图仍优先。文件夹色调表复用七色标签，标签圆点沿原 owner 保持。

工作台仅保存 `icons` ID，缺失或禁用依赖回原版并报告，不偷偷安装／启用。官方批量安装和启停把图标注册表纳入既有双 CAS 审阅，允许多个图标包启用但只选一个使用；启用全部不抢占图标选择。

## Alternatives

- 两个宿主枚举最少代码，但第三方不能提供图标数据，不满足插件交付。
- 任意 SVG 和外部文件资源方便直接复制设计稿，却引入路径、资源访问及版本迁移约束。静态内联子集使一个 JSON 可独立导入和恢复。
- 每行从 Settings 解析包容易接入，却把大 JSON 的重复解码带入列表渲染。每窗派生资源只在设置更新时刷新。
- 自动用最后安装包会让批量安装改变外观。与主题、语言一致，安装提供可选能力，使用是独立动作。

## Compatibility and evidence

旧 profile 缺字段默认原版，旧工作台无 `icons` 也恢复原版；无需数据库 schema 迁移。原文件类型映射、徽标位置、缩略图及七色优先级保持。SVG 限制是公开合同，扩充时应按版本兼容处理。

Core 合同／原子性／CAS／工作台测试和 GPUI 原版字节／同版本更新缓存测试位于 `tests/icon_plugins.rs` 与 `views/appearance/file_icons.rs`。真实 Window、独立重启及发行验证见[本轮证据](../../../work/2026-12-08-icon-plugins/90-evidence.md)。当前合同与用法同步到 [DESIGN](../../../../../DESIGN.md) 和[开发指南](../../../../plugins/icon-plugins.md)。
</spec-entry>
