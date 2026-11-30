# 紧凑提示交付

2026-11-29完成。普通提示改为正文右下角360×64dp浮层，3秒自动关闭，X外围为48dp Wave·4dp剩余时间环。X立即关闭，新提示含相同文字重新计时；错误继续手动关闭。

应用包：`dist/Aether-Explorer-GPUI-macOS-arm64-20261129-compact-notice.zip`。正常产品：`dist/Aether Explorer GPUI.app`，版本0.1.0（build2），未启用visual-test。本机ad-hoc签名，尚未Apple公证。

验证：

- `notice-red.json`：旧横幅952.5dp，未满足紧凑要求。
- `notice-final.json`：6组提示专项通过。绘制进度94.6%→42.3%，3秒关闭、同文替换、立即关闭、窄屏长文、Reduce Motion及无绘制帧到期、错误保留通过。
- `notice-regression-standard.json`：15组标准交互通过。
- `notice-regression-polish.json`：19组界面回归通过。
- `cargo test --workspace --all-features --locked`：170通过，0失败，1忽略（既有原生终端fixture，本次提示改动未涉及终端平台代码）。
- `cargo fmt --all -- --check`与全特性Clippy通过。
- ZIP真实解包后`codesign --verify --deep --strict`通过。新版正常产品启动、首帧、可见窗口和原生截图已确认。

界面证据：`notice-final-captures/notice-countdown-middle.png`、`notice-final-captures/notice-narrow-long-message.png`、`compact-notice-product-native.png`。完整包、备份、PID和设置读回见`compact-notice-product-package.json`。

架构对齐：普通提示唯一owner为`views/chrome/notice.rs`，生产者统一调用`show_notice`，旧普通横幅和success分支已移除；错误owner与业务任务保持原语义。既有大文件只迁移调用，新owner147行，无依赖、设置或数据库字段变化。ADR和`DESIGN.md`已同步。当前范围完成，原生跨窗拖拽的既有权限验收缺口不在本轮关闭。
