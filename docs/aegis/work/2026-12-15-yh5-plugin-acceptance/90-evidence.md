# yh-5 验收证据

## 4fcf81e：本机成品与清理后复验

- [交付清单](evidence/delivery-4fcf81e.json)：源提交 `4fcf81eef833d4490b2d8d8c11661d06df6f2fe4`，两款 Apple Silicon 正常构建，`CFBundleVersion=6`。主程序与隔离助手分别签名，两个应用的 `codesign --verify --deep --strict` 均通过。映像大小 185,672,798 B，`hdiutil verify` 为 VALID。未改 SDK，仍使用 `1f6eddf` 的六组件压缩包。
- [回收记录](evidence/cleanup-4fcf81e.txt)：只把本轮无人占用的编译缓存和仓库外临时工程移入回收站。保留两版预览和验收材料，`target` 从 10,279,200 KiB 降至 1,327,780 KiB；物理可用空间约 13.7 GiB，回收站未清空。
- [只读映像复验](evidence/startup-4fcf81e.json)：清理后执行 `python3 target/plugin-platform-delivery-4fcf81e/verify.py target/plugin-platform-delivery-4fcf81e/delivery.json`，退出码 0。签名、源码版本、应用身份和目录包数匹配。11 包与 0 包主程序分别到达首帧，数据库路径不同。完整版助手返回 28,227 个折射场值、模型 `a` 和 `b` 及目录掩码 `[false, false, false, true, false]`；最小版助手从示例包执行浅色转交、深色亮度 78 和环绕强度 21、边缘 6。五次关闭均退出 0。界面安装、组合和重启证据与助手直调分列。

### 高反差背景：在原预算内判定可读性

- 旧 `live/surface-services/active.log` 第 31–33 行：第 8 档开始时已用 246 ms，250 ms 后 `Deadline`。新回归 `rejecting_seven_grades_on_the_first_pixel_costs_less_than_a_second_full_pass` 在旧实现中记录 1,941 次截止检查，直接绘制只需 548 次。逐行淘汰后，搜索检查数低于直接绘制的两倍，最终像素逐字节一致，账本归零。只提前拒绝，不提前接受；原有 4.5、128 MiB 和 250 ms 门槛均未调低或放宽。
- GPUI 常规测试 336 项通过，玻璃专项 105 项通过，两者有重合。另行执行 2 项真实 Wasm 流水线测试，冷绘 155.024666 ms，账本峰值 27,674,924 B；最大平均位移误差 0.0265 px，最大 P99 0.0901 px。正常和 `visual-test` 两种配置的 Clippy `--all-targets -- -D warnings`、格式检查及正常主程序与助手构建通过。
- [原生水波 7 项](evidence/surface-contrast-4fcf81e.json)及[阶段计时](evidence/surface-timings-4fcf81e.txt)：第 27 代原网格显式透明度首绘 112 ms；第 29 代最小化释放后恢复 76 ms。第 30 代零模糊原网格开启自动对比度，第一槽 8 档全部不合格，93 ms 时 `Readability`，整组撤回。第 32 代浅色模糊 85，220 ms 内恢复 1200 × 820 背景和三槽，三个槽均有实测值且最低对比度 ≥ 4.5。三种画面已目视核对。该场景替换旧的 6 项记录，不能与旧版 37 项直接相加。

### f04dc43：补齐五项外部归档验证

此前 5 项均因找不到独立包而无法运行。[复验脚本](../../../../crates/aether-plugin-host/tests/fixtures/archive-external/run.py)用公开 SDK 与 CLI 在仓库外构建三个包，原 `archive_external.rs` 断言未变。[实跑结果](evidence/archive-external-f04dc43.txt)：5 通过、0 失败、0 跳过。Stored ZIP 输出 580,763 B、6 个条目；另验相互冲突的两种启用顺序、更新回滚与卸载、精确替代和解除，以及非法 token 和未消费完输入均不提交输出。

### 仍待平台条件

真实 macOS 锁屏解锁需要用户在场；Windows 需要可用的原生桌面与构建入口。2026-12-15 21:29（UTC+8）再次查询 Cua，未列出可用 Space。最小化恢复及 Windows 脚本合同均未计作上述验收。

## 上一版本机成品 1f6eddf 与清理后复验

- [交付清单](evidence/delivery-v06.json)：本地 `feature/plugin-platform`，源提交 `1f6eddf7cbe90fd3c46eba06eb2a126c3180c028`。两个正常应用的签名与目录一致性校验通过；CLI 校验 11 个官方包与 6 个独立组件。`unzip -tq` 无错误，`hdiutil verify` 返回 VALID。使用 ad-hoc 签名，未经公证。
- [清理记录](evidence/cleanup-v06.log)：确认无进程占用，正常退出旧映像，使用系统回收站移走过期制品。`target/debug`、本轮 `build` 和仓库外临时工程均不存在时执行 `python3 target/plugin-platform-delivery-1f6eddf/verify.py target/plugin-platform-delivery-1f6eddf/delivery.json`，退出码 0。
- [只读映像复验](evidence/startup-v06.json)：完整版与最小版均到达首帧，使用不同的临时配置和数据库。完整版助手执行 API 0.3、0.5、0.6，依次得到 28,227 个场值、去重排序后的模型 `a` 和 `b`、掩码 `[false, false, false, true, false]`。最小版外置目录仅有空 catalog，助手从映像示例加载 API 0.4 的 `dusk` 和 `soften`：浅色转交、深色返回亮度 78，进入强度 42 → 21，返回边缘 12 → 6。5 次 `Shutdown` 均以 0 退出。
- 安装和组合另有[本轮真实运行时测试](evidence/sdk-components.log)、[本轮水波安装和撤销](evidence/surface-services.json)以及此前的[材质安装](evidence/material-baseline.json)、[行为组合](evidence/behavior-baseline.json)、[独立重启](evidence/restart-baseline.json)记录。最小版助手直调只验证外部组件执行，未把它计作通过界面安装，旧场景也未计入本轮 37 项。

## 1f6eddf：API 0.5 / 0.6 与恢复修复

本轮从 `a92088f` 接续。下方按时间保存的失败记录用于追溯，不代表后续候选仍处于同一状态。

- [独立 SDK 的 8 项真实组件测试](evidence/sdk-components.log)：六个工程在仓库外通过锁文件构建、打包和校验。默认折射与第三方水波输出不同，代理、环绕、替代和撤权均生效。AI 覆盖三个 provider、4 MiB 输入及恰好 4 MiB 请求输出、独占、更新和本地 HTTP。远程以本地 WebDAV 验证 1,028 项 → 1,025 项、禁用或撤权后 1,027 项、显示隐藏时 1,028 项，第二批错误不返回半目录。
- [真实 CPU 流水线 2 项](evidence/sdk-pipeline.log)：峰值 27,674,924 B，冷绘 142.55 ms，默认算法最大平均位移误差 0.0265 px，最大 P99 0.0901 px。另有 GPUI lib 335 项与 Core、Runtime、Protocol、Host、CLI 常规测试 498 项通过。
- Host 默认跳过的 29 项中，当时显式带包执行了上述 8 项、[ZIP 与文件命令 11 项](evidence/official-regression.log)、[元数据与输出错误恢复 5 项](evidence/legacy-regression.log)。另 5 项 `archive_external` 在 `f04dc43` 补齐独立组件后通过，结果见页首。Windows 构建脚本合同 16 项通过，9 项跳过；无原生 Windows 运行结果。
- macOS 可见窗口：[透明度 4 项](evidence/transparency.json)、[壁纸面板 11 项](evidence/wallpaper-panel.json)、[原生折射场景 7 项](evidence/liquid-glass-port.json)、[AI 授权 3 项](evidence/plugin-ai-codec.json)、[官方包 6 项](evidence/plugin-official.json)、[水波 6 项](evidence/surface-services.json)。官方命令改用真实复选框选择并核对名称和数量；原单击只移动焦点。11 包统一审阅、混合输入、预览、双文件对比和撤权后继续浏览通过。
- 水波恢复：全尺寸冷绘 261 ms 超时；单测先复现恢复帧宽度 64 而非 32。去掉固定等待，改为仅恢复这一代复用 `RasterPlan` 的 0.5 档。`live/surface-services/cold.log` 首绘 107 ms，恢复 145 ms（600 × 410 背景、三个槽），设置变化后 216 ms（1200 × 820 背景、三个槽）。截图已目视。显式透明度测试使用原始网格；自动对比度在浅色、模糊 85 下验证三槽非空且最低值 ≥ 4.5。高反差原网格开启自动对比度曾超时回退，不计为通过。
- 架构复核：`RemoteService::list` 在协议返回后释放会话锁，过滤空名、`.` 和 `..`，只传叶名。IPC 和 helper 校验批次与掩码，`Chain::evaluate` 复用原行为顺序和模式约束。目录截止包含组件启动；原始条目与顺序由 Core 保留。未新增网络入口、第二注册表或第二绘制调度器。
- `fmt`、两个独立示例格式、正常与 `visual-test` 两种 `--all-targets` Clippy `-D warnings`、正常主程序与助手构建通过。锁屏解锁与 Windows 桌面仍待实际环境。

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

## 历史成品 ae9ad3e 与清理后健康检查

- 源代码提交：`ae9ad3e05543da8d5a25339ee5e99014e7dd0294`，仅本地 `feature/plugin-platform`，不推送 / 合并。
- 正常主程序不启用 `visual-test`，`yh5-normal-build.log` 与 `yh5-normal-clippy.log` 均成功；源格式、文档链接、保留证据和 Aegis 索引检查通过。
- `Aether-Plugin-Preview-ae9ad3e-arm64.dmg`：完整 app 九个代码包，最小 app 仅空 catalog；两款签名及包 CLI 验证通过，`hdiutil verify` 为 VALID。SDK ZIP 的 `unzip -tq` 无错误；四代码包与 CLI 签名通过。
- [清理后成品启动](evidence/startup.json)：两款 app 都从只读 DMG 到达首帧，使用不同独立配置；成品 helper 返回 28,227 个真实 Wasm 场值，正常 `Shutdown` 的 exit 为 0。该证据在 `target/debug` 和本轮 build 已不存在时获得，不依赖编译缓存。
- [交付元数据](evidence/delivery.json)记录实际路径、源提交、包数、正常 features、签名与未验收状态。
- [缓存搬移记录](evidence/cleanup.log)：本轮 build 14,302,980 KiB、guests 486,208 KiB、旧 stage 617,676 KiB 及旧 SDK / DMG 等已移入回收站。当前 `target` 约 632 MiB；物理可用约 28 GiB，回收站未清空。
- 旧 `/Volumes/Aether Plugin Preview` 已正常退出；最新 `/Volumes/Aether Plugin Platform` 保持只读挂载。用户原正式和两款 MD3 实例未终止。

## 历史基线 ae9ad3e 的关键日志

- [103 项玻璃回归](evidence/glass.log)。
- [独立 Wasm 与三槽完整流水线](evidence/wasm.log)。
- [同宿主第三方算法改变实际像素](evidence/third-party.log)。
- [当时在锁屏状态下失败的可见性场景](evidence/visibility.json)。

当时未完成的可见窗口验收和 AI / Remote 迁移，后续结果见页首。真实锁屏解锁与 Windows 桌面仍待实际环境。

## AI codec 早期记录（后续结果见页首）

- `ai-codec-core.log`：Protocol / Core / Runtime 既有全回归通过；`ai-codec-build.log` 正常 GPUI、Host、CLI 构建通过。
- `ai-codec-ui-green.log`：Core mock HTTP 2 项、Protocol Buffer / IPC 2 项、Runtime 5 项，以及 GPUI 333 项通过，2 个真实表面用例沿原独立命令验证。Core 验证一次操作仅开一个 codec 会话、提示词三字段、凭据只在 HTTP、模型规范化与失败不回退。
- `ai-codec-upload-red.log`：Ready 后不再读取 stdin 的 helper 使旧上传超过 3 秒，回归按期失败；修复后 codec 超时 / 取消能终止并回收进程，原单帧超限编码后有效重试及关闭仍通过。
- `ai-codec-real-wasm.log`：三个真实独立 Wasm 用例通过。包括三个 provider 的三个操作、恰好 4 MiB 输入（Response 输出 4 MiB − 26 B）、更新撤销、撤权、再启用不复活旧会话、独占冲突原子拒绝，以及 Wasm → mock HTTP → Core 设置计划和模型列表。后续新增的恰好 4 MiB Request 输出用例仍需补验，不能以先前日志替代。
- [独立审查](review-ai-codec.md)复核上传 owner 与可信数据文案，R1 / R2 关闭；公开 API 0.5、独立 contribution 和迁移 ADR 已落地。
- 第一版 `plugin-ai-codec` 原生场景失败于测试没有切到「我的插件」，没有找到只在该分类出现的安装按钮。已修复测试准备路径，待复验；不作为产品安装失败结论。
- 2026-12-15 当前 `ioreg` 仍显示锁屏，透明度和恢复验收不冒充通过。用户指定的过期 `target/plugin-platform-delivery-ae9ad3e` 612 MiB 已用系统 trash 回收，原路径不存在；本轮缓存及 `dist/build63` 保留。
