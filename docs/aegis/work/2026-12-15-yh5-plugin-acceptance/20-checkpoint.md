# yh-5 当前检查点

## TodoCheckpointDraft

- 当前：第 4 项量化修复已通过 103 项玻璃回归，继续真实 Wasm、最新宿主、原生可见性与第 5、6 项收尾。
- 已完成：接手核对；第 4 项的详细接口设计、整数边界两个 RED→GREEN、102 项玻璃回归与真实 Wasm 绘制；对应候选构建、Clippy 与 fmt 已通过。
- 新反例已关闭：`raster_admission_uses_the_surfaces_fractional_quantization` 已 RED→GREEN。准入直接复用 `FieldSpec` 的 round / 百万 scale 量化；103 项玻璃回归和真实 Wasm 通过。自适应比例在预算内确定，reduced 模式保持 0.5；原 bounds、总预算不变。
- 下一步：先读本检查点、原始意图和 reviewer 的 `review.md`；修分数采样；重建最新 visual-test；运行带可见性诊断的透明度场景；处理复审发现；制作最新成品并回收剩余编译缓存。
- 外部依赖：Mac 解锁并保持桌面可见；真实 Windows 的桌面 / 构建连接入口。
- 缓存：用户指定的 `target/debug` 为 1,293,328 KiB，已确认无打开文件后移到 `/Users/macos/.Trash/debug`，源目录不存在。继续只用 `target/plugin-platform-fjW6X1wP/build`（13,412,676 KiB），最终保留最新产物后回收。回收站未清空，物理可用空间约 29 GiB，不把搬移声称为物理释放。

## ResumeStateHint

开始于 `feature/plugin-platform@bd1d601`。计划见 `docs/aegis/plans/2026-12-15-plugin-platform-acceptance.md`。待办的唯一动态记录为 claude-mem 列表「yh-5 真正插件化接续」。不得把旧的透明度失败报告当作已通过，不重跑相同候选上已有效的无关检查。

当前会话 UUID 为 `01a277e4-1b43-7f32-beb7-0e587215e8d3`，已按授权真正重启为 PID 27160。命令行明确包含 `-c model_reasoning_effort="xhigh"`，不含 `max` 选项；重启后的工具和检查正常。之前 `/model` 只改显示的失败保留在历史证据，不作为当前参数结论。

独立 reviewer 已确认：生产透镜参考只在 `cfg(test)`；无会话时生产 `Work` 返回失败；材质精确匹配包和服务；行为链有两个真实消费端且无 sample ID 特例。旧 AI / RemoteService 及 reqwest / ssh2 / suppaftp 仍在宿主，不能以最小版外置 0 包宣称全部迁出。`surface-services` 的成功不证明透明水波 Visible；部分旧材质验收允许系统无障碍回退。原生可见性仍独立未通过。

透明度 runner 已重建并实际运行。最新失败元组为 `(Loading, Some(Loading), false, false, true, true)`，窗口不可见，壁纸 source 和几何 provider 已就绪；与当前锁屏相符。此项等待真实桌面可见后复验，不绕过可见性策略。旧插件平台与壁纸 ADR 已同步现行交叉引用。正常主程序（无 `visual-test`）构建和全 targets 的 Clippy 也已通过，准备本地提交与最新成品。所有当前 Git 变更均属本任务；没有推送、合并或删除仓库文件。

## DriftCheckDraft

当前修复服务于公开算法合同，不增加运行时、状态 owner、隐式回退或新权限。原始六项目标和 a–d 清单全部保留。Decision: continue。
