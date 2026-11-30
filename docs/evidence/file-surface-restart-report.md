# 文件界面新版已重启

2026-11-28，Asia/Shanghai。

正常产品二进制通过 `cargo +1.99.1 build -p aether-gpui --locked` 构建（未启用 `visual-test`），已安装至 `dist/Aether Explorer GPUI.app`，签名严格校验退出 0。当前 PID 5145，已直接读取进程确认持续运行，启动日志为空。默认用户数据与设置沿用，没有切换到测试夹具。

旧包保存在 `dist/Aether Explorer GPUI - previous 20261128.app`。本轮没有删除用户文件。系统 LaunchServices 首次启动返回 -10810 后先恢复旧包，再正常退出旧进程，切换并直接启动正常产品可执行文件成功。

## 当前实际窗口

通过已获授权的截屏能力捕获目标窗口 109413，未执行受辅助功能权限限制的点击。`file-surface-product-native.png` 显示实际中文产品窗口：工具栏 AI 图标、侧栏真实存储空间卡、日期与相对日期同一行均可见。当前收藏页只有一项，不能用此图证明交替行或滚动条悬停行为。

## 验证结果

| 检查 | 结果 | 证据 |
| --- | --- | --- |
| Workspace 测试 | 152 passed，0 failed | `file-surface-workspace-tests-final.log` |
| 候选包标准流程重跑 | 15/15 PASS | `file-surface-standard-bundle-retry.json` |
| 候选包界面专项 | 16/16 PASS | `file-surface-polish-bundle.json` |
| 正常产品构建 | exit 0 | `file-surface-product-build.log` |
| 正常产品签名 | exit 0 | `file-surface-product-package.json` |
| 重启健康 | PID 5145 运行、日志为空、窗口可见 | `file-surface-product-restart.json` / `file-surface-product-native.png` |

## 尚未关闭的验证项

首轮包内标准流程在搜索清除按钮消失后的焦点断言失败；相同环境重跑通过。此前口头将其归因为缺少环境变量不准确，实际原因尚未定位。

界面专项已验证滚动条拖动及悬停前后几何不变；侧栏悬停截图未充分证明滑块已显示，显隐的视觉确认仍待完成。原生自动点击/按键验收受 macOS Accessibility 未授权限制（Orca 返回 `permission_denied`），未通过其它输入工具绕过。

本轮重启未改动源码，维护复杂度不变。已有 Settings、projection、sidebar、toolbar 所有权继续沿用；无需新增架构决策。重启请求已完成，整体 UI 视觉验收仍保留上述未关闭项。
