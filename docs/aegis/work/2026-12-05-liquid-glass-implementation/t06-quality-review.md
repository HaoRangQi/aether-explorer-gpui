# T06 独立代码质量审查

<spec-entry category="quality" keywords="liquid-glass,t06,independent-review,foreground-domain,geometry-key" date="2026-12-05" source="git:5e64530;crates/aether-gpui/src/views/glass/integration.rs:82;crates/aether-gpui/src/views/glass/integration/topology_tests.rs:94;crates/aether-gpui/src/views/glass/pipeline.rs:795;docs/aegis/plans/2026-12-05-liquid-glass.md:530">

当前未关闭问题：Critical：0。Important：0。Minor：0。建议结论：**T06 代码质量复审通过**。初审确认的 Important R1 已由原 owner 修复，本轮定向复审确认闭环；由主代理完成 T06 最终规格与证据判断。

## 已关闭的 Important R1：量化键合并了完全裁掉与刚刚可见的前景域

初审位置（修复前行号）：`crates/aether-gpui/src/views/glass/integration.rs:63–68,82–93,223–226,480–487`；消费点：`crates/aether-gpui/src/views/glass/pipeline.rs:795–802`。以下保留原缺陷及反例，修复与复审结果见下一节。

`Placement::quantized` 直接对 mask 的 origin/size 四舍五入，`GeometryKey` 没有另存 raw mask 是否有面积。因此，完全裁掉的零宽域和刚露出不到半个网格的非零域可能得到完全相同的键。`GlassUi::take_request` 随后因 revision/geometry 未变继续保留旧 Request；root painter 也允许原 cohort 继续绘制。旧 Request 中的零面积 foreground region 会在 contrast 扫描中无条件跳过，并保留 `None` minimum，即使当前帧的实际前景域已经非空。

一个符合实际横滚布局的逐式数值复现（当前 1× nominal grid）：

| 值 | 帧 A | 帧 B | 量化后 |
| --- | --- | --- | --- |
| strip 左边界 | 239 | 239 | 239 |
| ActiveTab origin.x / width | 210 / 120 | 210.1 / 120 | 210 / 120 |
| ActiveTab mask origin.x / width | 239 / 91 | 239 / 91.1 | 239 / 91 |
| icon bounds origin.x / width | 222 / 17 | 222.1 / 17 | 222 / 17 |
| icon mask origin.x / width | 239 / 0 | 239 / 0.1 | 239 / 0 |

其余 y/height 不变，title/close 随 tab 平移 0.1 且不越过各自量化阈值时，完整 GeometryKey 可以保持相同。帧 A 的 icon domain 明确为完全 clip；帧 B 的 raw icon domain 已可见，但仍沿用 A 的空域。GPUI 0.1.19 的 Div/AnyElement prepaint 会调用这些子元素，`ForegroundProbe::prepaint` 会登记该零宽 Placement；这不是依赖未登记元素的假设。数值复现只执行了同一四舍五入计算，没有运行 Cargo 或 GUI。

这违反 T06 对“完全 clip 与可见域区分、非空域不能以空 minima 通过”的合同；slot mask 本身也有同类零面积→部分可见的准入合并。这里确认的是扫描合同缺口，尚未声称已观察到某个原生像素低于 4.5。

初审修复建议：GeometryKey 为 slot 与每个 foreground 的 raw mask 保留独立的 empty/nonempty 状态，再量化其位置与尺寸。继续用 raw Placement 绘制，保留正常非空域的小幅抖动去抖。补一个针对零面积→0.1 可见域的纯 Layout/Request 回归，证明该状态变化产生新键并重新冻结非空 domain；不需要改滚动算法、光学参数或扩展回归矩阵。

## R1 定向复审：原缺陷已闭环

原 owner 停写后，本轮只审查 `integration.rs` 的 GeometryKey 修复与新增的 185 行 `integration/topology_tests.rs`，并核对它们直接依赖的 Request、paint 准入和扫描路径。BASE/HEAD 仍为 `5e64530`；没有重新开启完整代码审查，也没有运行 Cargo、GUI、清理或网络操作。

- `GeometryKey` 保留原量化 Layout，另存 3 个 slot 和 3 个 foreground 的离散可见性（`integration.rs:82–115`）。slot 状态取 raw `Placement.mask`，该 mask 已在构造时与自身 bounds 相交（`:58–63`）；前景状态取 `foreground.mask ∩ active_slot.mask`，宽高都严格大于 0 才视为可见（`:90–102`）。它与冻结 Request 时使用的最终前景域完全一致（`:171–179`），包括“登记 mask 非空、最终交集为空”的情况。
- 跨越 empty/nonempty 边界会改变 GeometryKey，原 `update_layout` 因此推进 `geometry_revision`，原 `take_request` 冻结当前 raw Layout（`:233–254`）。当帧 root painter 会拒绝旧几何（`:499–508`），旧 cohort 也无法通过完整 `Request::matches`（`pipeline.rs:165–180`）。非空的新前景域进入原扫描路径；原有零域跳过和非空域必须产生 minimum 的约束保持（`pipeline.rs:789–819`）。
- 三项新增测试分别遍历全部 3 个 slot、全部 3 个前景，以及全部 3 个前景与 active slot 的最终交集（`topology_tests.rs:94–185`）。共享检查在空→非空、非空→空两个方向，先证明原数值量化结果刻意相同，再断言新几何改变、geometry revision 改变、新 Request 产生且 `old.matches(new) == false`；同为空或同为非空的 0.05 px 抖动则复用几何与已提交 Request（`:45–90`）。最终交集夹具还明确断言登记 mask 始终为 17 px，而最终域从 0 变为不足 0.2 px（`:172–182`）。
- 原始 raw Placement、名义量化网格、唯一 Request/pipeline 和 Material 回填路径保持。原 fractional bounds / exact scroll mask / 去抖测试仍在（`integration.rs:634–768`），修复没有增加 fallback 或改变滚动、材质参数。

直接读取本轮原始证据，路径均位于 `/tmp/aether-liquid-glass-proof/`：

| 证据 | 结果 |
| --- | --- |
| `t06-empty-topology-red.log` | 旧 `GeometryKey(Layout)` 下，新增 3 项均在“跨空域必须改变已接受几何”断言失败；0 passed / 3 failed，220 filtered out |
| `t06-empty-topology-green-lib.log` | 修复后 223 passed / 0 failed，9.37 s；3 项新增测试全部通过 |
| `t06-empty-topology-default-check.log` | dev Finished，4.51 s；保留已批准的 7 类后续决策 warnings |
| `t06-empty-topology-release.log` | release Finished，2m 34s；同类 7 项 warnings |
| `t06-empty-topology-product/product.json` | passed=true，4960 ms，10 markers，error=null；包含 exact-scroll-mask 与 active-tab 产品路径 |

本轮由源码、精确 RED→GREEN 边界回归及现有产品证据共同确认 R1 关闭；未新增 Critical、Important 或 Minor。reviewer 未独立复看截图；主代理已实看本轮 partial-scroll 与 active-tab 结果。原五类回归证据继续有效。

## 审查范围与方法

- 分支 `HaoRangQi/lgp`；BASE/HEAD 为 `5e64530`，评审对象是其后的工作区改动。
- 初审已检查 22 个 tracked 产品源码文件的完整 diff，以及 6 个新增产品 Rust 文件：`theme/glass.rs`、`views/glass/integration.rs`、`integration/foreground.rs`、`ui_test/runner/liquid_glass_product.rs`、`liquid_glass_product/active_tab.rs`、`liquid_glass_product/regression.rs`。另读两个未跟踪的研究 Rust 附件，确认其为产品之外的参考/出图工具。本轮补审上述 GeometryKey 修复及新增 `integration/topology_tests.rs`。
- 依据主方案 4.3、5.4、6.1–6.4、T06、T11，`DESIGN.md`、`BASELINE-GOVERNANCE.md` 及现有 `GlassState`/surface owner 合同审查。
- 只读产品源码；未运行 Cargo、GUI、清理或网络操作，未修改源码。唯一产物为本报告。

## 其他重点核对结果

- raw viewport/slot/mask/panel 保留在 Layout；Request 只在输入 revision 或 GeometryKey 改变时冻结；当帧 painter 使用实际 Placement。Toolbar raw panel 变化时跳过该帧 slot，finalizer 回填 Material 后刷新 wrapper（`integration.rs:117–123,233–254,547–559,590–598`）。初审遗漏的离散可见性状态已补入 GeometryKey。
- 前景透明 Element 委托原 layout/prepaint/paint，没有新增布局容器或事件 handler；稳定 tab_id、内层 34 px/r12、横滚 mask、拖拽 0.42 Material 路径和原 close 事件保持（`integration/foreground.rs:26–71`；`tabs/strip.rs:98–100,157–250`）。
- root + slots + finalizer 位于原前景之前。完整 Request 匹配、sticky FrameGate、opaque root 清底、deferred feedback 与 current/retired 的原协调入口仍由唯一 owner 持有；没有新增纹理或后台任务 owner（`views/mod.rs:323–336`；`integration.rs:475–605`；`glass/mod.rs:736–896`）。
- 产品 pipeline 原地合成同源同代 B，alpha 设为 255 后扫描最终量化像素，再做一次 BGRA 交换；原始 optics 和通用 straight-alpha adapter 保留（`pipeline.rs:650–690,726–822`）。
- Some 快照作为构造首帧 settings，并交给唯一 bootstrap 完成消费；None 的原 `new/create_window` 仍读 Store。transfer 创建后覆写已删除，单 tab 原窗复用保持；close_dialog 在 Files 恢复 file focus，其他 Page 恢复 workspace focus（`app.rs:195–211,333–337,553–588,985–989,1235–1293`；`tabs/transfer.rs:134–175`）。
- 回归夹具保留原核心断言：AX 读取 named Button 唯一直属 Label 的真实值；zoom 清默认名称后仍断言 `+-` 与 100%；tab 移交、锚点、创建失败、重复释放、原 `>60 px` overflow 门槛均未放宽。改动集中在原生帧等待、原始状态诊断和 Files/Home 关闭 modal 后的快捷键回归。

## 低 raster 的追加检查

`GeometryKey` 使用 `min(backing_scale, MAX_RASTER_SCALE)` 的名义网格（`integration.rs:88–115`）；RasterPlan 可按 B/slot cap 或准入预算进一步降低实际 raster（`pipeline.rs:274–384`）。contrast 的扩域没有误用该名义值，而是逐图像计算 `bounds.size / image.width,height` 的实际 texel（`pipeline.rs:789–800`）；纹理仍映射到 raw 逻辑 bounds。

名义与实际网格不一定同相位，不能只凭“名义网格较细”证明所有准入状态等价。初审 R1 给出了当前 1× 路径也成立的具体反例，本轮通过独立于量化网格的 raw 可见性状态修复。未确认低 raster 引入另一项错误；超大 viewport 的真实 job 成本、视觉质量与资源峰值仍由既定 T10 验收，现有 1200×800@2 证据不替代它。

## 已核对的证据及其边界

直接读取了下列原始 JSON/日志，而非仅依据实现方摘要：

| 证据 | 结果 |
| --- | --- |
| `t06-initial-settings-product/product.json` | passed=true，4416 ms，10 markers，error=null |
| `t06-initial-settings-construction-contract/product.json` | passed=true，1436 ms，3 markers，包含普通 Store 新窗 |
| `t06-tab-overflow-frame-green/product.json` | passed=true，15505 ms，24 markers，error=null |
| 已保留的 dual-pane / directory-gestures / theme-sidebar / zoom JSON | 均 passed=true；分别 3513 / 9769 / 19332 / 3327 ms |
| `t06-dialog-focus-tests.log` | 220 passed，0 failed，9.28 s |
| `t06-dialog-focus-default-check.log` | dev Finished，4.07 s；7 项已公开的后续决策族 warnings |
| `t06-overflow-frame-fix-release.log` | release Finished，1m 56s；同类 7 项 warnings |

上述初审证据支持已执行的产品操作、初始化与原回归路径；R1 的精确双向零域边界由本轮定向复审证据覆盖。reviewer 没有重新执行测试或独立复看截图；最终视觉已由主代理查看，T07 Native、T08 完整设置/广播、T09 系统视觉与无障碍、T10 资源/性能和 T11 收口仍按主方案推进。

## 架构与 T11 回填

本次未发现超出已批准方案的 owner 漂移。`WindowEffects` 仍是 AppKit owner；`VisualAssets/GlassState` 持有任务、缓存、cohort 与回收；`GlassUi` 只桥接轻量布局/Request；`theme/glass.rs` 是新增材质参数与前景颜色的唯一来源。off/native 保留旧背景路径，wallpaper 旧 root img、Toolbar 父背景和 active selected/hover 背景的退场有明确条件。

**T11 必须做 ADR Auto Backfill 与 baseline 同步。** 应通过 `aegis:recording-architecture-decisions` 记录新增窗口 owner/data flow、互斥来源、opaque 产品 lens 合成、前景域合同、raster 预算调整，以及继承快照在创建边界选择来源的兼容约束；随后更新 DESIGN/STATUS 与相关 baseline。主方案 T11 已明确安排此项，当前未回填不另计为 T06 缺陷。已批准暂留的 7 类决策 warnings 必须在 T07/T08 实际接线、T11 最终检查时收敛。

本报告是针对 T06 工作区候选的建议审查，R1 已修复并通过定向复审。主代理负责最终规格/证据判断；T07–T11 仍未完成，本结论不授予提交、合并或发布权限。

</spec-entry>
