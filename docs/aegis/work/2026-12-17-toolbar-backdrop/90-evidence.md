# 工具栏折射玻璃正式接入 - Evidence

## Final native verification (2026-12-18)

- `target/toolbar-backdrop-acceptance/dec18-material/result.json`：通过，11 项材质主流程（官方包安装／卸载／启停、原生与壁纸 provider、资源释放、冲突导入及独立重启持久化）。
- `target/toolbar-backdrop-acceptance/resume-toolbar-final-2/result.json`：通过，23 项真实主窗口 toolbar-layout；包含 3 个 backdrop 的 120 帧有界驻留、无障碍释放与恢复、idle device-error 原材质回退、浅／深色已加载壁纸对照、Radio／方向键、换行、大字号、最小尺寸、隐藏工具恢复及独立重启布局。
- `target/toolbar-backdrop-acceptance/resume-toolbar-final-2/captures/toolbar-wallpaper-light.png`、`toolbar-wallpaper-dark.png`：主窗口已加载壁纸的浅／深视觉证据；对应 `*-material.png` 是关闭 backdrop 后的原材质对照。
- 初始诊断记录在 smoke 日志中：窗口 `Visible`、active，`CAMetalDisplayLink` attached；device-error 后窗口按预期进入隐藏／非 active 并释放输出纹理，随后 smoke 通过。
- `cargo fmt --all -- --check`、`git diff --check`：通过。
- `cargo test --locked -p aether-core --test material_plugins toolbar_backdrop -j 2`：1 passed。
- `cargo test --locked -p aether-gpui --features glass-pilot,visual-test --lib glass_pilot_backdrop_failure -j 2`：1 passed。

交付包沿用此前已签名的 `dist/toolbar-backdrop-66/Aether Explorer GPUI.app` 与 DMG；未触碰运行中的旧／新 App 或真实 profile。DMG SHA-256：`6d4f49a5dec930d03ad564168d233ad7753621473a0919dac3700095ce980fb7`。

## Resume verification (2026-12-18)

- `CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 cargo build --locked -p aether-gpui --features visual-test -j 2`：通过；同时补建 `aether-plugin-host` 后，材质审阅流程不再出现旧的通用配置错误。
- `cargo fmt --all -- --check`：通过。
- `cargo test --locked -p aether-core --test material_plugins toolbar_backdrop -j 2`：1 passed。
- `cargo test --locked -p aether-gpui --features glass-pilot,visual-test --lib glass_pilot_backdrop_failure -j 2`：1 passed。
- `cargo test --locked -p aether-gpui --features visual-test --lib ui_test::tests::native_window_opt_in_requires_the_explicit_value -j 2`：1 passed。
- `target/toolbar-backdrop-acceptance/resume-material/result3.json`：流程通过材质包安装/停用/启用、工具栏替换与原生 provider，最终停在壁纸 `GlassState`：`window.is_visible=false`、`phase=Loading`。
- `target/toolbar-backdrop-acceptance/visible-layout-1212/result.json`：可见窗口 opt-in 后执行到设备错误回退，仍因 idle 回调未释放 `(3, 374544)` 失败；不是成功证据。
- `target/toolbar-backdrop-acceptance/visible-layout-1211/result.json`：有界等待后工具栏插件重新启用仍为 `(3, 0)`；未放宽为通过。

此前因 renderer/display callback 缺失而产生的失败报告属于历史诊断记录，不作为当前验收结论；上面的真实主窗口重跑已覆盖并通过相同路径。

## EvidenceBundleDraft

- Artifact key: gpu-core
- Type: test
- Source: /tmp/toolbar-backdrop-final-tests.log
- Summary: 342 passed，0 failed，2 ignored；包含嵌套Scene和异步状态失败回归。最终错误唤醒修复后需补定向验证。
- Verifier: cargo

## EvidenceBundleDraft

- Artifact key: native-layout
- Type: test
- Source: target/toolbar-backdrop-acceptance/layout-green/result.json
- Summary: 22项通过；3胶囊374544B驻留；减少透明度/提高对比度、启停、静止错误通知与完整原材质像素相等、Radio键盘、大小字号与窄窗全通过。120帧4933ms为墙钟。
- Verifier: native GPUI runner
