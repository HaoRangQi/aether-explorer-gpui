<spec-entry category="quality" keywords="liquid-glass,t07,native,independent-review,accessibility,window-effects" date="2026-12-05" source="git:47443e5b5ca35f4a46032878da339a1f8ca2f86b;docs/aegis/plans/2026-12-05-liquid-glass.md:176;docs/aegis/plans/2026-12-05-liquid-glass.md:392;docs/aegis/plans/2026-12-05-liquid-glass.md:549;crates/aether-platform-macos/src/appearance.rs:139;crates/aether-gpui/src/views/appearance/native.rs:72">

# T07 独立代码质量预审

当前源码问题：**Critical 0 / Important 0 / Minor 0**。冻结候选通过本次静态代码质量预审，未确认需要返修的源码缺陷。**T07 整体仍未通过**：最终 Native-only Root 修改后的真实帧、原生系统合成可见性及 off 颜色兼容场景尚未完成；宿主锁屏是该部分的实际阻断。

本结论仅覆盖下述冻结源码与静态合同。既有测试日志支持其各自执行范围；effect 已 attach、类存在和历史 marker 均不能证明当前候选的 Native 材质可见。

## Findings First

| 级别 | 未关闭源码发现 | 判断 |
| --- | --- | --- |
| Critical | 0 | 未发现崩溃、越界所有权或跨线程 AppKit 调用的已证缺陷 |
| Important | 0 | 未发现本次失败恢复、系统 revision、互斥来源及 Root 分支的已证合同偏离 |
| Minor | 0 | 未发现值得新增返修任务的局部质量问题 |

宿主阻断与缺少最终视觉证据不计为源码缺陷，也不降低相应验收要求。解锁后仍须由原 owner 执行已编译的最终场景；若 sibling 的实际原生材质仍不可见，按 T07 记录 `NativeFailed`、保留可操作实色并继续修复，不能因 `applied=true` 进入 T08。

## 实际审查范围

分支 `HaoRangQi/lgp`，BASE/HEAD 均为 `47443e5b5ca35f4a46032878da339a1f8ca2f86b`，评审其后的工作区候选。已读主方案 4.2、6.4、T07，`BASELINE-GOVERNANCE.md`、本 work record 的 `10-intent.md` 和 `t07-context.md`。

- 完整检查 7 个 tracked 源码文件的 diff：`app.rs`、`ui_test.rs`、`ui_test/runner.rs`、`views/appearance.rs`、`views/glass/integration.rs`、`views/glass/mod.rs`、平台 `appearance.rs`。
- 完整读取 7 个新增 Rust 文件：`views/appearance/native.rs`，`ui_test/runner/liquid_glass_native.rs` 及其 `compatibility.rs`、`lifecycle.rs`、`policy.rs`，平台 `appearance/accessibility.rs`、`appearance/testing.rs`。
- 连同两个完整 appearance 父模块，共逐行读过 9 个相关模块、2,283 行；其余大文件按完整 diff 和直接调用的连贯区段检查。直接依赖包括 render 顺序、原 appearance observer、设置失效入口、旧壁纸层、`GlassState` 提交/paint feedback、`FrameGate` 和真实帧 helper。
- 只读核实活动依赖 GPUI Fast 0.1.19 的背景 setter，以及 GPUI Base 0.11.0 的 Root instance style refinement；对照现有 `NativePreview`、`DragTracker` 等主线程 owner 模式。

未改源码，未运行 Cargo、GUI、target 清理或 Git 提交；唯一写入文件为本报告。既有独立测试不重复执行。`.workflow/` 不存在，未发现可复用的该目录工作会话。

## 静态合同核对

**AppKit 所有权和失败收口保持在 WindowEffects。** owner 在任何 GPUI 背景 setter 前保存原 `opaque/background` 和 GPUI `contentView`；`apply` 将所有非 applied 结果统一收敛到 remove + restore；`Drop` 先停 observer，再移除 effect 和恢复窗口（`appearance.rs:103–150,336–358`）。`attach_effect` 只在材质类型变化或 effect 缺失时重建，重新核实同父关系及原 content 身份，成功后才透明化；没有替换生产 GPUI `contentView`、first responder 或使用 `effectIsInteractive`（`:209–309`）。测试背景窗设置自己的 contentView，属于隔离对照，不是第二个 Explorer effect owner（`appearance/testing.rs:254–300`）。

**通知和偏好刷新边界明确。** owner 初建读取 `SystemAppearance`，其字段包括 `increase_contrast`；后续只在系统 revision 改变时重读（`appearance.rs:47–79,119–122,169–177`）。observer 订阅 NSWorkspace 自己的 notificationCenter，显式传 mainQueue；回调只递增 watch revision，token 与 block 留在主线程 owner，先 removeObserver 再释放（`appearance/accessibility.rs:12–53,64–80`）。UI 端通过弱实体及窗口句柄消费 watch，在既有 GPUI 调度中更新，不从 AppKit 回调重入 Explorer；每窗独立订阅，不覆盖用户设置意图（`views/appearance/native.rs:19–69`）。

**状态、renderer 与背景顺序正确。** NativeRevision 分开记录 mode、requested source 与 system revision；opacity 不进入 effect 重建入口，原 `transparency` 设置仍通知正常渲染（`native.rs:11–16,80–87`；`app.rs:652–666`）。更新顺序为 GPUI Opaque → applied=false → owner apply/restore → 仅成功后 GPUI Transparent；错误路径不会继续保留 applied=true，恢复后也没有再用 Opaque setter 把原背景覆盖成黑（`native.rs:72–132`）。这与实际 GPUI setter 同时更新 renderer、NSWindow opaque/background 的合同一致（`gpui-fast-macos-0.1.19/src/window.rs:1933–1949`）。

**统一 resolver 负责互斥来源。** `glass_decision` 输入保留用户 requested、系统 policy、真实 capability/applied 和现有 wallpaper phase；workspace 与 wallpaper 准入消费同一 resolver（`native.rs:152–165`；`appearance.rs:325–349`；`glass/integration.rs:258–294`）。`native_supported` 来自 LiquidGlass class capability，不再被 Solid 的 `status.supported=true` 覆盖（`native.rs:30–34,121–130`）。原 `native_glass_requested` helper 及单一重复测试已退役；原 resolver 的 unsupported/failed native 不选 wallpaper、wallpaper 不受 native 状态干扰的测试仍保留（`glass/mod.rs:1073–1122,1147–1220`）。

**PaintReady 名称退役没有删除真实 paint 门槛。** BASE 中该 enum 只出现在声明、resolver 的 Loading 分支及测试列表，没有生产赋值。当前上传成功仍只进入 Prepared；真实 finalizer 经 deferred feedback 才进入 Visible，失败为 sticky FrameGate，晚回报仍校验 epoch/generation（`glass/mod.rs:845–893`；`glass/surface.rs:203–233,320–373`；`glass/integration.rs:584–601`）。没有将 texture create 成功当作 WallpaperLens 生效。

**Root 修改只在 effective Native 生效。** 现有 deferred 调度设置透明 instance background；Solid 撤销该 override，恢复组件默认样式，而不是把所有模式无条件清底（`native.rs:135–149`）。旧 off + wallpaper 的 workspace alpha 0.92 和壁纸 opacity 0.18 路径保留（`appearance.rs:325–335`；`views/mod.rs:307–320`）。最终像素是否保持原观感仍由待执行的 compatibility 场景判定，静态分支核对不替代该证据。

## 原生测试的覆盖及边界

新增场景读取生产 owner 的普通值，包括 effect/content/firstResponder identity、frame、同父 z-order、最终 opaque/background 和 revision；没有另造 effect owner 来自证（`appearance/testing.rs:112–215`）。

- policy 通过生产 NSWorkspace center 发主线程和后台通知，检查两个窗口的实色恢复、用户意图、统一 reason、重新启用和 mainQueue delivery（`liquid_glass_native/policy.rs:4–130`）。这是受控偏好 override + 真实通知链；真实宿主偏好切换仍在 T09。
- lifecycle 检查 opacity/appearance 不换 effect、resize 跟随；在最终 UI setter 之后检查 Appearance Err 和 attach failure 的 opaque/background 恢复，并验证下一次失效后的恢复；Drop 后验证 capture 释放、无新 delivery 和原窗口状态（`lifecycle.rs:3–194`）。故障恢复夹具通过清 revision 触发重试，不据此宣称存在无条件自动重试策略。
- compatibility 已实现 off-20、off-100、off-wallpaper 的最终 NSWindow、Root override、alpha 和像素前后对照，同时输出 scene 与系统图；该代码编译通过，尚未在最终候选上运行（`compatibility.rs:3–166`）。它检查本候选原生往返前后的兼容，不能替代人工检查原观感。
- capture 先等待真实 `on_next_frame`，再按精确 window number await 系统 `screencapture`；入口显式要求 app active + window visible，未用通用 runner 的 `simulate_next_frame` 证明原生帧（`liquid_glass_native.rs:74–141,174–190`；`liquid_glass.rs:482–507`）。on-light、on-dark 和 hidden-effect transparent-only 对照均有入口，图像是否显示原生材质仍需实际查看。

## 已直接核对的证据

以下均直接读取原始 checkpoint、JSON 或日志摘录；没有仅凭实现方结论认定通过。路径前缀为 `/tmp/aether-liquid-glass-proof/`。

| 证据 | 核对结果与有效范围 |
| --- | --- |
| `t07-candidate-checkpoint.json:3–31` | `DONE_WITH_CONCERNS`，task_complete=false；记录 exact commands、exit 和 4 项最终待验 |
| `t07-platform-final-test.log:43–107` | 55 passed / 0 failed，3 个既有 ignored；覆盖平台测试，不证明合成视觉 |
| `t07-gpui-final-test.log:230` | 222 passed / 0 failed；223→222 对应重复 helper 测试退役，互斥 resolver 测试仍在 |
| `t07-default-final-check.log:3` | 默认 all-targets check 完成，4.63 s |
| `t07-final-visual-build.log:2` | visual-test build 完成，18.95 s；两个最终构建日志无 warning/error |
| `t07-candidate-checkpoint.json:14–17` | fmt/diff exit 0；本 reviewer 未重跑 Cargo 或格式化命令 |
| `t07-red-policy.json:7` | 旧实现忽略设置未变的 Reduce Transparency，effect 残留、opaque=false |
| `t07-red-failure.json:7` | 旧实现 Appearance Err 后残留 effect/透明状态，background_restored=false |
| `t07-red-restore.json:7` | 旧实现 Native→Solid 后原背景被 Opaque setter 覆盖为黑 |
| `t07-native-product.json:2–14` | 历史 passed=true，6181 ms，6 markers；在最终 Root 修复前，仅支持当时执行的生命周期合同 |
| `t07-native-gui/cua-screen-locked-response.json:2–33` | 精确 PID 27229 / window 142826 返回 screen_locked，全部输入 refused；frontmost PID 470 为 loginwindow |

未独立复看已有 PNG。已知旧候选全实色的 `t07-native-opaque-root/` 图不能作为 Native 视觉通过证据；本次没有最终系统图可接受。解锁后的原 owner 仍需完成 checkpoint 的最终真实帧、light/dark 与隐藏 effect 对照、off 像素场景，以及最终候选的 policy/failure/restore/Drop marker。

## 复杂度与架构判断

tracked 源码 diff 为 +269 / −167 行；7 个新增 Rust 文件共 1,378 行，总计 +1,647 / −167 行。主要增量是隔离原生验收与普通值探针；生产平台 `appearance.rs` 从 241 行增至 426 行，通知拆为 81 行模块，UI bridge 拆为 204 行模块。`update_window_effects` 为 62 行，`attach_effect` 为 59 行，职责边界可以辨认。

本次没有文件新跨越 800 行。既有 `app.rs` 1,390 行仅改一项失效分支；runner 861 行只加注册；glass/mod.rs 1,222 行减少无生产 producer 的 enum/test 分支；integration.rs 771 行只接 resolver。后台成像、cohort/回收、颜色与 AppKit effect 各自仍由原 owner 负责；新增 watch task 只作弱引用 UI 消费，renderer adapter 未改变。复杂度增加有 T07 恢复和真实验收的具体用途，建议保留现有拆分并观察，不新增平台化重构任务。

架构对齐结果：**aligned**。WindowEffects、VisualAssets/GlassState、theme 的唯一所有权保持；原分散 native helper 和空阶段已退役。durable owner、互斥来源、renderer adapter 的 ADR 及 DESIGN/STATUS 回填已排在 T11，当前未回填不作为 T07 缺陷。

静态预审置信度 B：候选源码、直接依赖和原始证据已核对，未确认源码缺陷。T07 验收状态保持 `needs-verification`，其恢复条件是宿主解锁后原 owner 完成上述最终场景与实际图像判定。T08–T11 尚未执行，本报告不授予越过 T07 门槛的依据。

</spec-entry>
