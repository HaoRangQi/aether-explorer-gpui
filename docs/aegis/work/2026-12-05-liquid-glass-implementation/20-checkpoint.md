# 实施检查点

- 当前：T07，唯一 owner `/root/t07_native` 已接手。T06 的 R1 修复、主规格与独立复审全部通过，源码提交 `47443e5`。
- 已完成：T00，分支/HEAD/预存改动、活动依赖后端、隔离目录、基线构建、1200×800 浅深截图实看、启动/RSS 测量；参考算法 23 项通过。
- 已完成：T01，设置 19 项、producer/consumer 回归 44 项、glass 15 项通过，主代理规格审查和独立代码质量审查通过，切片提交 d53a881。
- 已完成：T02，真实 Metal probe 含 root+4slot，专属标记通过；glass 19 项与平台驻留 helper 1 项通过；5 个故障帧与 Material 像素差为 0；100 次无逐轮 readback 替换后 Metal 驻留回基线，关闭 created=removed=590。主代理规格与独立质量审查通过，提交 43c837f。
- 已完成：T03，原参考 23 项、移植光学 26 项、完整 glass 45 项通过；540 组配置 RGBA 零差，中心/四边位移探针零差，算法图已实看；规格与独立质量审查通过，提交 4e08cca。
- 已完成：T04，67 项 glass 测试通过；720 组 f32/f64 对照最大差 1 byte，真实 bounds 6 组最大差 0；PNG/B/field 预算与共享 Arc 容量测试通过；规格与独立质量审查通过，提交 f22f0dc。
- 已完成：T05，89 项 glass 测试通过；128 MiB RAII 准入、共享 250 ms deadline、1 running + 1 轻量 pending、整组上传与 Prepared/Visible/retired 生命周期均完成；主规格和独立质量审查通过，提交 5e64530。
- T06 当前证据：100 项 glass 测试全绿；`t06-foreground-product/product.json` 为 passed=true、4,988 ms、10 个完整 marker。主代理已实看 ActiveTab/partial scroll/drag Material/detached；实际前景域、partial AA、clip 与新窗资产合同通过。
- 编译清理：2026-12-05 06:25 无活动 Cargo/rustc 时，先展示清单后删除 5,837 个过期生成文件，实际释放 4.52 GiB，target 降至 7.48 GiB；当前候选和依赖闭包保留。owner 已恢复唯一 target 构建。
- T06 回归：dual-pane、directory-gestures、theme-sidebar、zoom、tab-windows 全部通过。最后一项为 24 个 marker、15,505 ms、error=null，包含原 scroll-anchor、failed construction、overflow 和新增 Files/Home modal shortcuts。
- 构建诊断：默认 all-targets check 通过（5.32 s）；visual-test 完整 lib 为 220 passed / 0 failed（9.05 s）。纯诊断接口已局部 cfg；剩余 7 项纯决策族由 T07/T08 真实接线消除。
- R1 最新：223 项 lib（103 项 glass）通过，default check 4.51 s、release build 2m 34s、fmt/diff 通过；产品 true/4,960 ms/10 markers。主代理已核对完整新测试与原始 JSON，实看部分横滚和 active-tab，原 owner 停写。
- 下一步：T07 最小原子顺序、精确 RED/GREEN、同一生产 WindowEffects 的原生事件和最终窗口状态验收；owner 停写后主规格与独立质量审查。T08–T11 尚未执行。
- DriftCheckDraft：兼容边界保留；T02 修正 root 纹理成员和原生帧入口后已闭环。输入证据为 GPUI dispatch + 原生帧，硬件 IME 候选交互仍待 T09；Intel 多 GPU 的测量设备匹配仍待该设备验收。decision=continue。
- ResumeStateHint：读取原用户任务和施工方案，检查最新 git 状态及本文件；canonical 待办见 claude-mem 的 liquid-glass-implementation。
- 证据：[实施记录](../../../evidence/liquid-glass.md)。
- 后续输入：[T07 执行交接](t07-context.md)，仅在 T06 审查通过后启用。

## Checkpoint Update

- Current todo: T06 依次接 Sidebar、Toolbar、ActiveTab
- Active slice: T06，唯一实现 owner /root/t06_integration；先 Sidebar 真实验证再扩散
- Completed todos:
- T00–T05 已通过；提交 d53a881/43c837f/4e08cca/f22f0dc/5e64530
- Evidence refs:
- docs/evidence/liquid-glass.md
- Blocked on: none
- Next step: 产品接线、实际截图与既有输入回归，规格审查后独立质量审查

## DriftCheckDraft

- Scope status: T00–T05 对齐原完整目标，T06 单表面顺序推进
- Compatibility status: 默认关闭、旧设置/文件/颜色/输入合同保留；产品回归在T06/T09验证
- Retirement status: TextureGroup唯一remove owner；T06 wallpaper旧root与重复背景须退场，off/native保留原路径
- New risk signals:
- dev未优化可能触250ms deadline，生产性能以release实际测量
- Advisory decision: continue

## Checkpoint Update

- Current todo: T06 依次接 Sidebar、Toolbar、ActiveTab
- Active slice: T06 Toolbar 接线与 GREEN，唯一源码/Cargo/隔离GUI owner /root/t06_integration
- Completed todos:
- T00–T05 已通过；提交 d53a881/43c837f/4e08cca/f22f0dc/5e64530
- T06 Sidebar 真实视觉、滚动/分类/开合/resize/路径焦点通过；1×采样复验通过，94项glass通过
- Evidence refs:
- docs/evidence/liquid-glass.md
- /tmp/aether-liquid-glass-proof/t06-sidebar-stages/product.json
- Blocked on: none
- Next step: Toolbar真实通过后接ActiveTab及必要tear-off壁纸刷新；停写后规格与独立质量审查，尚未进入T07

## DriftCheckDraft

- Scope status: T06仍按Sidebar→Toolbar→ActiveTab顺序；稳定输入deadline实证后在唯一RasterPlan降低起点，未放宽250ms
- Compatibility status: 实际backing_scale/逻辑bounds/Grade/optics与原输入合同保留；Sidebar原生帧回归通过，Toolbar/ActiveTab待验
- Retirement status: wallpaper旧root img退场；Toolbar父panel背景分责，失败finalizer恢复全组Material；off/native原路径保留
- New risk signals:
- T06必要相邻修复：tabs/transfer.rs复制settings后需reload对应wallpaper，先真实RED再修复
- Advisory decision: continue

## Checkpoint Update

- Current todo: T06 ActiveTab，随后既有回归与两阶段审查
- Active slice: Sidebar/Toolbar视觉已通过，唯一实现 owner /root/t06_integration 正在接 ActiveTab
- Completed todos:
- T00–T05 已通过并提交；T06 Sidebar/Toolbar 完成真实几何/输入/视觉，97项glass通过
- Evidence refs:
- docs/evidence/liquid-glass.md
- /tmp/aether-liquid-glass-proof/t06-aa-green/product.json
- Blocked on: none
- Next step: ActiveTab 稳定 tab_id、真实内层34px和scroll mask、拖拽Material与tear-off壁纸重载；五类旧回归后停写审查

## DriftCheckDraft

- Scope status: T06按Sidebar→Toolbar→ActiveTab；未进入T07
- Compatibility status: raw几何与完整mask用于绘制；量化仅请求去抖。通用straight-alpha和原始optics合同保留
- Retirement status: 仅产品pipeline将lens coverage原地合成同代B，alpha255；重复coverage暗点已通过实际GPU截图消除
- New risk signals:
- ActiveTab及tear-off仍待验证；T07–T11仍待执行
- Advisory decision: continue

## Checkpoint Update

- Current todo: T06 最后 tab-windows 回归与两阶段审查
- Active slice: 唯一 owner 修复 close_dialog 对 Home 的焦点恢复并复验
- Completed todos:
- T00–T05 已提交；T06 三表面完整产品及五类原回归中四类已通过
- Evidence refs:
- docs/evidence/liquid-glass.md
- /tmp/aether-liquid-glass-proof/t06-tab-key-context/product.json
- Blocked on: none
- Next step: Files/Home 真实快捷键与 tab-windows 全绿后停写，规格和独立质量审查

## Checkpoint Update

- Current todo: T06 独立质量审查与提交
- Active slice: 主规格已通过，实现 owner 停写；t06_quality_final 只读审查
- Completed todos:
- T06 三表面完整产品/构造合同/五类原回归均通过；tab-windows 最终24markers
- Evidence refs:
- docs/evidence/liquid-glass.md
- docs/evidence/liquid-glass/t06-tab-windows.json
- Blocked on: none
- Next step: 质量发现返原owner修复并复审；无未决项后明确文件提交T06，再启用T07

## Checkpoint Update

- Current todo: T07 Native偏好刷新与故障恢复
- Active slice: 唯一owner /root/t07_native 独占源码/Cargo/隔离GUI，父维护整合docs
- Completed todos:
- T00–T06通过并提交；T06 47443e5
- Evidence refs:
- docs/evidence/liquid-glass.md
- docs/aegis/work/2026-12-05-liquid-glass-implementation/t06-quality-review.md
- Blocked on: none
- Next step: T07 RED/GREEN与同一生产WindowEffects原生验收，停写后主规格与独立quality

## DriftCheckDraft

- Scope status: T00–T06完成，T07开始；未缩减T08–T11完整验收
- Compatibility status: 默认关闭、原主题/布局/文件输入保持；继承settings在创建边界消费，None/Store旧入口保持
- Retirement status: wallpaper旧root img及重复toolbar/selected背景按来源退场；原Material/off/native保留；T07收敛分散native裁决
- New risk signals:
- T09需逐slot实看grade/tint/alpha及Native系统合成；T10实际性能/释放仍待
- Advisory decision: continue

## Checkpoint Update

- Current todo: T07 Native偏好刷新与故障恢复
- Active slice: t07_native独占源码/Cargo/隔离GUI；三项真实RED后修唯一WindowEffects与UI桥
- Completed todos:
- T00–T06通过，T06提交47443e5
- Evidence refs:
- docs/evidence/liquid-glass.md
- Blocked on: none
- Next step: 原生通知/故障恢复/生命周期GREEN后停写，主规格和独立质量审查

## DriftCheckDraft

- Scope status: T00–T06通过，T07三项真实RED后修复中；后续完整范围保留
- Compatibility status: 唯一WindowEffects和原contentView/firstResponder；默认关闭、原设置布局动作合同不变
- Retirement status: T07收敛分散native裁决与每次重建；Material仍为正式关闭和能力失败路径
- New risk signals:
- 原背景须最后setter后验证；Native真实合成、T09视觉矩阵与T10性能尚待
- Advisory decision: continue

## Checkpoint Update

- Current todo: T07 原生可见性与真实帧后续验证
- Active slice: t07_native 唯一源码/Cargo/隔离GUI owner；父维护整合 docs
- Completed todos:
- T00–T06 已通过；T06 47443e5
- Evidence refs:
- docs/evidence/liquid-glass.md
- /tmp/aether-liquid-glass-proof/t07-native-root/native-frame-failure.json
- Blocked on: none
- Next step: 明确激活测试窗后继续真实帧及系统合成；停写后主规格和独立质量审查

## DriftCheckDraft

- Scope status: T00–T06 完成；T07 保持完整可见性与原生生命周期要求；T08–T11 尚待
- Compatibility status: 仅 Native 改 Base Root 实例底色；关闭/旧壁纸 alpha 合同保留；原 contentView/firstResponder 不变
- Retirement status: 唯一 WindowEffects/resolve_glass 收敛分散 native 裁决；Material 保留关闭/失败路径
- New risk signals:
- 真实帧因测试窗未激活/Hidden 未消费；修 runner 后须重新验证实际系统合成
- Advisory decision: needs-verification

## Checkpoint Update

- Current todo: T07 原生真实视觉解锁后验收；源码独立质量预审
- Active slice: t07_native已停写；t07_quality_review仅源码只读预审；父维护docs
- Completed todos:
- T00–T06通过；T07冻结候选构建/平台55/GPUI222/default/fmt通过；新产物清理完成
- Evidence refs:
- /tmp/aether-liquid-glass-proof/t07-candidate-checkpoint.json
- /tmp/aether-liquid-glass-proof/build-cleanup-r2/result.json
- Blocked on: 宿主screen_locked阻断真实帧和系统合成；已请求用户解锁
- Next step: 收到用户解锁后交回原owner重验最终native/off兼容；质量发现返原owner；T07通过再T08

## DriftCheckDraft

- Scope status: T00–T06通过；T07源码冻结/检查通过但非总完成；T08–T11未启动
- Compatibility status: 关闭/旧壁纸Root底和原设置语义保持；最终off系统像素仍待解锁后执行
- Retirement status: 旧requested helper与无生产producer的PaintReady枚举退役，实际preflight/sticky feedback→Visible仍保留
- New risk signals:
- screen_locked确证；Native系统合成/真实帧/off像素重验须用户解锁；质量预审进行中
- Advisory decision: needs-verification

## Checkpoint Update

- Current todo: T07最终原生视觉及关闭态兼容验收
- Active slice: 实现和审核均停写；父已采用静态预审并维护证据，真实GUI待宿主解锁
- Completed todos:
- T00–T06通过；T07冻结候选独立构建/测试与静态预审通过；两轮旧产物清理已完成
- Evidence refs:
- docs/evidence/liquid-glass.md
- docs/aegis/work/2026-12-05-liquid-glass-implementation/t07-quality-review.md
- /tmp/aether-liquid-glass-proof/t07-candidate-checkpoint.json
- /tmp/aether-liquid-glass-proof/build-cleanup-r2/result.json
- Blocked on: 只读复查仍screen_locked；真实帧和系统合成需用户/宿主解锁
- Next step: 解锁后followup_task交回原t07_native完成最终native/off场景，主规格通过再T08

## DriftCheckDraft

- Scope status: T00–T06通过；T07静态预审完成但视觉未过；T08–T11未启动
- Compatibility status: 默认关闭及旧设置布局保持；最终off像素兼容场景已编译待运行
- Retirement status: WindowEffects/GlassState/theme原owner保持；重复requested helper及无生产producer的PaintReady已退役，真实paint gate保留
- New risk signals:
- 宿主仍screen_locked，真实帧/系统合成/原生事件最终候选需解锁后验收
- Advisory decision: needs-verification

## Checkpoint Update

- Current todo: T07最终原生视觉及关闭态兼容验收
- Active slice: 唯一候选已封装为target/Aether Explorer GPUI.app；源码停写，GUI待宿主解锁
- Completed todos:
- T00–T06通过；T07独立构建/测试及静态预审通过；用户新增单app产物整理已完成
- Evidence refs:
- /tmp/aether-liquid-glass-proof/build-cleanup-single-app/result.json
- docs/evidence/liquid-glass.md
- Blocked on: 宿主screen_locked，真实帧与系统合成需解锁
- Next step: 解锁后交原t07_native以target根目录app内可执行文件执行最终native/off场景，T07通过再T08
