# 玻璃胶囊局部试点 - Checkpoint

- Task ID: 2026-12-16-glass-capsule-pilot
- 归档：`c067908` 包含试点与后续工具栏接入。[试点证据](90-evidence.md)已解释棋盘格误判；[工具栏定向复核](../2026-12-17-toolbar-backdrop/review-final.md)范围不同，不补算超时的独立架构复核。
- 后续：以[交付状态](../../../STATUS.md)为准。

## 试点时点（2026-12-17）
- 当前阶段：局部原生对照、当前源码验证与独立 App 已完成；独立架构复核因模型服务 HTTP 524 超时中断，未得到有效结论。该故障不属于产品测试失败。
- 历史纠正：不存在的 `rendered_scene()` 调试调用已在上一会话清理。棋盘格原像素正常；本轮 WindowServer 截图也确认明暗格交替，无需修改背景 renderer。
- 本轮代码清理：去掉示例退出时的无效 unit 绑定；格式化 renderer 的新增纹理选择表达式。无算法、布局或持久化语义变更。
- 当前验证：GPUI 库 339 passed / 0 failed / 2 ignored；试点示例构建、Clippy `-D warnings`、默认库 check、workspace fmt 与修改的 vendor 文件格式检查均通过。
- 原生验收：同帧背景、前景隔离、胶囊范围外不变、重复帧无自采样、移动背景及输出纹理释放回归通过；示例验证了指针、方向键、120 帧动态背景与四种场景截图。
- 实机观察：WindowServer 浅深色截图已查看；实际像素点击与方向键改变选中项，场景/主题切换生效。GPUI 示例控件未出现在 AX 树中，不宣称屏幕阅读器验收完成。
- 产物：`dist/Aether Glass Pilot.app`（arm64，本地签名）与 `dist/Aether Glass Pilot.zip`（约 44 MiB）。正式 App/DMG 和真实 profile 未修改。
- 验证限制：独立 vendor 的全模块 rustfmt 被上游缺失的 `gpui/src/fast/rounded_clip_fixtures.rs` 相对引用阻断；未运行其独立全套测试。当前 GPU 回归在 aether-gpui 的真实 Metal 路径执行。两项外部 Wasm 测试未复跑。
- 范围限制：不是全工具栏性能验收；未测 Windows、层叠玻璃、屏幕阅读器、系统辅助功能运行中切换及锁屏恢复。未清理其他任务共用的 target 缓存。
- 当时的下一步：收束独立复核；向用户展示原图与独立 App。是否推广到正式工具栏由用户另行决定，不自动扩大试点。
