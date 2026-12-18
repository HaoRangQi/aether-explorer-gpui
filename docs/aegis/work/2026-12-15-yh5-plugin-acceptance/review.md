# yh-5 插件平台独立验收审查

<spec-entry category="quality" keywords="plugins,acceptance,surface,quantization,migration,evidence" date="2026-12-15" source="feature/plugin-platform@bd1d601；当前工作树 diff；下列源码和验收证据锚点；主代理重启前交接">

## 重要发现

### 1. P2 · 百万采样的分数几何仍被准入撤掉（基线缺陷，尚未关闭）

- **位置：** `crates/aether-gpui/src/views/glass/pipeline.rs:329–341`；对照 `optics.rs:283–299`。
- **条件：** 只有一个相交槽，原始逻辑幅面为 `2000.1 × 1999.9`，或交换两个轴，采样 scale 为 `0.5`。`FieldSpec` 用 `round` 得到公开 `SurfaceSpec { width: 1000, height: 1000, scale: 500000, ... }`，采样数恰为 `1,000,000`，合法；准入却用 `ceil` 得到 `1001 × 1000 = 1,001,000`，在最小比例处直接撤掉该槽。
- **影响：** 本次三个比较符修复正确恢复整数边界，但仍不能声称 `RasterPlan` 与 `FieldSpec` 对所有百万采样量化表面使用同一合同。实际布局传递原始幅面，`integration.rs:149–226` 没有先把请求幅面替换成整数几何，反例可进入产品路径。
- **最小修复：** 在原准入 owner 中复用 `FieldSpec::new(...).allocation()` 的量化和合法性口径，撤掉重复的 `ceil` 计数。继续保留原 `LensBounds`、总采样上限、CPU 账本、取消和截止；不增加协议或第二个量化 owner。
- **当前交接：** 主代理已采纳，`pipeline.rs:1213–1236` 已增加两个轴向的回归，并断言请求原 bounds 不变。重启前源码仍为 `ceil`；此新增测试的 RED、实现和 GREEN 均待主代理继续。此前 `yh5-glass-green.log` 与 `yh5-wasm-render.log` 不能证明这个更新后的候选已经通过。

### 2. 重要完成缺口 · 最小外置插件目录没有移除全部宿主可选功能（基线范围，已在新文档披露）

- **位置：** `crates/aether-gpui/src/services/mod.rs:22–23,58–63`；`crates/aether-core/Cargo.toml:16,23,27`；`crates/aether-core/src/remote.rs:305–319`；`crates/aether-core/src/ai/provider.rs:195–204`。
- **事实：** 主程序仍无条件构造 `RemoteService` 与 `AiService`，Core 仍直接依赖 `reqwest`、`ssh2`、`suppaftp`，并直接执行 SFTP / FTP / WebDAV 和 AI provider 请求。它们没有通过本次公开组件接口迁出。
- **影响：** 可以证明可选代码包外置、独立安装和按需运行，不能把最小包描述为“宿主已去除全部可选依赖”或“所有增强功能已插件化”。第 5 项的迁移已经实质推进，但仍有明确剩余项。
- **最小处理：** 保留新 `rendering-algorithms.md:116` 的迁移边界与实际后续 owner；不得为了收尾删除现有服务、配置、凭据或任务。若后续迁移这些能力，应先定义有真实消费者的版本化合同。

### 3. 重要证据缺口 · `passed=true` 的控件 / 策略场景不等于透明壁纸和水波已实际可见（基线证据边界）

- **位置：** `crates/aether-gpui/src/ui_test/runner/material_plugins.rs:805–867` 的 `surface-services`；同文件 `wallpaper_ready:213–221`。
- **事实：** `surface-services` 明确验证 `without-wallpaper` 的安装、控件、依赖与卸载；水波只检查当前 service ID 和控件，随后卸载，没有等待 `WallpaperPhase::Visible`。材质端到端的 `wallpaper_ready` 也允许 `ReduceTransparency` / `IncreaseContrast` 策略直接通过。
- **影响：** 这些报告是安装、有效快照、撤销和系统策略的有效证据，但不能单独作为透明折射或水波在真实桌面完成绘制的证据。`appearance-transparency/appearance-transparency.json` 仍为 `passed=false`，错误为 `transparent glass did not settle: (Loading, Some(Loading))`。真实 Windows 桌面仍没有运行证据。
- **最小处理：** 保持通过证据的原覆盖范围；可见性和 Windows 验收继续作为开放项。桌面条件具备后由主代理在实际消费者验证 `Visible`、当前快照、截图和恢复，不用单测或跨编译替代。

## 已解决的文档审查意见

原 `rendering-algorithms.md` 把“窗口隐藏 / 桌面锁屏”合写为“不启动计算”，证据范围过宽。主代理已改为按 `window.is_visible()` 的窗口可见性边界，并在 `:100` 明确锁屏后的可见性与恢复未验收。

进一步读取直接依赖后，GPUI 的 `is_visible` 并非 `NSWindow.isVisible`：`gpui-pre-0.3.14/src/window.rs:2659–2664` 说明它代表帧是否能显示，macOS 的值来自 `NSWindowOcclusionState::Visible`（`gpui-pre-macos-0.3.14/src/window.rs:3210–3216`）。本审查没有确证“锁屏仍启动计算”的产品 bug；正确结论是锁屏的实际行为和恢复证据不足。

## 第 4 项：接口设计与实际实现可支持的结论

**支持“真实、公开、有消费者的第三方几何算法接口”，尚不支持最终验收关闭。**

- API 0.3 WIT 与新文档一致：输入是逻辑宽高、半径、强度和两条采样轴，输出固定 `97 × 97 × 3` 个 `i16`；插件不接收壁纸、路径或系统窗口句柄。`protocol/src/ipc.rs:19–66,318–334` 校验公开幅面、序号、固定网格长度和非负 light；`host/src/surface.rs:20–36` 使用相同 scale 转换及采样轴。
- `runtime/src/session.rs:98–118,127–160` 提供同会话单在途、序号匹配、布局取消时排空、包撤销和迟到响应拒绝。注册表持弱引用；最后 owner 释放会销毁进程。`runtime/src/lib.rs:256–261` 的 Drop 是强制回收，不保证 guest 的 `deactivate` 必然执行，新文档已区分正常 `Shutdown`。
- `pipeline.rs:344–401` 继续限制三槽总采样数，`FieldCache::allocation_for` 限制当前场总额；原 MemoryLedger 的 128 MiB 与 WorkCheck 的共享 250 ms 截止没有提高。本次比较符不改变取消、原 bounds 或资源所有权。
- 已读有效日志：两项整数边界 RED；修复后 `102 passed / 0 failed / 1 ignored`；单独真实 Wasm 与三槽 CPU 流水线 `1 passed / 0 failed`，冷绘制 `140.025708 ms`，账本峰值 `27,674,924 B`，四幅面最大平均位移误差 `0.0265 px`，最大 P99 `0.0901 px`。
- 这些 Wasm 证据使用独立安装的默认折射包，不是宿主参考模型冒充插件执行。分数几何修复及其变化后的有效检查仍待完成。

## 第 5 项：迁移可支持的结论

**支持“默认折射算法和若干增强策略已实质迁出”，不支持“全部增强能力已迁出”。**

- 默认透镜位移、主体起伏、边缘高光在 `examples/plugin-refraction/src/{lib,optics}.rs`。生产 `views/glass/optics.rs:3–11` 不编译透镜参考模型；`pipeline.rs:604–620` 有会话才请求算法，生产缺会话返回 `ImageFailed`，没有偷偷执行旧透镜的分支。
- 宿主保留 SDF / coverage、网格插值、受限壁纸采样、调色、对比度与唯一纹理 / 调度 owner。它们是当前公共消费者，不是第二份折射算法。
- 原生玻璃的 `NativeStyle` 来自可安装材质，`resolved_native_style` 通过 API 0.4 链；`appearance/native.rs:108–151` 仍由平台桥持有系统调用。系统 renderer 与句柄留在平台侧符合权限和生命周期边界，不能把“移入 Wasm”作为此处完成条件。
- `sample.soften`、`sample.dusk` 通过同一公开行为链进入 surface 和 native 两个消费者；运行代码没有 sample ID 特例。工具栏样式与子槽已有独立安装、替换、撤销和重启证据。
- AI / Remote 的明确剩余迁移见重要发现 2；Windows 与真实可见绘制见重要发现 3。

## 第 6 项：通用框架可支持的结论

**支持“不是仅示例开关；通用的公共安装、运行与撤销链已落地”，不支持完整产品验收已关闭。**

- `material_plugins.rs:121–138` 按包 ID + service ID 解析当前内容 hash；`integration.rs:295–321` 依赖同一有效快照并在 provider 变化时清理会话和旧绘制，不对水波或默认折射包做专用路由。
- API 0.4 `Plan/Chain` 按目标、priority 和包 ID 定序，replace 在末端；宿主保存每层原输入，最多转交一次，并逆序 leave。`behavior-services.json` 和独立 Host 测试已验证动态代理 / 环绕 / 替代 / 撤销，两个实际消费者已有接线。
- `views/plugins/runtime.rs:82–123,155–181` 读取外置目录，缺目录返回空目录投影；本地包仍通过 `review_install_enabled` 和统一 Store / staging / helper 路径安装。撤销在 `installation.rs::stop_disabled → revoke_sessions`，并没有另一套示例安装 owner。
- 主代理提供的基线 SDK 四例仓库外重建、双预览 DMG 证据可继续支持公共 SDK 与外置分发；本审查没有重新运行这些构建。最小目录仅影响外置可安装 catalog，不代表 Core 静态依赖被卸载。
- 真实可见的第三方 surface、目标 Windows 桌面，以及修复后的新宿主 / 成品仍需各自证据，不能由既有控件报告代替。

## ADR / 基线需要同步的事实

1. `2026-12-15-behavior-components.md:16` 新增的“SurfaceSpec、FieldSpec、RasterPlan 使用同一个合同”须在分数几何修复通过后才能作为完整当前事实。
2. `2026-12-06-plugin-platform.md:49–51` 的 schema 1“只选宿主已有算法”应明确由 12 月 15 日组件 ADR supersede；保留历史取舍，增加当前合同交叉引用即可。其七包描述已有 archive 增量解释，当前 `plugins/official.json` 是九包，新增折射包也需当前事实锚点。
3. 壁纸 ADR 的 `:7`“Work 执行位移”应说明当前位移来自 API 0.3，Work 保留插值、采样和合成；Windows pending 状态保留。
4. 重启前主代理收到用户确认：`/model` 只改显示，实际请求仍发送 `max`。因此 `20-checkpoint.md:6` 和 `90-evidence.md` 中“已消除 max 来源 / 这是实际会话修改”不再成立。应按实际重启后的有效请求验证更新，不能仅凭状态栏宣布解决。HTTP 400 是客户端路由问题，不是产品测试失败。

## 交接与审查边界

- 本审查未运行 Cargo、GUI、清理或进程操作。除主代理最后明确授权的本文件外，没有修改源码或其他记录。
- 已阅读新透明度 runner diff：仅扩充超时诊断，增加 window visibility、service_failed、source 和 provider 状态；不改变成功条件。此变更没有新的执行证据，不计为透明度修复。
- 原整数比较符改动未发现新的安全 / 资源回收缺陷；分数几何发现属于原有准入口径不一致，当前修复待执行。
- 下一 owner 是主代理：实际以 `xhigh` 重启；运行新分数几何 RED；统一原准入计数；取得 GREEN 及受影响的真实 Wasm / 成品证据；再关闭可以关闭的条目。真实 macOS 桌面与 Windows 入口保持各自开放条件。
- 本文件是建议性独立审查，不授予任务完成、提交、发布或全六项验收通过。

</spec-entry>
