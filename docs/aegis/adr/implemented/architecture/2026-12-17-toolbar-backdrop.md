# Agent Note: 工具栏材质的同帧 GPU 折射

Status: implemented

<spec-entry category="arch" keywords="toolbar,glass,metal,backdropRefraction,ownership" date="2026-12-17" source="docs/aegis/plans/2026-12-17-toolbar-backdrop.md；crates/aether-gpui/src/glass_pilot.rs；vendor/gpui-fast-apple/AETHER_PATCH.md">

## 问题

用户认可了[原生胶囊试点](../../../plans/2026-12-16-glass-capsule-pilot.md)的效果，但试点绕过了插件选择，准备失败还会影响主帧。正式接入要允许用户停用材质，兼容第三方样式，遵循系统降低透明度的偏好，并保留 Radio 和按钮的原有交互。

## 决定

复用现有 GPU owner，不添加另一条截图/CPU 流水线。ToolbarStyle 的 `backdropRefraction` 默认为 false，官方 1.1.0 包显式请求。macOS 正常构建提供该能力，只有有效材质和系统策略允许才绘制。未换行常用工具胶囊、目录视图和双栏控件共享同一 underlay；换行组保留原材质。Metal 准备失败标记当前实例失败并继续主帧，组件在后续绘制恢复普通底板，不无限重试。

渲染器沿圆角裁切子 Scene 查找 marker，采样时保留祖先背景并排除玻璃与后景。GPU 完成回调只写 Atomic 失败状态并发送一次 oneshot；UI future 唤醒静止窗口，丢弃失败 pane，恢复包内完整圆角、阴影和选区。停用、换包及系统降低透明度／提高对比度撤下输出。原按钮与 Radio 仍拥有布局、命中与键盘合同。

壁纸与工具栏折射的输入不同：原 `GlassState` 处理已加载壁纸，工具栏 GPU owner 处理应用当前 Scene。工具栏补丁不替换壁纸调度或新增 Settings owner；[原壁纸决定](2026-12-05-wallpaper-glass-port.md)的 renderer 边界只针对该壁纸流程。现在通过 Cargo patch 固定 `gpui-fast-apple` 0.1.19，并保留原 Apache-2.0 LICENSE。

## 备选方案

- 原生 NSGlassEffectView 可复用系统材质，但不等价于用户已认可的应用内同帧背景折射，不替换现有 renderer。
- 每帧 CPU 回读可直接处理图像，但引入同步、上传和自采样风险，不选。
- 按官方包 ID 强制启用最简单，却破坏通用贡献协议；增加可选数据字段，旧第三方包仍按旧样式绘制。

## 后果与边界

工具栏沿用[插件平台](2026-12-06-plugin-platform.md)的数据贡献与撤销规则，负责在 GPU 实际绘制效果。[材质协议测试](../../../../../crates/aether-core/tests/material_plugins.rs)核对缺省关闭、显式启用和拒绝非布尔值。背景超预算时仍须保留主帧。

[2026 年 12 月 18 日的 macOS 验收](../../../work/2026-12-17-toolbar-backdrop/90-evidence.md)通过 11 项材质检查和 23 项真实主窗口工具栏检查，覆盖启停、Radio 与方向键、换行、大字号、无障碍偏好和静止窗口设备错误回退。视觉对照使用已加载壁纸的浅色、深色主窗口，分别与关闭折射的原材质比较。早期静止窗口未释放纹理的失败保留在原记录中。[当时沿用的 build 66](../../../work/2026-12-17-toolbar-backdrop/20-checkpoint.md)未按最终源码重新打包，以上结果针对复验源码。

预算或设备故障可能经过一次过渡重绘才恢复底板。Windows 保留原声明式材质，不支持这一折射路径；层叠玻璃尚不支持。

每窗背景最多 8,388,608 像素，单个输出最多 2,097,152 像素。当前每个胶囊增加整窗背景 pass 和 compute；扩大范围前测量 GPU 时间并实现区域采样。120 帧的墙钟与驻留量只证明该输入下资源有界，不作为 FPS 或 GPU 性能结论。迁移到其他 renderer 版本时需要同时移植 marker、嵌套 Scene 与失败通知合同，重跑光学差分、静止恢复和主窗口验收。

</spec-entry>
