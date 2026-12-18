# yh-5 当前检查点

## 最新交付：4fcf81e（Apple Silicon）

- 试用：`/Users/macos/Downloads/Aether-Plugin-Preview-4fcf81e-arm64.dmg`。完整版含 11 个官方代码包，最小版从空外置目录开始。两款均为正常构建，本机临时签名，未经 Apple 公证。
- 开发：沿用 `/Users/macos/Downloads/Aether-Plugin-SDK-1f6eddf-arm64.zip`。本次未改插件接口，旧预览也保留供对照。版本与签名见[交付清单](evidence/delivery-4fcf81e.json)。
- [水波窗口 7 项](evidence/surface-contrast-4fcf81e.json)通过。高反差网格在 93 ms 内判定 8 档均不可读，撤回整组纹理，显示实体材质。浅色模式将模糊度调至 85 后，三处水波在 220 ms 内全尺寸恢复，最低对比度均达到 4.5。
- `f04dc43` 补齐独立 SDK 夹具，原 [5 项归档及命令替代测试](evidence/archive-external-f04dc43.txt)全部通过。复验入口见[归档开发指南](../../../plugins/archive-and-overrides.md)。
- [回收临时构建目录](evidence/cleanup-4fcf81e.txt)后，[只读映像复验](evidence/startup-4fcf81e.json)确认两款应用均到达首帧，数据库独立，5 个 Wasm 组件正常返回并退出。

**仍待实机验收**：桌面用户配合一次真实 macOS 锁屏和解锁，检查隐藏释放与重新绘制；提供 Windows 桌面和原生构建入口，验收同一套插件。最小化恢复和构建脚本测试分别不能替代这两项。

## 上一版：1f6eddf（保留供对照）

- `/Users/macos/Downloads/Aether-Plugin-Preview-1f6eddf-arm64.dmg`：打开 `Aether Plugin Preview.app` 试用 11 个官方代码包，或用 `Aether Minimal Preview.app` 从空外置目录开始。两款应用未启用 `visual-test`，使用独立配置。本机 ad-hoc 签名，未经 Apple 公证。
- `/Users/macos/Downloads/Aether-Plugin-SDK-1f6eddf-arm64.zip`：6 份独立工程及可安装包、公开 SDK、WIT、CLI、开发指南与验证报告。可从压缩包的 `README.md` 进入水波示例。
- [清理后启动](evidence/startup-v06.json)：两款应用均从只读映像到达首帧。完整版助手执行折射、模型列表和远程筛选；最小版助手执行外置的暮色代理与柔光环绕。5 个组件均正常退出。
- [缓存记录](evidence/cleanup-v06.log)：`target` 从 18,537,372 KiB 降至 699,972 KiB。旧编译目录和旧版制品已移入回收站，未清空；磁盘实测可用约 23.7 GiB。`dist` 保留 build63 和正式应用。

## 1f6eddf 的 AI、远程筛选和实际窗口恢复

`feature/plugin-platform` 从 `a92088f` 接续。可选的 [AI 请求与响应适配](../../../plugins/ai-codecs.md)和[远程目录筛选](../../../plugins/remote-visibility.md)均已接入实际应用。宿主保留连接、凭据、任务与最终确认；未安装时沿用旧入口，已启用的组件失败时终止当前操作。完整职责见[迁移台账](../../../plugins/rendering-algorithms.md)。

[独立审查](review-ai-codec.md)中的阻塞上传、可信权限说明两项已修复。实际 Wasm 处理 4 MiB 临界请求和成功响应，使用本地 HTTP 夹具。远程选择逻辑接入 SFTP、FTP 和 WebDAV 的共同出口；本地 WebDAV 夹具验证 1,028 项跨批读取、撤权、取消和失败不返回部分目录。

macOS 可见窗口已通过透明度、壁纸、默认折射、第三方水波、AI 授权和官方包场景共 37 项。水波首绘 107 ms、最小化释放后恢复 145 ms，下一次设置变化回到全尺寸，在浅色模糊背景下三处表面均实测对比度 ≥ 4.5。高反差原图使用显式透明度，不能据此推断其自动对比度也已通过。

当时缺少独立归档测试包，高反差原图的自动对比度还会超时。后续处理和分版本数据见[验收证据](90-evidence.md)。

## 历史基线：ae9ad3e

- `ae9ad3e` 当时交付九包与零包预览和四组件 SDK；其 `target/plugin-platform-delivery-ae9ad3e` 目录后来已移入回收站。
- 已完成：接手核对；第 1–3 项已有实现与真实消费证据核对；第 4 项详细接口、整数 / 分数 RED→GREEN、103 项玻璃回归、两个独立 Wasm 完整 CPU 用例；正常构建、Clippy、fmt、文档与成品验收。
- 新反例已关闭：`raster_admission_uses_the_surfaces_fractional_quantization` 已 RED→GREEN。准入直接复用 `FieldSpec` 的 round / 百万 scale 量化；103 项玻璃回归和真实 Wasm 通过。自适应比例在预算内确定，reduced 模式保持 0.5；原 bounds、总预算不变。
- 缓存：旧 `target/debug` 1,293,328 KiB 与本轮 build 14,302,980 KiB、guests 486,208 KiB、旧 stage 617,676 KiB 及旧包已移入回收站。仅保留最新约 611 MiB 交付及约 21 MiB 证据；`target` 约 632 MiB。回收站未清空，物理可用约 28 GiB。后续需构建时显式使用本轮 `target/plugin-platform-fjW6X1wP/build`，不创建 `target/debug`。

## 原始六项目标的实际状态

| 原始目标 | 当前可支持的结论 | 未关闭部分 |
| --- | --- | --- |
| 开放通用行为重载接口（behavior override） | API 0.4 replace、独占规则、两个真实消费者已落地 | 全平台验收依赖下列桌面条件 |
| 动态代理（dynamic proxy）机制 | 按输入 / 主题转交或提前返回，独立 Wasm 已验证 | 同上 |
| 环绕（wrapping/extension）机制 | 有序进入、逆序退出及可撤销子槽已落地 | 同上 |
| 第三方渲染算法接口的详细设计与实现 | 百万采样、分数量化、默认 / 第三方完整 CPU 渲染、macOS 可见合成及最小化恢复通过 | 真实锁屏和 Windows |
| 逐步把宿主功能迁到插件侧 | 光学、原生样式策略、工具栏、色卡、AI 格式和远程目录筛选已有实际插件消费者 | HTTP、SSH、FTP、凭据、文件事务和窗口仍由宿主管理；未选插件时保留原用法 |
| 通用框架落地 | 同一安装、授权、撤销与行为链，11 个官方代码包、6 个仓库外独立构建的 SDK 组件 | 跨平台验收仍待 Windows 和锁屏条件 |

## 已退休的产物（ae9ad3e，映像已退出，两份文件均已移入回收站）

- `/Users/macos/Downloads/Aether-Plugin-Preview-ae9ad3e-arm64.dmg`：两款正常 app，未启用 `visual-test`；完整九包与最小零外置包，本机 ad-hoc 签名，未经公证。
- `/Users/macos/Downloads/Aether-Plugin-SDK-ae9ad3e-arm64.zip`：四份独立源码、公开 WIT、CLI、可安装包、完整接口文档与证据。
- 当时两款 app 均从只读 `/Volumes/Aether Plugin Platform` 到达首帧并创建各自临时独立数据库；映像中的 helper 运行真实 API 0.3 Wasm，返回 28,227 值并正常退出。
- 关键证据已复制到本目录 `evidence/`，不依赖被回收的编译目录。

## 续接依据

开始于 `feature/plugin-platform@bd1d601`。计划见 `docs/aegis/plans/2026-12-15-plugin-platform-acceptance.md`。待办的唯一动态记录为 claude-mem 列表「yh-5 真正插件化接续」。不得把旧的透明度失败报告当作已通过，不重跑相同候选上已有效的无关检查。

原透镜参考仅在 `cfg(test)`；材质精确匹配包和服务。生产绘制没有参考算法兜底；最小版外置 0 包不等于所有可选依赖已移出。旧 `surface-services` 只覆盖服务与设置，本轮另加真实窗口的三槽、最小化、对比度、卸载断言。新的 `passed=true` 报告与旧锁屏失败证据分开保留。
