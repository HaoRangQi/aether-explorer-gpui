# 玻璃胶囊局部试点 - Evidence

## 当前源码验证（2026-12-17）

| 检查 | 结果 | 证据 |
| --- | --- | --- |
| `cargo test --locked -p aether-gpui --features glass-pilot,visual-test --lib -j 2` | 339 passed、0 failed、2 ignored | `evidence/tests.log` |
| `cargo build --locked -p aether-gpui --features glass-pilot,visual-test --example glass_pilot -j 2` | exit 0 | `evidence/build.log` |
| 对同一 lib/example 的 `cargo clippy ... -- -D warnings` | exit 0；此前 unit 绑定告警已清理 | `evidence/clippy.log` |
| `cargo check --locked -p aether-gpui --lib -j 2` | 默认构建 exit 0 | `evidence/default-check.log` |
| `cargo fmt --all -- --check` | exit 0 | 本轮终端验证 |
| 修改的 vendor 文件 `rustfmt --edition 2024 --check --config skip_children=true` | exit 0 | 本轮终端验证 |
| 原生示例 `--verify` | exit 0；指针、方向键、120 帧动态背景 | `evidence/verification.json` |
| `scripts/build-glass-pilot.sh`、`codesign --verify --deep --strict` | arm64 App，本地签名验证通过 | `evidence/package.log` |

## 图像与观察

- `evidence/checker-light.png`：GPUI 原始渲染图；验证代码检查明暗格红通道差值大于 30。图片查看链路曾把它显示成横条，不能据此改 renderer。
- `evidence/lines-light.png`：细线/文字。原底板不弯折背景，磨砂版模糊文字，折射版使胶囊边缘的细线和文字变形，图标保持清晰。
- `evidence/colors-light.png`、`evidence/colors-dark.png`：彩色背景浅深主题。折射版更清透，边缘呈现厚度和轻微色散；深色背景上折射观感较细线浅色场景弱。
- `evidence/after-motion.png`：120 帧之后的原生输出。墙钟时间包含固定 timer 等待、事件调度与渲染，不转换成 FPS，不当作 GPU 耗时。
- `evidence/without-glass.png`：示例模拟减少透明度的普通底板对照；不等同于真实系统开关的运行中刷新验收。
- `evidence/os-pilot-light.png`、`evidence/os-pilot-dark.png`：本轮 Cua Driver 的 WindowServer 截图，已实看。浅色图确认棋盘格正常、折射组网格图标选中；深色图确认细线场景和浅色图标。
- 真实像素点击与键盘输入后，截图中的选中项发生改变。示例的 AX 树仅有窗口和原生窗口按钮，因此不宣称 AX/VoiceOver 完整可操作。

## 交付与边界

- `dist/Aether Glass Pilot.app`、`dist/Aether Glass Pilot.zip`。独立 Bundle ID；不访问用户的文件浏览器 profile，不覆盖正式 App/DMG。
- GPU 回归直接验证：前景不进透镜、范围外像素不变、圆角保留背景、重复帧无反馈、移动背景同帧更新、输出纹理随 GlassPane drop 释放。
- 完整独立 vendor rustfmt 失败原因是其原有测试模块引用不存在的 `../../../../gpui/src/fast/rounded_clip_fixtures.rs`。未修改上游测试集合以绕过该问题，也未把独立 vendor 全套测试称为通过。
- 两项需外部 Wasm 工件的既有测试跳过；Windows、叠层玻璃、整条工具栏性能、辅助功能运行中刷新及锁屏恢复未在本轮完成。
- 独立架构只读复核因模型服务 HTTP 524 超时中断，未返回有效结论，不将其称为通过或产品测试失败。推广到产品前仍需完成复核，并独立处理失败回退、系统状态刷新、多槽与后台窗口生命周期，以及区域采样成本。
