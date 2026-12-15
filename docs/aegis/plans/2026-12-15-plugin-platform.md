# 从独立插件接入表面绘制

<spec-entry category="arch" keywords="plugins,services,slots,geometry" date="2026-12-15" source="a91f2c1, docs/research/2026-12-15-deepseek-harness.md, crates/aether-gpui/src/views/glass/pipeline.rs">

分支 `feature/plugin-platform` 从 MD3 预览版 `a91f2c1` 开始。保留原版分支、用户数据和既有代码插件的安装与审阅流程。

1. 在 `aether-plugin-protocol` 和公开 SDK 增加独立的 Component 接口。通过清单测试先确认旧版本拒绝该接口。以 `examples/plugin-refraction` 实现服务，输入只有几何参数。用真实 helper 测试错误响应、停用、身份变更和时间预算。
2. 在 `aether-core/src/material_plugins.rs` 根据包声明解析服务依赖、具名子槽和列表贡献。先测乱序安装、传递依赖、循环、禁用、替换和重启。安装状态保留在原注册表，生效状态按窗口投影，持久偏好不随依赖消失。
3. `views/glass` 只负责遮罩、网格插值、取样和合成。`views/settings` 和 `views/plugins` 共享当前投影。验证缺包、停用、恢复和普通浏览，独立测量 128 MiB 账本与 250 ms 软截止。旧 JSON 不会取得代码运行权限。
4. 以同一个应用二进制验证最小资源和完整目录。打包可编辑示例、SDK、原生截图和使用说明，验证签名与独立配置，回收本轮临时缓存。
5. 用 API 0.4 处理版本化行为。按目标和包身份绑定有效实现，环绕层顺序进入、逆序退出，动态代理可提前返回，每个目标只允许一个替代实现。用独立组件测试调用顺序、越界、撤销和回退，再接入窗口样式和表面参数。计算留在后台，仅在输入、主题或实现变化时重算。系统无障碍约束始终由窗口执行。

沿用进程外 Wasmtime。逐像素跨进程传输会在一百万采样点上产生大量序列化与分配。先用边缘加密的固定网格传递形变和明暗数据，按实际误差和运行时间决定精度。保留文件和系统窗口操作的原有权限边界。

</spec-entry>
