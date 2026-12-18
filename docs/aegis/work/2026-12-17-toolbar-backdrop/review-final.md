# 工具栏折射最终定向审查

审查者：独立只读 agent `toolbar_backdrop_final_review`。范围：一次性 GPU 错误通知、静止窗口唤醒与释放、祖先背景差分断言及紧邻消费者；未运行 Cargo、GUI 或修改源码。

## 结论：定向范围没有阻塞项

- `backdrop_glass.rs:366–389`：Metal 回调只持有 `Arc<FailureState>`，先以 Release 写失败状态，再发送一次 oneshot 通知。UI 以 Acquire 读取，不在 GPU 线程访问窗口或线程局部状态。
- `glass_pilot.rs:110–120`：通知在主线程 executor 唤醒窗口。关闭窗口后的 handle 更新失败安全退出，不形成窗口强引用循环。
- `glass_pilot.rs:23–33`：下次绘制前丢弃失败 pane，恢复完整材质，不热循环重试。无 pane 时 renderer 释放背景纹理。
- 祖先背景差分测试保持 child 不变，仅改变 root 背景；内部采样点的 shader coverage 为 1，不能靠透明输出露出 root 来假通过。
- 原生失败用例在原始 residency 归零前仅等待 timer；主动截图位于断言之后，不会以截图重绘替代通知。系统偶发重绘未单独计数。
- `appearance::testing` 的模块导出与覆盖均受 `test-support` 限制；正常包读取真实系统偏好。

## 已消费的证据

- `/tmp/toolbar-backdrop-notify-tests.log`：5 passed，0 failed。
- `/tmp/toolbar-backdrop-final-tests.log`：342 passed，0 failed，2 ignored。
- `target/toolbar-backdrop-acceptance/layout-green/result.json`：22 项通过，包括静止错误恢复、完整材质像素相等、Radio／键盘、插件与无障碍生命周期。
- `fallback.clone()` 改为 `fallback` 是 `Background: Copy` 的等价 Clippy 修正，不改变以上证据。

## 架构与性能边界

与计划及 `DESIGN.md` 对齐。工具栏 Scene/GPU owner 与原壁纸 `GlassState` 的输入和职责不同，没有第二个 Settings owner、系统权限或输入处理路径。3 个输出纹理共 374,544 B，120 帧墙钟 4,933 ms；这不是 GPU 时间或 FPS。每个胶囊仍增加整窗背景 pass 与 compute，扩大范围前需测量 GPU 时间并优化区域采样。

主 owner 继续负责壁纸环境浅深视觉、`plugin-materials`、正常签名包及交付验证。
