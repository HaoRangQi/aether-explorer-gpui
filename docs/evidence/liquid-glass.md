# 液态玻璃实施与验收

<spec-entry category="quality" keywords="liquid-glass,implementation,verification" date="2026-12-05" source="docs/aegis/plans/2026-12-05-liquid-glass.md;user-request-2026-12-05">

本轮按施工方案 T00 → T11 顺序实施，两条来源互斥，默认关闭。只有取得实际证据的门槛才记为通过。

## T00 基线

- 工作区：`/Users/macos/orca/workspaces/aether-explorer-gpui/lgp`；分支：`HaoRangQi/lgp`；HEAD：`f3848ef63ce851fc2173251bc954604ac7bcd837`。
- 预存改动：`docs/aegis/INDEX.md`，以及未跟踪的本轮研究、方案和附件。产品源码无预存改动。
- 隔离配置：`/tmp/aether-liquid-glass-profile`；原始证据：`/tmp/aether-liquid-glass-proof`。
- 构建目录：本工作区唯一的 `target/`；不复制历史候选，不替换已安装应用，不使用日常 profile。
- 开始时磁盘可用约 38 GiB；本任务过期编译产物清理后再继续大构建。

### 已确认的方案基线修正

`cargo tree -p aether-gpui -e features --locked --offline` 和 depth 2 依赖树均显示当前已启用 `gpui-fast 0.1.19`。`vendor/gpui-kit-material/Cargo.toml:53` 的默认 features 包含 `gpui-fast`，该 feature 传至 gpui-kit；`gpui-kit-0.11.0/src/lib.rs:100` 附近的 cfg 分支实际导出 fast。lock 同时包含 pre 不代表 pre 是活动后端。原方案及研究中“默认 gpui-pre 0.3.14”的判断不成立。

本轮保持现有正常 feature 合同，在实际活动的 Fast 后端重新核实 T02 的上传、mask、alpha、scene reuse 和回收，不切换渲染引擎，不修改 registry/vendor。此修正不减少任何验收项。

只读后端审核进一步确认原 atlas 路线的“两次 repaint”不能证明 GPU 同步。采用 `gpui_kit` 已导出的 `DynamicTexture`：新纹理整组 create 成功再提交，不逐成员 update front；唯一 TextureGroup owner 在部分失败、切源、过期与关闭时显式 remove。当前 facade 无需新增另一套 GPUI 依赖。根部装饰层在前景之前依次绘制 root、带原裁剪 wrapper 的 slots 与 finalizer，失败时以不透明 root 清底并重建全组 Material。方案第 2.1、4.3、6.4 和 T02 已按此修订，原故障、像素、输入与 100 次回收门槛保留。

源码证据（registry 只读，版本固定 0.1.19）：`gpui-fast/src/fast/dynamic_textures.rs:238–393,405–470` 的 create/paint/remove；`gpui-fast-apple/src/fast/dynamic_textures.rs:209–269,329–368` 的 BGRA8Unorm、staging-full 和 remove；`gpui-fast-apple/src/metal_renderer.rs:1234–1235` 的编码资源保留。handle 为 Copy 且无 Drop，backend map 为进程 static，窗口关闭不会自动清理，必须由应用 owner 负责。straight RGB shader 只把 coverage/opacity 乘到 alpha，CPU 圆角 coverage 不可重复套同轮廓 rounded clip。以上是源码核查，实际 GPU 探针进度另见 T02。

### 已取得的基线证据

- `cargo build -p aether-gpui --features visual-test --locked --offline`：exit 0，`Finished dev profile [unoptimized + debuginfo] target(s) in 3m 09s`。
- 独立参考算法：`rustc --edition 2024 --test docs/research/liquid-glass/optics_reference.rs -o /tmp/aether-glass-optics-tests`，23 passed / 0 failed。
- `before-light.png` 与 `before-dark.png` 位于上述 proof 目录，均为真实 native 窗口的 GPUI scene 截图；逻辑 1200×800，backing scale 2，原图 2400×1600，已实际查看，布局和文字清晰。不作为原生玻璃合成证据。
- 系统：macOS 27.0.1 / 26A434，MacBookPro18,3，8 逻辑核，32 GiB。
- `/usr/bin/time -l -p` 的同目录启动及截屏基线：light real 3.10s / user 1.54s / sys 0.15s / max RSS 180,551,680 bytes；dark real 3.20s / user 1.60s / sys 0.16s / max RSS 180,060,160 bytes。原始日志为 baseline-light.log / baseline-dark.log。这是启动和 scene readback 的测量，T10 另测交互与帧间隔。
- 当时宿主 load average 约 205 / 87 / 48；记录真实负载，不从该条件推出低负载性能结论。
- 相邻设置定制与 review-fixes 工作已闭合；没有恢复历史任务或改写其交付状态。

## T01 设置、纯决策与调度

- 设置 RED：首次 `cargo test -p aether-core --locked settings::tests::liquid_glass` 为 1 passed / 4 failed，缺少默认键与 Unknown preference；getter RED 分别显示空串/native、0/60 的差异。
- 纯决策与调度 RED：`cargo test -p aether-gpui --locked glass`，2 passed / 13 failed，均为预期断言失败。
- 设置 GREEN：`cargo test -p aether-core --locked settings`，exit 0，19 项通过。
- producer/consumer 回归：`cargo test -p aether-core --locked --lib --test settings_validation --test settings_customization --test storage --test ai_settings`，exit 0，44 项通过。
- GPUI 纯逻辑 GREEN：`cargo test -p aether-gpui --locked glass`，exit 0，15 项通过（4 项决策、11 项调度）；rustfmt 与 git diff 检查通过。
- 测试覆盖旧 JSON 缺字段、Store default+merge、新字段导出与重载、整数/float 整数等价、非法原子拒绝、原 revision 冲突、系统偏好优先级、来源互斥、只有 Visible 生效，以及 1,000 次请求、来源切换/关闭/失败时真实 running 的完整生命周期。generation 递增仍由后续窗口 owner 负责。
- 主代理规格审查与独立质量审查均通过，无未闭环问题。切片提交：`d53a881`（feat: 增加液态玻璃设置与纯状态调度）。未把尚未接 UI 的纯逻辑称为实际玻璃效果。

## T02 GPUI 接线探针

- adapter 与 owner/gate：`cargo test -p aether-gpui --locked --offline glass::surface::tests`，4 项通过。覆盖 RGBA/BGRA、straight alpha、坏尺寸/长度/溢出、部分 create 失败释放和 sticky failure。
- 新增直接 `image` 依赖后，`cargo check -p aether-gpui --offline` exit 0，lock 仅新增 `aether-gpui → image` 依赖边。场景注册与 AppKit 例外已实际命中专属 RED，未落入通用 smoke。
- 当前整组含不透明 root 与 4 个校准 slot。真实 Metal 像素已验证：输入 BGRA `[32,64,192,128]` 在黑底得到 RGBA `[96,32,16,255]`，在白底得到 `[223,159,143,255]`；父圆角、部分越界标签的完整 bounds 映射和不透明正文断言通过。
- 主代理实际查看 `/tmp/aether-liquid-glass-proof/scene-liquid-glass-raw.png`：红蓝正确、两个底色上的半透明校准符合断言，工具栏父圆角和标签裁剪正确，前景可见。
- 真实帧初跑暴露 Fast 0.1.19 的 `request_animation_frame` 帧外 `current_view` 前置条件；已改用公开 `on_next_frame + refresh`。Probe 输入独立派发事件，避免旧 runner helper 的 `simulate_next_frame` 提前触发退休回调。
- 最终 `cargo test -p aether-gpui --locked --offline glass`：19 passed；`cargo test -p aether-platform-macos --features test-support --locked --offline graphics_residency`：1 passed。最新 visual-test build、指定新增文件 rustfmt 与 diff 检查通过。
- [原生报告](liquid-glass/probe.json)：passed=true，12,875 ms，包含专属 `liquid-glass-probe-complete`。Material 按钮、中文输入、Enter、Tab/Shift-Tab、Escape、hover 和完整 down/drag/up 均通过原生事件派发路径；生命周期不调用模拟帧回调。
- [故障与驻留测量](liquid-glass/liquid-glass-measurements.json)：root+4slot 的每个 paint 位置分别故障，当帧与纯 Material 全图像素差均为 0；真实第 5 次未绘制整帧 update 报 staging queue full，真实帧后 update 恢复。
- 100 次替换循环 readback 数为 0；第 20/50/100 次 Metal 分配均为 79,822,848 bytes，退休后 79,740,928 bytes，与预热基线一致；同期 RSS 为 177,553,408 / 177,340,416 / 169,033,728 bytes。静止帧 root paint 计数 283 → 283；关闭后 owner created=removed=590，resident textures=0。
- 主代理已实际查看并保留 [raw](liquid-glass/scene-liquid-glass-raw.png)、[rounded](liquid-glass/scene-liquid-glass-rounded.png)、[paint failure](liquid-glass/scene-liquid-glass-paint-failure.png) 与 [stress final](liquid-glass/scene-liquid-glass-stress-final.png)。圆角 coverage 无重复圆角产生的暗边，失败帧没有残留彩条，最后替换颜色正确。
- 主代理最终规格审查与独立代码质量审查均通过，无 Critical / Important 发现；切片提交 `43c837f`。本机单 GPU 证据有效；Intel 多 GPU 上须核对实际 renderer 与测量对象的 registry ID。输入证据为 GPUI dispatch + 原生帧，硬件输入与 IME 候选交互仍由 T09 验收。

## T03 纯光学与参考对齐

- 原参考 23 项通过；移植后 17 项光学测试通过，补充 9 项数值与错误路径测试后，`cargo test -p aether-gpui --locked --offline glass::optics` 为 26 passed。最终 `cargo test -p aether-gpui --locked --offline glass` 为 45 passed，exit 0。指定文件 rustfmt 与 diff 检查通过。
- 新增断言验证参考已有行为，均直接 GREEN；没有修改参考公式或美术常数。覆盖 range 0/0.6/1、DPI 1/1.5/2、radius 0/14/半短边、2×2 小表面、朝内位移、上限、AA、非有限输入和溢出。`rounded_gate_is_needed` 保留。
- [数值报告](liquid-glass/optics-t03-comparison.json)：540 组配置、12,528,000 个像素与原参考比较，RGBA 最大差为 0；每组中心与四边 5 个探针的位移分量最大差为 0；既有参考 PNG 解码后的 RGBA 字节差为 0。280×160 表面中心位移随 range 0/0.6/1 为 0/0.732255328120/2.034042578112 逻辑像素。
- 主代理已实际查看[五类 fixture](liquid-glass/optics-t03-fixtures.png)和[参考一致图](liquid-glass/optics-t03-reference-match.png)：纯色稳定，中心网格随 range 增大弯曲，关闭色散的灰阶没有 RGB 彩边；0.15 最大测试色散下，斜线有 2,026 个像素的通道差超过 10/255。两图是纯算法证据，产品视觉仍由 T06/T09 验收。
- 主代理规格检查与独立质量审查均通过，无 Critical / Important。切片提交 `4e08cca`。BGRA helper 的重复实现由 T04/T05 收敛，当前没有双转换调用。

## T04 同源背景与 field 缓存

- 受限缓存 PNG 校验格式、声明/实际尺寸、8-bit 通道和解码长度，最大 2048²、文件 20 MiB；流式读取限额与 8 KiB reader，不重取原图或重复 blur。透明像素以 premultiplied 双线性采样复合到底布后，B 的 alpha 固定为 1。
- B 使用当前主题底布及实际 Fast 135° 渐变公式，壁纸强度沿用 0.18。root 与 lens 共享 B，ceil 后按两个轴的有效比例映射；真实 LensBounds 不参与控件布局量化。
- 最终 `env CARGO_INCREMENTAL=0 cargo test -p aether-gpui --locked --offline glass -- --nocapture`：exit 0，67 passed / 0 failed，无 warning；build 13.49s、test 8.93s。原子背景、PNG 和 field 测试均经历 RED → GREEN；期间修复任意 scale 的 ceil 多一行、共享 Arc 重复计量及真实 bounds 映射缺失。
- f32 field 对照保留的 f64 renderer：720 组、51,840,000 个通道字节，最大差 1 byte；真实 bounds 额外 6 组、5,628 个通道字节，最大差 0。缓存 hits=2 / builds=4，origin/grade 变化复用，size/range/radius/scale 变化重建，共享 Arc 容量只计一次。
- 分配前估算已交给 T05：最大 PNG 阶段 50 MiB + 8 KiB，包含 RGBA、raw、decoder 和 reader；B ≤ 8,000,000 bytes；field 为 16 bytes/sample，单 slot < 1M、三 slot 合计 ≤ 1M。image::Limits 不是进程 RSS 硬隔离，实际峰值仍由 T10 测量。
- 5 个文件的 rustfmt 与差异空白检查通过。主代理规格检查与独立质量审查均通过，无 Critical / Important / Minor；切片提交 `f22f0dc`。T05 的整组提交与 T06 的产品消费尚未执行。

## T05 有界流水线、内存准入与整组生命周期

- 最终 `env CARGO_INCREMENTAL=0 cargo test -p aether-gpui --locked --offline glass`：exit 0，89 passed / 0 failed，无 warning；build 14.00s、test 9.19s。六文件 `rustfmt --check` 与 `git diff --check` 通过。复用本候选有效证据，审查阶段未重复编译。
- request 仅替换轻量 pending；dispatch 先检查 running/Prepared/retired/visibility，再 checked reserve，成功后才 start/spawn。完成先归还真实 running、丢弃 stale 输出，再统一 dispatch；超时的 decoder 在真实返回前不腾槽。整组上传后仍为 Prepared，真实 paint 的 sticky gate 和 deferred 反馈通过才成为 Visible。
- 同一 250 ms 合作式 deadline 覆盖解码、B、field、最终对比度扫描和 BGRA，自有循环每 16 行检查共享取消代。BGRA 使用唯一 optics helper。静态失败同键不逐帧重试，隐藏/恢复不隐式重试；关闭或切源后旧 paint lease 立即失效。
- RAII ticket 随实际容量寿命移交，Vec 按 capacity、共享 Arc 不重复记账。三张真实 2048² PNG 更换测试中，每张 decode peak 为 50 MiB + 8 KiB；保留旧 source 时 ledger 峰值介于 66–128 MiB；最终关闭并释放 worker/scene lease 后 bytes 和 reservations 均为 0。这是自有容量账本证据，实际 RSS/GPU 与性能仍由 T10 验收。
- 已保留每个实际前景的最终最小 contrast，经生产输出至 paint snapshot 的测试验证，供后续验收读取。stale success 精确预算、NaN 失败去重、可见性恢复及旧 lease 失效均有定向 RED/GREEN。
- 主代理规格审查和独立质量审查通过，Critical / Important / Minor 均为 0；切片提交 `5e64530`。产品接线、真实视觉和性能仍分别由 T06、T09、T10 验收。

## T06 产品接线（已通过，47443e5）

已保留[完整产品报告](liquid-glass/t06-product.json)、[新窗构造合同](liquid-glass/t06-construction-contract.json)及 [dual-pane](liquid-glass/t06-dual-pane.json)、[directory-gestures](liquid-glass/t06-directory-gestures.json)、[theme-sidebar](liquid-glass/t06-theme-sidebar.json)、[zoom](liquid-glass/t06-zoom.json) 原始结果。代表 scene 为[侧栏](liquid-glass/scene-glass-product-sidebar.png)、[工具栏](liquid-glass/scene-glass-product-toolbar.png)、[活动标签](liquid-glass/scene-glass-product-active-tab.png)、[部分横滚](liquid-glass/scene-glass-product-active-tab-partial-scroll.png)、[拖拽 Material](liquid-glass/scene-glass-product-active-tab-drag-material.png)和[分离窗口](liquid-glass/scene-glass-product-active-tab-detached.png)。这些是 T06 壁纸/布局证据，Native 系统合成验收尚未执行。

- 唯一实现 owner 按 Sidebar → Toolbar → ActiveTab 顺序推进，保留原控件、语义 ID 和命中区。theme/source 的 4 项新增规则及几何量化均完成 RED/GREEN；Sidebar-only 候选的 glass 测试为 93 passed / 0 failed。
- 新产品场景在接线前实际命中 `glass product never reached Visible`，确认没有静默落入旧探针或通用场景。接线后未优化 debug 的最终 generation 10 在 255 ms 时触发 250 ms 软 deadline，正确显示 Material；主题过渡的旧代按共享取消标记退出。该结果不算视觉通过。
- 首轮 release 构建 exit 0，`Finished release profile [optimized] target(s) in 5m 17s`；当时完整接线尚未完成的 24 条 unused warning 仍须收口，不算最终零告警构建。唯一 `target/`、250 ms deadline 和产品默认不透明度均保留。
- Sidebar-only release 首轮真实场景报告 `/tmp/aether-liquid-glass-proof/t06-sidebar-release/product.json` 为 passed=true、697 ms，含专属 `liquid-glass-product-complete`。主代理已实际查看同目录的 `scene-glass-product-sidebar.png`：侧栏内部网格和斜线连续弯曲，文字图标清楚，正文不透明。该图只证明 GPUI scene 中的壁纸折射。
- 扩充回归后曾在初始主题过渡阶段触发 generation 16 的 250 ms deadline；隔离准备阶段后的唯一稳定 generation 2 仍出现 queue=0 ms、run=251 ms、elapsed=252 ms 的 deadline，不能将超时只归因于动画取消。失败报告保留。
- 阶段诊断候选 `/tmp/aether-liquid-glass-proof/t06-sidebar-stages/product.json`：passed=true、2,060 ms，Sidebar 几何/输入与专属完成标记全部通过。该轮 initial CPU 196 ms，resize CPU 166/174 ms，对比度扫描约 84 ms。滚动和分类展开/收起不增加 attempts；开合撤 slot、900↔1200 resize、Cmd-L/Escape 均通过。
- 主代理实际查看 900 宽稳定图与 1200 resize 首帧：稳定图折射与清晰前景并存；首帧全组回到 Material，无旧坐标纹理残留。唯一 RasterPlan 的起始 raster 上限已降至 1.0，UI 几何量化复用同一常数，实际 Request.backing_scale 仍为 2.0、逻辑 bounds 不变。代表 1200×800@2 的预算断言先 RED（原 B scale=1.4425 与期望 1.0 不符），再 GREEN；完整 glass 测试 94 passed / 0 failed、9.03 s，当前 25 条临时 unused warning 仍待完整接线收口。光学参数与 250 ms deadline 保留。Toolbar、ActiveTab 仍须顺序实际验证，T06 尚未通过。
- 1× 候选 Sidebar 全路径复验通过，CPU initial 68 ms、resize 39/83 ms。Toolbar 接线前的场景准确失败于 `toolbar did not produce a real lens`；接线后 `/tmp/aether-liquid-glass-proof/t06-toolbar-green/product.json` passed=true、2,133 ms，控件、错误状态、正文/status 不透明与 resize 标记通过。主代理实看 Toolbar 网格位移和 28 px 父圆角；同时确认 Sidebar 下圆角有细小暗点，故该轮不能算视觉通过。当前修复目标是产品 lens 的 coverage 在后台就地合成到同代 B，再上传；通用 straight-alpha adapter 和原始 optics 算法保持。
- 暗点修复单测先准确 RED（产品上传 alpha=0，期望 255），再 GREEN：仅在唯一 pipeline 内就地将 lens coverage 合成到同代同源 B，最终上传 opaque BGRA；不增加整幅分配，最终 contrast 扫描使用该最终图像。另一个几何 RED 证明 12.3 被错误量化为 12.0；修复后 Layout 保留 raw viewport/slot/mask/panel，GeometryKey 单独量化，Request 在 key 或输入 revision 变化时冻结 raw 几何，painter 使用当帧真实 bounds/mask。Toolbar raw 父几何变化时首帧回 Material 再刷新 wrapper。当前 97 项 glass 测试通过；实际 GPU 边缘与 Toolbar 圆角复验仍待本轮 release，未据单测关闭视觉门槛。
- 同候选 release 复验 `/tmp/aether-liquid-glass-proof/t06-aa-green/product.json`：passed=true、1,666 ms，包含 Sidebar、Toolbar 几何/输入与专属完成标记。主代理亲自查看 Toolbar 全图、Sidebar 下圆角细节与 Toolbar 父左右圆角细节：先前暗点已消失，父圆角干净，网格位移可见，文字/控件清晰，正文仍不透明。该轮 900/1200 宽 resize 的 CPU 为 65/85 ms，未触 250 ms deadline。Sidebar 与 Toolbar 视觉切片据此通过，接续 ActiveTab；T06 整项仍未关闭。
- ActiveTab 布局探针缺失的真实 RED → GREEN 已取得，`t06-active-layout-green/product.json` 为 1,116 ms，确认稳定 tab_id 与内层 34 px 背景。拖出新窗最初的 GPUI dispatch fixture 停在首个 move，未到资产断言；没有将其算作产品 RED。改用既有 `window_drag::testing::post_pointer` 向本测试窗发送 AppKit 事件、逐真实帧推进后，新窗实际创建，`t06-tear-off-appkit/product.json` 精确失败于复制 settings 未消费对应主题和壁纸 assets。该证据要求修复创建初始化合同，最终修法见下一条；完整产品视觉和五类回归仍待执行。
- 仅补主题/壁纸刷新后，同一断言仍 RED。最终诊断显示 detached 实际为 Store 中的 revision=0、dark、空 wallpaperUrl、无 wallpaper_source，与源窗 light/已有壁纸不符；根因是创建后覆盖被异步 bootstrap 回写。改为创建边界传可选继承快照、由唯一 bootstrap 选来源并复用原 done；原 `new/create_window` 入口仍从 Store 初始化，创建后覆写和下游补丁已删除。`t06-tear-off-bootstrap-green/product.json` 为 passed=true、2,032 ms，两个定向布局/资产 marker 通过；该局部场景没有完整产品完成 marker，不能代替尚待执行的 ActiveTab 全路径验收。
- 普通新窗与继承新窗合同已定向通过，记录为 `/tmp/aether-liquid-glass-proof/t06-window-settings-contract/product.json`：真实 AppKit tear-off 消费继承快照，随后原 `create_window` 入口仍从 Store 读取完整 values/revision/dark。
- ActiveTab 完整 release 场景仍因 `Readability` 未通过。精确诊断 `/tmp/aether-liquid-glass-proof/t06-active-contrast-release.log` 的 slot 2、candidate 7（alpha=1）最差 texel 为 (3,0)，窗口坐标 (246,7.5)，raw coverage=0、RGBA 全零。它在 r12 圆角外，最终像素只是同代 B=[193,209,208]，与 selected_fg=[71,105,96] 的 contrast=3.846324；原扫描误将不承载 Tab 前景的外部背景纳入。该 release 报告为 `t06-active-contrast-release/product.json`；同名 diagnostic 目录是此前 debug deadline 失败，二者不得混用。当前修复仅调整实际 surface 扫描域，仍须覆盖所有非零 coverage 的最终量化复合像素，保持 4.5 门槛、最多 8 个候选和主题颜色；尚未据诊断关闭门槛。

- 仅排除 coverage=0 后的 release 仍精确失败：`t06-contrast-domain-product.log` 的非零外缘 coverage=0.15091096、contrast=3.9380167，而同一候选全覆盖像素最小 contrast=4.5977546。最终在透明 Element 委托中登记 icon/title/close 的真实 bounds∩mask、稳定 tab_id 和实际颜色；每个前景域扩一 texel 后逐最终像素检查，partial AA 仍守 4.5。未增加布局容器，旧全域 Foregrounds 合同保留；缺失、非法、非空不可扫描域拒绝，完全 clip 单独表示。两个精确 RED 后，完整 glass 为 100 passed / 0 failed。
- 完整产品 release 报告 `/tmp/aether-liquid-glass-proof/t06-foreground-product/product.json`：passed=true、4,988 ms，10 个 marker 含 `liquid-glass-product-complete`。覆盖三个真实表面、切换/新建/关闭/重排、partial scroll、全缺席退休、拖拽 Material、Escape、真实 AppKit tear-off 与独立新窗。主代理已亲自查看 active-tab、partial-scroll、drag-material、detached 四图：文字与 close 清楚，AA 无暗点、scroll mask 无泄漏，正文不透明。初始/末次 CPU 为 89/84 ms；这仍不替代 T10 性能验收。
- 五类既有回归 adapter 的 E0521 已修，`t06-regression-adapter-green.log` 复核 100 passed / 0 failed、11.64 s。完整产品及 theme-sidebar、zoom、dual-pane、tab-windows、directory-gestures 仍待当前 release 候选执行；T06 规格与独立质量审查尚未关闭。
- 编译产物按删除前展示的精确清单清理：当前 Cargo/rustc 与隔离 GUI 停止后验证文件身份，只删除 5,837 个过期产物；target 从 12,587,040 降至 7,843,352 KiB，deps 从 8,802,868 降至 4,331,288 KiB，实际释放 4.52 GiB。当前 debug/test/release 及依赖闭包保留。清单与结果在 `/tmp/aether-liquid-glass-proof/build-cleanup/`；唯一 target 不变。
- 后续完整产品复验 `t06-regression-fixes-product/product.json` 通过。五类旧回归中 dual-pane（13 个 marker，3,513 ms）、directory-gestures（9 个 marker，9,769 ms）、theme-sidebar、zoom（8 个 marker，3,327 ms）已通过。release AX 读取改为命名控件的实际唯一 Label；zoom 先清空默认名称；源窗关闭后的等待改为实际存活窗口的真实帧，均保留原结果断言。tab-windows 已通过前 11 个原检查点，短目录投影仍失败，正在定位，不能据此声称 5/5。
- 纯 oracle 与诊断 getter 已按真实 consumer 局部 `cfg(test)` / `cfg(any(test, feature="visual-test"))`，没有模块级 dead-code 豁免。`t06-default-cfg-check.log` 的默认 `cargo check -p aether-gpui --locked --all-targets` exit 0，5.32 s；`t06-cfg-tests.log` 的 visual-test lib 为 220 passed / 0 failed，9.05 s。尚有 7 项待 T07/T08 接入的纯决策族 warning；最终 Clippy 零告警门槛尚未通过。
- 多窗口真实帧复验推进后，`t06-tab-anchor-diagnostic/product.json` 精确 RED：源 offset=-700、pitch=44、108 个 entries/keys、Ready、top=scroll-007，新窗为 offset=-704、pitch=44、相同 108 项、Ready、top=scroll-008。构造仍以默认 settings 起步，首帧按 40 px 恢复到 640，再变回 44 px 得到 704，符合实际值。修复限定为继承快照同时作为构造初值；None/Store 与唯一 bootstrap done 保持，原滚动算法和原断言保留。受影响合同与完整产品正在复验，尚未据定位关闭 T06。
- 构造初值修复后，`t06-initial-settings-product/product.json` 为 passed=true、4,416 ms、10 个完整 marker；`t06-initial-settings-construction-contract/product.json` 为 passed=true、1,436 ms、3 个 marker，含普通新窗从 Store 加载。主代理直接核对原始 JSON，并实看最新 active-tab 与 detached 图；正文/前景/clip 正常。浅色 ActiveTab 当前接近不透明 selected 底，T09 必须记录逐 slot 的实际 grade/tint/alpha 并检查可见折射，不能仅因 frame 存在声称视觉通过。tab-windows 的原 scroll-anchor 断言已通过；最后的失败创建注入尚未消费，继续定位原快捷键/焦点路径。
- `t06-tab-key-context/product.json` 精确 RED：can_transfer=true、page=Home、dialog=None、path_editing=false、dirty/saving=false，但 contexts=[]、action_available=false；binding 仍为 `aether::MoveTabToNewWindow`。`close_dialog` 无条件恢复仅在 Files 注册的 self.focus，导致 Home 的 Explorer 快捷键上下文丢失。最小修复限定为 Files 恢复 self.focus，其余页恢复已有 workspace_focus；不改 keymap、失败注入或转移断言。Files/Home 真实关弹窗与最后 tab-windows 正在复验。
- 焦点候选 `t06-tab-dialog-focus-green/product.json` 已通过 Files/Home context/action、实际 CmdT/CmdW、原失败创建与 repeated-release 等 22 个 marker；整项仍为 passed=false，最后的 overflow auto-scroll 原断言待修，未放宽 >60 px 的要求。主代理已直接读取原始 JSON。该候选完整 lib 为 220 passed / 0 failed、9.28 s，默认 all-targets check 为 4.07 s、release visual-test build 为 2m 04s，均 exit 0，仍有待 T07/T08 的 7 项 warning。
- 最后一处 RED 为 resize fixture 读取旧 viewport：cached edge.x=887.5，真实帧的 strip 为 x=239、width=556.5、right=795.5，拖动点实际在栏外。仅在 final resize 后等待 3 个真实帧再取坐标，保留生产 gestures、原 >60 px、stop/ownership 断言。最终[tab-windows 原始报告](liquid-glass/t06-tab-windows.json) passed=true、15,505 ms、24 个 marker、error=null，包含专属完成 marker；五类原回归至此全部通过。主代理直接核对 JSON 并查看最终第 0/3 张图，文字、close、mask 与不透明正文正常。最新 release 构建 exit 0、1m 56s；fmt/diff 检查通过。实现 owner 已停写，主规格审查闭环，独立质量审查中，T06 尚未提交。
- 独立质量审查随后确认 1 项 Important：strip.left=239、tab x=210→210.1/w=120、icon x=222→222.1/w=17 时，真实可见宽从 0→0.1，量化 bounds/mask 仍相同。旧 Request 将该前景视为完全 clip，contrast 扫描继续跳过，而 painter 接受同键 cohort。已返原 owner，要求 GeometryKey 保留 slot 和每个 foreground 最终 bounds∩mask 的空/非空拓扑；同状态小抖动仍去抖，不改 scroll/optics。T06 审查暂不通过，精确 RED/GREEN 与真实 partial-scroll 复验待完成。
- R1 定向修复：`t06-empty-topology-red.log` 准确为 0 passed / 3 failed；GeometryKey 加入 3 个 slot 的 raw mask 正面积位和 3 个 foreground 与 active mask 最终交集的正面积位。完整 visual-test lib 为 223 passed / 0 failed（103 项 glass），9.37 s；default all-targets check exit 0、4.51 s；release visual-test build exit 0、2m 34s；fmt/diff 检查通过。主代理直接核对代码和完整新测试，双向空域边界产生新键及 Request、旧 cohort 拒绝，同状态 ±0.05 抖动复用。
- 修复后[完整产品报告](liquid-glass/t06-topology-product.json)为 passed=true、4,960 ms、10 个 marker、error=null，含 partial-scroll/absence/tear-off。主代理直接读取原始 JSON 并实看[部分横滚](liquid-glass/scene-t06-topology-partial-scroll.png)与 active-tab：字/close、clip、不透明正文正常；ActiveTab 透明质感仍按 T09 逐 slot 验收。旧五类回归证据有效，未重复运行。同一 reviewer 正在定向复审 R1，T06 尚未提交。
- 同一 reviewer 的 R1 定向复审已通过，Critical / Important / Minor 均为 0；主代理核对最终报告，完成规格和实际视觉判断。T06 源码明确 29 文件提交为 `47443e5`。本节前述 RED 与中间候选是定位记录，最终结果以本条及修复后产品报告为准。T07–T11 仍须依次完成。

## T07 原生偏好与恢复（进行中）

实现 owner 为 `/root/t07_native`，独占源码、Cargo 与隔离 GUI。按统一 resolver、NSWorkspace mainQueue 通知、精确 applied 状态及最后 setter 后窗口恢复施工；当前尚无 T07 验收通过结论。

- 专属 `liquid-glass-native` runner 已实际执行。`/tmp/aether-liquid-glass-proof/t07-red-policy.json` 为 passed=false、855 ms：设置不变时 Reduce Transparency 未触发刷新，effect 仍存在且窗口 opaque=false。
- `t07-red-failure.json` 为 passed=false、784 ms：注入 set_appearance Err 后 effect、透明窗口和旧 applied 状态仍残留。
- `t07-red-restore.json` 为 passed=false、1,011 ms：初始窗口背景确为非黑 `[0.23, 0.31, 0.41, 1]`；native → Solid 后背景被 GPUI Opaque setter 覆盖为黑，最终 background_restored=false。恢复验收必须检查最后一次 setter 后的实际 NSWindow，不能只看平台 apply 返回。
- 以上是已复现缺陷，不是验收通过。唯一原生 owner 正在原结构内修复，随后需要通知、失败恢复、生命周期及系统合成视觉的 GREEN 证据。
- 首轮完整 GREEN：`/tmp/aether-liquid-glass-proof/t07-native-product.json` 为 passed=true、8,251 ms、6 个专属 marker、error=null；主代理已直接读取原始 JSON。覆盖 opacity/appearance/resize 保持 effect 身份、两窗主/后台 NSWorkspace 通知、main-thread delivery、apply/attach 失败恢复、native → Solid/wallpaper 最终窗口恢复、Drop 注销及 capture 释放。系统合成首轮混入隔离 profile 的旧壁纸，owner 正在清空 fixture 干扰重拍；尚不据此关闭 Native 视觉或 T07 总门槛。
- 干净 fixture 复验：owner 报告新 build exit 0、zero warning，native 场景为 true、6,181 ms、6 个 marker；但实际查看 `os-native-*` 的 off/on 浅深对照仍几乎同为全实色。该反证使 Native 视觉继续为未通过；owner 正在原 sibling 结构内定位 GPUI 遮挡或系统合成路径，未更换 GPUI contentView，也未跨入 T08。
- 主代理补核 Apple WWDC25 session 310《Build an AppKit app with the new design》的 Glass 段（约 18:42）：官方建议将实际内容放入 effect 的 contentView，并避免将 effect 作为内容后方的 sibling。来源为 `https://developer.apple.com/videos/play/wwdc2025/310/`。该建议已交实现 owner，与真实图片一同判断挂载/采样；不据此擅自替换 GPUI contentView。另提出核对未注入的宿主真实无障碍偏好，尚无该假设的实测结论。
- 宿主偏好假设已排除：owner 用 `/usr/bin/swift` 只读真实 NSWorkspace，exit 0，ReduceTransparency/IncreaseContrast/ReduceMotion 均为 false。随后定位到 `gpui-component 0.11.0` 的 RootPlugin 无条件绘制 Base Root 不透明背景，遮在 Explorer 半透明 workspace_fill 后面。修复仅在统一 effective=Native 时经现有 deferred UI 调度覆盖实例背景，Solid 撤 override 恢复原主题底；off+wallpaper 的 workspace alpha=0.92 与壁纸 opacity=0.18 保留旧合成合同。不修改依赖或 NSWindow.contentView。实际可见性尚待新系统合成证据。
- 真实帧缺口：主代理直接核对 `/tmp/aether-liquid-glass-proof/t07-native-root/native-frame-failure.json`。窗口虽 is_visible=true，实际 cached/platform visibility=Hidden、app_is_active=false、activated_at_least_once=false，CAMetalDisplayLink attached=false，待消费 next_frame_callbacks=3。当前证据指向隔离测试窗未激活/遮挡；owner 沿现有 cx.activate(true)+activate_window 入口修 runner 后继续真实帧验证。撤除 construction-time Root.update 后仍超时，因此该 update 不是已证根因；不能以模拟帧或延长 timeout 代替真实帧。
- 宿主条件进一步确认：主代理直接读取 `t07-native-gui/cua-screen-locked-response.json` 与 `screen-locked.json`。精确隔离 PID 27229/window 142826 的 Accessibility、window pointer、PID keyboard 路由均返回 refused(screen_locked)，one-shot capture unavailable；bring_to_front 未激活，frontmost PID 470 为 loginwindow。LaunchServices 已进入正确 DATA_DIR/专属场景，不能据此解决锁屏。已向用户异步请求解锁；停止 GUI 输入并继续独立源码/测试。原生可见性、真实帧和 T07 总门槛保持未通过，收到解锁后恢复，未用其他工具绕过拒绝。
- 冻结候选：`t07-candidate-checkpoint.json` 为 DONE_WITH_CONCERNS，source/Cargo/隔离 GUI 均已停写。主代理直接核对最终日志：平台 55 passed / 0 failed / 3 既有 ignored，GPUI visual-test lib 222 passed / 0 failed；默认 all-targets check 4.63 s、visual-test build 18.95 s，均 exit 0 且零 warning。223→222 是退役重复 native_glass_requested helper 的单项旧测试，统一 resolver 的互斥来源覆盖保留。原 owner fmt/diff exit 0。最终 Root 修复后的原生系统图、透明对照、off 20/100/壁纸最终像素及全部 native markers 仍须解锁后重验。独立质量预审仅覆盖冻结源码，不替代 T07 总门槛。
- 编译产物再清理：2026-12-05 08:42，确认无活动 Cargo/rustc/ld，依据当前入口和 Cargo fingerprint 依赖图新审计，共保留 1,389 个当前需要的构建/测试/check 单元。先展示新精确清单，再删除旧顶层 `target/debug/libaether_gpui.rlib` 一项；实际释放 141,664 KiB（138.34 MiB），target 10,295,552→10,153,888 KiB。当前 debug/release 程序、deps 库和测试入口未变，剩余同名变体仍被不同有效 feature/profile 闭包引用；没有沿旧清单再次删除。清单与结果为 `/tmp/aether-liquid-glass-proof/build-cleanup-r2/delete-list.txt`、`result.json`。
- 独立静态预审已完成：[t07-quality-review.md](../aegis/work/2026-12-05-liquid-glass-implementation/t07-quality-review.md) 的 Critical / Important / Minor 均为 0，架构判断 aligned。该报告完整核对 7 个 tracked 源码 diff、7 个新增 Rust 文件与直接合同，未重跑 Cargo/GUI，也未宣称 Native 可见。主代理已接收报告；只读复查 loginwindow PID 470/window 13149 仍返回 screen_locked，故最终真实帧、Native 浅深及透明对照、off 20/100/壁纸像素、最终专属 markers 继续待验。T07 未通过，未启动 T08。
- 用户随后明确要求只保留一个构建 app，置于 `target` 根目录。已先按项目打包资源及签名方式封装最新 08:37 T07 候选，签名前 cmp、深度签名校验和 plist lint 均通过，再按预列清单执行 `cargo clean --locked --offline --target-dir /Users/macos/orca/workspaces/aether-explorer-gpui/lgp/target`；实际输出 `Removed 17909 files, 9.6GiB total`。最终 `target` 唯一入口为 `Aether Explorer GPUI.app`，占用 285,516 KiB（约 279 MiB）；旧临时测试 app 与 staging 已删除。此前保护 debug/release/test 缓存的保留策略被本次用户指示取代，已有测试证据保留；后续原生场景使用该 app 的 `Contents/MacOS/aether-gpui`，需要重新编译时再生成缓存。本次未重编译，不改变 T07–T11 的验收状态。清单及结果在 `/tmp/aether-liquid-glass-proof/build-cleanup-single-app/`。

## 门槛状态

| 门槛 | 状态 | 证据与待办 |
| --- | --- | --- |
| T00 | 通过（基线已纠正） | 活动后端、隔离目录、构建、浅深截图与启动/RSS 基线均可核实 |
| T01 | 通过 | RED/GREEN、44 项 producer/consumer 回归、15 项 glass、两阶段审查、d53a881 |
| T02 | 通过 | 实际 Fast/DynamicTexture 像素、输入、裁剪、故障、staging、100 次回收与两阶段审查，43c837f |
| T03 | 通过 | 26 项光学/45 项 glass 测试、540 组参考比较、算法图实看与两阶段审查 |
| T04 | 通过 | 67 项 glass、720 组误差、同源背景/PNG/缓存测试与两阶段审查，f22f0dc |
| T05 | 通过 | 89 项 glass、RAII 预算与真实 worker 生命周期、整组提交、两阶段审查，5e64530 |
| T06 | 通过 | 三表面、223 lib/103 glass、完整产品与五类旧回归、R1 复审闭环，47443e5 |
| T07 | 未完成，待宿主解锁 | 冻结候选构建/测试与独立静态预审通过；最终 Native 实际可见性、真实帧、off 像素及最终 markers 待验 |
| T08–T11 | 待执行 | 不跨过前置通过条件 |

</spec-entry>
