# yh-5 当前检查点

## TodoCheckpointDraft

- 当前：已交付源代码 `ae9ad3e` 的正常双预览与 SDK，并完成缓存清理；原始目标仍有下列开放项，不能汇报“都完成了”。
- 已完成：接手核对；第 1–3 项已有实现与真实消费证据核对；第 4 项详细接口、整数 / 分数 RED→GREEN、103 项玻璃回归、两个独立 Wasm 完整 CPU 用例；正常构建、Clippy、fmt、文档与成品验收。
- 新反例已关闭：`raster_admission_uses_the_surfaces_fractional_quantization` 已 RED→GREEN。准入直接复用 `FieldSpec` 的 round / 百万 scale 量化；103 项玻璃回归和真实 Wasm 通过。自适应比例在预算内确定，reduced 模式保持 0.5；原 bounds、总预算不变。
- 下一步：Mac 解锁并保持目标窗口可见后，完成透明度、恢复和第三方可见渲染；提供真实 Windows 桌面入口后完成原生运行；主代理继续设计并迁出 AI / Remote 等剩余增强功能，保留其配置、凭据、任务和恢复合同。
- 外部依赖：Mac 解锁并保持桌面可见；真实 Windows 的桌面 / 构建连接入口。
- 缓存：旧 `target/debug` 1,293,328 KiB 与本轮 build 14,302,980 KiB、guests 486,208 KiB、旧 stage 617,676 KiB 及旧包已移入回收站。仅保留最新约 611 MiB 交付及约 21 MiB 证据；`target` 约 632 MiB。回收站未清空，物理可用约 28 GiB。后续需构建时显式使用本轮 `target/plugin-platform-fjW6X1wP/build`，不创建 `target/debug`。

## 原始六项目标的实际状态

| 原始目标 | 当前可支持的结论 | 未关闭部分 |
| --- | --- | --- |
| 开放通用行为重载接口（behavior override） | API 0.4 replace、独占规则、两个真实消费者已落地 | 全平台验收依赖下列桌面条件 |
| 动态代理（dynamic proxy）机制 | 按输入 / 主题转交或提前返回，独立 Wasm 已验证 | 同上 |
| 环绕（wrapping/extension）机制 | 有序进入、逆序退出及可撤销子槽已落地 | 同上 |
| 第三方渲染算法接口的详细设计与实现 | 详细合同、百万采样与分数量化、默认 / 第三方完整 CPU 渲染通过 | 真实可见桌面与 Windows 验收 |
| 把仍由宿主实现的功能（原生玻璃/壁纸折射算法、其他增强功能）逐步迁移到插件侧 | 自有光学、原生样式策略、行为增强、工具栏和色卡已有实际插件路径；系统句柄与通用合成保持宿主 owner | AI / Remote 等旧增强逻辑仍在宿主，需各自的公共能力和兼容迁移 |
| 通用插件化框架的完整落地，而不是仅做示例插件 | 公共安装、组合、撤销、九包分发、独立 SDK 与空目录启动已有真实消费者 | 目标 Windows 和可见桌面的完整验收仍未完成 |

## 最新可用产物

- `/Users/macos/Downloads/Aether-Plugin-Preview-ae9ad3e-arm64.dmg`：两款正常 app，未启用 `visual-test`；完整九包与最小零外置包，本机 ad-hoc 签名，未经公证。
- `/Users/macos/Downloads/Aether-Plugin-SDK-ae9ad3e-arm64.zip`：四份独立源码、公开 WIT、CLI、可安装包、完整接口文档与证据。
- 编译缓存移走后，两款 app 均从只读 `/Volumes/Aether Plugin Platform` 到达首帧并创建各自临时独立数据库；映像中的 helper 运行真实 API 0.3 Wasm，返回 28,227 值并正常退出。最新映像保持挂载；旧插件平台映像已无强制选项地退出，用户原正式 / MD3 实例保留。
- 关键证据已复制到本目录 `evidence/`，不依赖被回收的编译目录。

## ResumeStateHint

开始于 `feature/plugin-platform@bd1d601`。计划见 `docs/aegis/plans/2026-12-15-plugin-platform-acceptance.md`。待办的唯一动态记录为 claude-mem 列表「yh-5 真正插件化接续」。不得把旧的透明度失败报告当作已通过，不重跑相同候选上已有效的无关检查。

当前会话 UUID 为 `01a277e4-1b43-7f32-beb7-0e587215e8d3`，已按授权真正重启为 PID 27160。命令行明确包含 `-c model_reasoning_effort="xhigh"`，不含 `max` 选项；重启后的工具和检查正常。之前 `/model` 只改显示的失败保留在历史证据，不作为当前参数结论。

独立 reviewer 已确认：生产透镜参考只在 `cfg(test)`；无会话时生产 `Work` 返回失败；材质精确匹配包和服务；行为链有两个真实消费端且无 sample ID 特例。旧 AI / RemoteService 及 reqwest / ssh2 / suppaftp 仍在宿主，不能以最小版外置 0 包宣称全部迁出。`surface-services` 的成功不证明透明水波 Visible；部分旧材质验收允许系统无障碍回退。原生可见性仍独立未通过。

透明度 runner 已重建并实际运行。最新失败元组为 `(Loading, Some(Loading), false, false, true, true)`，窗口不可见，壁纸 source 和几何 provider 已就绪；与当前锁屏相符。此项等待真实桌面可见后复验，不绕过可见性策略。旧插件平台与壁纸 ADR 已同步现行交叉引用。正常主程序（无 `visual-test`）构建和全 targets 的 Clippy 也已通过，准备本地提交与最新成品。所有当前 Git 变更均属本任务；没有推送、合并或删除仓库文件。

## DriftCheckDraft

当前修复服务于公开算法合同，不增加运行时、状态 owner、隐式回退或新权限。原始六项目标和 a–d 清单全部保留。Decision: continue。
