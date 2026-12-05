<spec-entry category="coding" keywords="liquid-glass,native,accessibility,window-effects" date="2026-12-05" source="docs/aegis/plans/2026-12-05-liquid-glass.md:T07;crates/aether-platform-macos/src/appearance.rs;crates/aether-gpui/src/views/appearance.rs">

# T07 执行交接

前置：T06 通过规格与独立质量审查并提交后才开始。本文件是后续任务输入，不表示 T07 已执行或通过。

目标：修复现有 `WindowEffects`，可靠接入系统原生玻璃，统一 requested/effective/reason，系统无障碍偏好刷新和故障恢复均有实际证据。随后仍须完成 T08–T11，不能以类存在或 scene 截图宣称原生玻璃已可见。

## T07 完整任务

Files：`aether-platform-macos/src/appearance.rs`、`views/appearance.rs`，现有 app observer 接线。

1. RED：reduce_transparency 在设置不变时仍触发 decision；native apply Err 后 applied=false 且 window opaque=true；LiquidGlass → Solid / wallpaper 后原 opaque/background 恢复。
2. 扩展 SystemAppearance 包含 increase_contrast；初次创建读取一次，监听 NSWorkspace 的 notificationCenter 的 NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification。不要错订到 default notificationCenter。明确使用 main queue 接收通知，不能因 token 由主线程持有就假定回调一定在主线程。observer token 留平台主线程 owner，Drop 时先 removeObserver。
3. 通知只增加系统偏好 revision/发送轻量事件；GPUI 窗口在已有 UI 调度中消费，不从 AppKit 回调重入正在渲染的 Explorer。所有窗口收到变化，恢复原开关意图。
4. 早退前比较包含系统 revision 的 decision key。分开“需要重建 effect”“只需更新 appearance/tint”“只需更新 GPUI 不透明度”；opacity 改变不 remove/recreate 原生 view。
5. 每个失败分支统一更新真实状态并恢复 window background；先有成功有效 effect 才设置 Transparent。保持 GPUI contentView / first responder 结构；不包装或替换 NSWindow.contentView。不使用仅 macOS 27 的 effectIsInteractive，除非单独版本/selector 检查且有对应测试。

验证：`cargo test -p aether-platform-macos --locked` 覆盖纯 policy；Native view 生命周期通过隔离 AppKit 原生测试覆盖。类存在只算能力，不等于截图上的 glass 已可见。

若现有 sibling 结构在本机原生测试不能呈现预期效果，记录 NativeFailed 并保留可操作实色；继续修复该结构的 frame/z-order/opacity。更换 GPUI contentView 的方案会影响依赖源码的输入/native-view/resize 合同，必须重新设计并补完整验证，不能作为小修直接落地。

## 已核实输入与容易误判的边界

- `WindowEffects` 是 AppKit 状态唯一 owner。新增 helper 可按职责拆到该模块下；不增加第二个平台 owner 或另造原生窗口替代 Explorer 验收。`VisualAssets` 持有它，`app.rs` 只桥接原有 UI 调度。
- `views/glass/mod.rs::resolve_glass` 已有决策表和单测。T07/T08 使用这一 resolver，收敛当前分散 native_applied 裁决；applied 必须来自真实 attach，不用请求值或类存在代替。wallpaper 阶段读取真实 GlassState。
- T06 的 `native_glass_requested` 只是互斥来源的临时 gating。完成统一桥后删除重复裁决，保留必要的 requested 意图检查。默认关闭、旧 transparency 数值语义及其余设置合同保持。
- 必须先创建 owner 捕获原 NSWindow 状态，再同步 GPUI renderer 为 Opaque，然后 apply；真实成功后才 Transparent。Fast 0.1.19 的 `set_background_appearance` 同时改 renderer、NSWindow.opaque 和 background，不能在恢复 original 后又用该 setter 覆盖原 background。失败与退出检查最终窗口状态。
- 当前 `apply` 每次 remove/recreate，set_appearance 失败可能保留旧 effect；attach 确认前已透明化；UI Err 未清 native_applied。均是本任务已定位的修复对象。
- 本机 SDK 核实：NSGlassEffectView regular=0、clear=1；它自己的 contentView 可用，不意味着允许重置 GPUI 的 contentView。effectIsInteractive 仅 27+，本轮不需使用。
- 平台已有 block2/tokio，Foundation 默认包含 NSNotification/NSOperation/block2；不新增依赖或更新 lock。NSWorkspace.notificationCenter 的 block observer 显式传 NSOperationQueue.mainQueue，Drop 先 removeObserver。
- 通知不得持有 Explorer 强引用，也不得重入渲染。偏好 revision 必须穿过早退 key；各窗口从原调度消费轻量消息。实际宿主偏好切换在 T09，不能永久改用户设置。

## 原生验收入口与证据要求

- 真实 Explorer：`tabs::ns_view` → `window_drag::view_geometry` 可获得 window_number；`window_drag::testing::post_pointer` 是本窗口 AppKit NSEvent。
- `liquid_glass::native_frames` 使用真实 on_next_frame。通用 runner 的 draw/key/text/wait 包含 simulate_next_frame，不可用于证明 native 生命周期或释放。
- test-support 快照放在生产 WindowEffects 所属模块，仅暴露普通值；检查 effect identity/frame/z-order、contentView、firstResponder、最终 opaque/background。opacity 更新不得换 effect；错误后恢复与重新启用必须实际执行。
- 生产 NSWorkspace.notificationCenter 分别从主/后台 post 通知，验证 revision、main-thread delivery；排空旧事件后 Drop 再 post，验证无新 delivery 且 capture 释放。不得只测试独立假 observer。
- 新 native runner 场景必须注册专属 marker 和 ui_test 原生可见例外。原生图必须系统合成 `os-native-*`；截图权限不可用时保留人工门槛，scene 只验壁纸/布局。
- 2026-12-05 主代理用 `/usr/bin/swift` 调用 `CGPreflightScreenCaptureAccess()`，exit 0、返回 true，未请求新权限。仍须在实际运行的隔离 Explorer 上验证系统截图内容，不能仅凭权限预检关闭视觉门槛。
- 本机为 macOS 27.0.1 / 26A434、M1 Pro、32 GiB、2×；最低 OS、Intel、1×、多 GPU 不得冒充已测。

## 工作纪律与交接

工作区 `/Users/macos/orca/workspaces/aether-explorer-gpui/lgp`，分支 `HaoRangQi/lgp`；隔离 profile `/tmp/aether-liquid-glass-profile`，证据 `/tmp/aether-liquid-glass-proof`。保留预存研究、计划和 docs 改动。实现 owner 独占源码、唯一 target、Cargo 与隔离 GUI；父代理独占整合 docs。你不是唯一协作者，不得回滚其他人的改动。

先给最小原子实施顺序与 RED 证据，再在本边界内执行。纯逻辑 strict RED/GREEN；既有证据不重复跑。构建产物只保留当前必要候选，删除前列精确清单，构建中禁止清理；不新增 target。不要操作日常应用 PID 15525 或真实 profile，不改 vendor/registry，不 fork GPUI，不 push/发布。

完成后停写并交实际命令/退出码/输出、专属 JSON/图片路径、保留的人工门槛、变更文件和最小未决项。父代理规格审查、独立质量审查与必要修复闭环后才提交并进入 T08。

</spec-entry>
