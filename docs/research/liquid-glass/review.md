# 液态玻璃方案审核与验证记录

日期：2026-12-05。审核对象是[施工方案](../../aegis/plans/2026-12-05-liquid-glass.md)、[源码研究](../2026-12-05-liquid-glass.md)与[参考算法](optics_reference.rs)。起点为本项目 HEAD f3848ef。此次不实施产品源码，方案可施工与产品已通过验收分别判断。

## 1. 审核方法与范围

按 requesting-code-review 技能派遣两个没有参与起草、只读且独立的 reviewer，分别核对渲染/API/生命周期与 27B 执行/测试/资源。首轮报告后由主作者逐项修稿，再交回原 reviewer 针对性复审。主作者另做光学反例、真实算法渲染、文档完整性及最终全文阅读。reviewer 不修改产品或文档，不以“审核通过”替代施工期实测。

权威是实际项目 owner、Cargo.lock、pinned 依赖、Apple SDK、DESIGN 和 STATUS。原生像素、GPU/atlas 故障、跨 OS/硬件与真实文件工作台性能均保留为 T02/T07/T09/T10 门槛。

## 2. 首轮：渲染架构视角

| ID / 优先级 | 实际发现 | 方案修订位置与处理 |
| --- | --- | --- |
| A01 / Important | RenderImage::new 不上传；普通 Img::paint 将 paint_image 失败 log_err，无法兑现生效状态和整代提交 | 第 4.2、6.4 节与 T02/T05/T06：Prepared/PaintReady/Visible，首个 root canvas 对 cohort 空 mask 预检、共享当帧 gate、检查 Result、defer 回报；失败明确 Material |
| A02 / Important | adapter 在 UI 上逐像素交换 R/B，与后台像素合同冲突 | 第 6.4 节与 T05：后台输出 BGRA，UI wrap_bgra 仅核验/移交所有权 |
| A03 / Minor | on_next_frame 回调不等于真实画帧；退休未清仍自动启 pending 可累积图像 | 第 6.1、6.4 节：实际 painter epoch、scene reuse 探针、Prepared/retired 阻塞新 job、permit 准入与统一 dispatch |
| A04 / Minor | RenderImage scale_factor=1；img auto/Contain 不知道 raster_scale | 第 4.3 节：paint_image 使用逻辑 bounds；调试 img 显式逻辑尺寸和 Fill；非整数 scale 测试 |

直接证据：gpui-pre-0.3.14/src/assets.rs:60–68；elements/img.rs:491–500；window.rs:2045–2067、2973–2979、4591–4602、5558–5581、5626；scene.rs:220–228、543–546；gpui-pre-apple-0.3.14/src/metal_atlas.rs:30–33。

reviewer 另核实 BGRA/straight alpha、NSWorkspace 通知中心、NSGlassEffectView 26/27 API 边界成立。方案补 main queue，并钉住 observe_window_visibility / is_visible / observe_window_display / on_release 生命周期入口。空 mask 预检的上传顺序来自 pinned 源码，尚需 T02 真实探针，不作为已经运行的产品能力。

## 3. 首轮：27B 执行、测试与资源视角

| ID / 优先级 | 实际发现 | 方案修订位置与处理 |
| --- | --- | --- |
| E01 / P1 | 漏掉 settings/numeric.rs，新范围 slider 会落到 unreachable! | read-set、文件地图与 T08：先注册 NumericSetting，再显示 slider，补默认值和交互测试 |
| E02 / P1 | runner / --capture 最终 render_to_image，只含 GPUI scene，不能证明 AppKit sibling | T09：scene-* 验壁纸/布局；os-native-* 必须系统合成截图；权限不可用则保留人工门槛 |
| E03 / P2 | as_u64 把现有校验接受的 100.0 读成默认 60；legacy 还会产生 float | 第 4.1 节、T01：as_f64+有限整数校验，0/0.0/100/100.0 等价测试 |
| E04 / P2 | request 先要求持有 B，B 又需异步生成；最贵阶段可逃离 1+1 | 第 5.2、6.1 节：request 只持路径/spec，获得 running 后完整流水线；共享 Atomic 取消代 |
| E05 / P2 | 单图 cap 不等于总内存准入，原稿允许约 128.11 MiB 再加 scratch | 第 6.1、6.3 节：轻量 pending、current+running 与 current+retired 互斥、unique Arc/capacity ledger、先 reserve、scratch 与驱动实测分开 |
| E06 / P2 | 250 ms 无法抢占单次 PNG decoder；timeout 后提前腾 running 会并发累积 | T05：合作式软 deadline 全阶段覆盖，真实 worker 返回前占槽，慢解码/后到 C 测试 |
| E07 / P2 | T02 场景到 T09 才注册，未知 scenario 会静默跑通用 run | T02 提前 mod/match/native 例外、实际 --ui-smoke 命令与专属完成标记 |
| E08 / P2 | f32 field 要逐字节相等，但 T04 允许每通道 1/255，要求冲突 | 第 6.3 节与 T04 统一 u8 通道绝对差≤1，几何/alpha/缓存另做精确断言 |

直接证据：settings/numeric.rs:15–30、104；aether-core/settings.rs:209–214、287；app.rs:510–517、1287–1289；ui_test/runner.rs:163、177–180；gpui-pre window.rs:3252–3259；Apple metal_renderer.rs:640–641。

## 4. 主作者的光学、可读性与边界审核

- 参考 Web 文档把矩形多项式窗的归零性质扩大到圆角弧；数值反例已写入 rounded_gate_is_needed。方案使用真实 SDF gate，不把艺术位移场当成严格物理解。
- 对任意用户前景集合，不能假定 tint alpha 与对比度单调；第 5.4 节改用有限递增候选、完整最终背景扫描与实色回填。原生来源无法复用软件对比度证明。
- 为防参考算法的公开结构被手动构造成非法状态，render 前增加 Optics/Cover 验证；补超大输出拒绝测试。
- LatestOnly 增加 permit 接口与 3 个背压测试。生产使用 complete_with_permit(id, false) 后统一 dispatch，不能使用默认便捷 complete 绕过资源阶段。
- 实际生成并查看[网格验证图](optics-probe.png)：中心位移随范围从 0 变为 0.732255、2.034043 逻辑 px；上下两排分别放大算法与模拟本项目克制材质，不冒充产品截图。

## 5. 第二轮：针对修稿复审

两位 reviewer 复审首轮修稿后，确认原 API/格式/尺寸、numeric/配置/截图/流水线等处理方向成立；又提出以下 2 个 Important 资源闭环，已继续修订：

| ID | 复审发现 | 追加修订 |
| --- | --- | --- |
| R01 | 预检可能只上传部分 cohort；未 Visible 不等于未占 atlas。只接受新 lens 成功 epoch，还会让 off/native/失败后的退休永远卡住 | 第 6.1、6.4 节：首次尝试前标 attempted；尝试过的整组一律退休，过期 defer 也先回收；Material 完整回填帧同样推进 epoch；加部分成功故障与恢复准入测试；FrameGate 只允许失败优先、末尾聚合回报一次 |
| R02 | can_start 若先做有副作用的 reserve，再因已有 running 拒绝 spawn，1000 次 resize 可累积空预留 | 第 6.1 节：入队始终 permit=false；dispatch 先查 running/pending 等纯条件，再 try_reserve，成功才 start_pending；ID 不符立刻 RAII 归还；无 pending/有 running 不预留；输出容量 ticket 跟随资源 |

第三轮针对上述资源修稿复核后，两位 reviewer 均确认各自发现全部关闭，未发现新的 Important 或 Critical。渲染 reviewer 明确确认部分上传/过期 cohort 退休、Material 推进 epoch 与失败优先聚合闭环；执行 reviewer 明确确认无副作用检查→reserve→start 的顺序、ticket 跟随资源、失败终态与测试要求闭环。

结论：本轮 12 条独立首审意见及复审追加的 2 条 Important 均已有明确施工处理，没有已知未闭环的关键静态问题。此结论允许方案进入后续获准的施工，不授予发布，也不替代 T00–T11 的产品证据。

## 6. 本次已经执行的验证

```sh
rustfmt --edition 2024 docs/research/liquid-glass/optics_reference.rs docs/research/liquid-glass/render_probe.rs
rustc --edition 2024 --test docs/research/liquid-glass/optics_reference.rs -o /tmp/aether-glass-optics-tests
/tmp/aether-glass-optics-tests
```

结果：23 passed、0 failed。包括圆角反例、位移幅度/中心、range=0、Cover、1.5 scale、alpha、BGRA、对比度、非法状态、超大分配、过期/关闭回调与 permit 背压。它们是独立 std-only 测试，不是产品 crate 的构建/原生验收。

验证图生成命令与一次内核计时见[研究报告第 9 节](../2026-12-05-liquid-glass.md)。图像已实际查看；不把 3.4–4.6 ms 独立内核样本当作 T10 性能通过。

文档检查已运行：

- `python3 -B -m unittest discover -s scripts -p 'test_check_docs.py'`：12 项通过。
- 使用仓库 check-docs.py 的 validate_links / validate_evidence / validate_index，输入 tracked 与本次 7 个新增文件的候选集合：通过；没有为检查擅自 stage。该方式明确覆盖尚未 tracked 的新文档，避免标准入口只检查旧文件。
- 主方案、研究报告与本记录的代码 fence、行内反引号、闭合 spec-entry、T00–T11 完整性、尾空格，以及 `git diff --check`：通过。
- 阅读版使用本机缓存 markdown 1.0.0 的 GFM parser 生成，附完整方案/研究/审核/源码与验证图；浏览器实际渲染、目录和标签切换单独检查。源 Markdown 与 Rust 附件仍是可编辑交付。

## 7. 施工时仍必须取得的证据

| 尚未执行 | 为什么影响验收 | owner / 下一动作 |
| --- | --- | --- |
| pinned GPUI 图像/空 mask/alpha/故障/atlas 探针 | 源码断言需要在本项目接线验证 | 实施者先完成 T02；失败不向业务扩散 |
| AppKit sibling 真实系统合成与输入 | attach 和 scene 截图不证明玻璃可见 | 平台 owner 执行 T07 + T09 的 os-native 截图 |
| 全部主题、覆盖、多窗口、设备/OS 组合 | 本机研究不能推出最低系统兼容 | 按 T09 矩阵记录已测与未测，发布范围跟证据走 |
| 端到端 frame/CPU/GPU/驻留/回收 | 独立算法不能证明文件工作台不卡顿 | 实施者按 T10 同环境 before/after 测量 |
| 产品 workspace test/build/clippy | 本次没有修改业务，也没有运行完整产品回归 | 施工完毕执行 T11，不把本次文档检查当构建证据 |

本次可确认的是源码判断、施工合同、参考算法和已记录的静态问题处理；产品的可靠性由上述实际门槛确认。若新增实现或依赖版本变化，重审受影响合同。
