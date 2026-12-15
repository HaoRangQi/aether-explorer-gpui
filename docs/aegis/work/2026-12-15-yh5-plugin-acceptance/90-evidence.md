# yh-5 验收证据

## 接手核对

- `git status --short --branch`：`feature/plugin-platform`，无未提交改动。
- `git log -10`：HEAD `bd1d601`，前一插件提交 `56c47a4`，与交接一致。
- 原几何消费证据：`target/plugin-platform-fjW6X1wP/acceptance.log`，Wasm 位移最大平均误差 0.0265 px、最大 P99 0.0901 px；三槽冷绘制 134.597583 ms，账本峰值 27,674,924 B。
- 已有效的安装与消费：同目录 `evidence/result.json`、`surface-services.json`、`behavior-services.json`，均 `passed=true`。
- 未通过：`appearance-transparency/appearance-transparency.json`，`passed=false`，`Loading` 未收敛。
- `ioreg`：2026-12-15 12:14（UTC+8）`CGSSessionScreenIsLocked=Yes`。`prepare_glass` 仅在 `window.is_visible()` 时预热。
- Windows 入口核查：Cua Spaces 空清单；Parallels service `Bus error`；VMware 运行 VM 为 0，注册项只有 FydeOS；Tailscale `NeedsLogin`；Spotlight 未找到 Windows VM 文件。
- 初始磁盘：`target` 约 9.9 GiB，本卷可用约 34 GiB。回收站搬移不等于物理磁盘释放，最终分别记录。

## 新候选验证

- `yh5-sample-red.log`：两个新增 surface 采样边界测试均按预期失败，分别暴露 `FieldSpec` 错误拒绝与 `RasterPlan` 丢槽。
- `yh5-glass-green.log`：在原 owner 统一 3 处比较后，102 项玻璃回归通过，0 失败；真实 Wasm 用例单独运行。
- `yh5-wasm-render.log`：独立 Wasm 和三槽完整 CPU 流水线通过，0 失败；冷绘制 140.025708 ms，账本峰值 27,674,924 B；四种幅面的最大平均位移误差 0.0265 px、最大 P99 0.0901 px。预算和 ABI 不变。
- 当前 Codex `/model` 菜单已选 Extra high，TUI 显示 `Model changed to auto/gpt-6.1-sol xhigh`，状态栏为 `routing group xhigh`。用户随后再次确认请求仍传 `max`；此显示证据不足以证明运行中请求参数已修复。已按用户授权准备显式 `model_reasoning_effort=xhigh` 的原会话重启。
- 架构事实同步到原行为组件 ADR；没有新增 owner、运行时或协议。`DESIGN.md` 的唯一窗口 / Store / 任务责任与预算不变。

原生可见性与成品验证仍在各自切片推进，不能由上述数值测试替代。

## 重启前新增证据

- `yh5-fractional-red.log`：分数几何反例按预期失败，实际 `plan.fields[0]=None`，期望合法 `1000 × 1000` 场。修复尚未实施，不能把先前整数候选的 GREEN 当作本反例已通过。
- 透明度 runner 追加诊断尚未运行；不能预先把锁屏与 `window.is_visible()` 的具体结果等同。
- `target/debug` 1,293,328 KiB，无 Git 跟踪文件、无 `lsof` 打开文件；`trash` 实际移动到 `/Users/macos/.Trash/debug`，随后源路径不存在。其余当前构建目录保留；本卷物理可用约 29 GiB。
- Orca 额外连接核查：只有本机与未连接的 `yanhuo12` SSH 项；配对环境为空，本项目在该 SSH 项的 setup 为空。仍没有真实 Windows 桌面连接证据。

## 重启后的当前候选

- 同一会话已真正重启为 PID 27160，实际启动选项验证 `explicit xhigh option: True`、`explicit max option: False`，恢复日志记录 `resume_submitted`。新进程首批工具执行成功。
- `RasterPlan.samples` 复用 `FieldSpec::new(...).allocation()`，撤掉 `ceil` 与重复单槽比较。普通自适应比例和显式 reduced 0.5 均按真实量化像素和原 bounds 验证，不把自适应比例锁为 0.5。
- `yh5-glass-final.log`：103 passed，0 failed，1 个真实 Wasm 用例单独运行。整数百万采样、两个轴向的分数几何、越界撤槽、总预算、缓存和取消回归均通过。
- 原插件平台与壁纸 ADR 已补现行组件合同和九包目录的交叉引用，保留历史取舍。
- `yh5-wasm-final.log`：当前量化候选的真实 Wasm 全流水线通过，冷绘制 132.668084 ms，账本峰值 27,674,924 B；位移误差保持最大平均 0.0265 px、最大 P99 0.0901 px。
- `yh5-third-party-render.log`：同宿主、同图像和参数分别安装默认折射 / 第三方水波，完整 CPU 输出像素不同，整组输出及账本归零通过。此测试只增加验证，不改变运行合同。
- 最新 `visual-test` 构建与 `Clippy -D warnings` 通过。`yh5-visibility/result.json` 仍为 `passed=false`，错误元组为 `(Loading, Some(Loading), false, false, true, true)`：窗口不可见、服务未标记失败、壁纸 source 与匹配 provider 均已就绪。`ioreg` 同时确认锁屏；可见窗口预热条件缺失，不能把该报告算作透明度通过。
- 已目视检查本次 GPUI 实际输出 `yh5-visibility/result.png`：基础浏览与实体回退可用，但没有可见折射效果。锁屏解除后的透明度 / 恢复仍由真实桌面场景完成。

## 最新正常成品与清理后健康检查

- 源代码提交：`ae9ad3e05543da8d5a25339ee5e99014e7dd0294`，仅本地 `feature/plugin-platform`，不推送 / 合并。
- 正常主程序不启用 `visual-test`，`yh5-normal-build.log` 与 `yh5-normal-clippy.log` 均成功；源格式、文档链接、保留证据和 Aegis 索引检查通过。
- `Aether-Plugin-Preview-ae9ad3e-arm64.dmg`：完整 app 九个代码包，最小 app 仅空 catalog；两款签名及包 CLI 验证通过，`hdiutil verify` 为 VALID。SDK ZIP 的 `unzip -tq` 无错误；四代码包与 CLI 签名通过。
- [清理后成品启动](evidence/startup.json)：两款 app 都从只读 DMG 到达首帧，使用不同独立配置；成品 helper 返回 28,227 个真实 Wasm 场值，正常 `Shutdown` 的 exit 为 0。该证据在 `target/debug` 和本轮 build 已不存在时获得，不依赖编译缓存。
- [交付元数据](evidence/delivery.json)记录实际路径、源提交、包数、正常 features、签名与未验收状态。
- [缓存搬移记录](evidence/cleanup.log)：本轮 build 14,302,980 KiB、guests 486,208 KiB、旧 stage 617,676 KiB 及旧 SDK / DMG 等已移入回收站。当前 `target` 约 632 MiB；物理可用约 28 GiB，回收站未清空。
- 旧 `/Volumes/Aether Plugin Preview` 已正常退出；最新 `/Volumes/Aether Plugin Platform` 保持只读挂载。用户原正式和两款 MD3 实例未终止。

## 可直接重读的关键日志

- [103 项玻璃回归](evidence/glass.log)。
- [独立 Wasm 与三槽完整流水线](evidence/wasm.log)。
- [同宿主第三方算法改变实际像素](evidence/third-party.log)。
- [仍失败的真实窗口可见性场景](evidence/visibility.json)。

源码修复、构建、分发与缓存已完成本轮闭环。Mac 可见性 / 恢复、真实 Windows 与 AI / Remote 等剩余迁移没有通过证据，仍属原始目标的未完成部分。
