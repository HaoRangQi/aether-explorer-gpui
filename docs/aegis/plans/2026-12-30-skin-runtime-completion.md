# P5：独立 UI 运行时完整迁移

## Goal / Architecture / Tech Stack

完成用户要求的整个 P5，而非再交付一个暂停切片。Rust/Serde 声明受限、可组合的 GPUI 画布；协议负责结构、样式、只读绑定和局部交互；原文件/导航/任务 owner 负责真实状态、权限和执行。默认皮肤与外部皮肤使用同一协议、同一解释器。

## Baseline / Authority Refs

基线：`3e42fb6`、DESIGN 的界面皮肤、皮肤指南、P5.1/P5.2 证据和用户最新“继续，全部完成”。历史会话仅定向读回 P5 原始范围：空白画布、通用原语/样式、局部状态/交互、文件行/表头/树/多列/预览/页面状态、原版全窗口等权及三类结构验证。既有 row/column/repeat、模板 Canvas、sidebar/文件/标签行为容器是复用模式。

## Compatibility Boundary

不执行 JS、表达式或任意路径/命令。不复制文件选区、导航历史、标签读取或任务状态。旧 JSON 仍可安装；旧字段通过明确的兼容投影进入通用运行时，不能成为第二个可写状态 owner。系统窗口控制、确认、权限和试用恢复始终属于宿主。保留设置/快捷键与原文件虚拟化、缩略图、拖放、无障碍。仅本地提交，不推送发布，不操作现有预览，Windows 实机暂缓。

## Verification

TDD Route: auto / strict。ArchitectureReviewRequired: yes。每条合同先写真实安装解析或原生失败测试，再实现。完整验收需要当前候选：协议/CLI/Core/GPUI 单测、脚本门禁、生产 Clippy、定向格式、文档/Aegis 检查、同一已编译宿主中的随机 ID 原版副本及 Arc/访达/资源管理器式外部包、交互/明暗/宽窄/热改/错误恢复/安装重启截图与报告、普通 arm64 隔离包解压验证。

## Contract and File Map

1. `aether-skin/src/canvas.rs`：通用容器、网格/叠层/滚动/定位/尺寸/样式、语义颜色与 SVG、状态动作和条件、命名组件/样式引用。`ui.rs` 接入 `element`、`graphic`、`use`、`switch` 等节点，`ui.canvas` 允许没有强制品牌标题或预制槽位的根画布。新画布深度/展开节点/组件/状态均有预算，循环/未知引用/不安全动作安装前拒绝。旧 UI 的 64 节点/8 层合同不放宽。
2. `views/skin_tree/{layout,runtime,style,state}.rs`：在既有解释器内绘制新原语；局部状态只属于皮肤运行时，换包重置，主题/窗口变化不复制业务。事件经原命令入口，原生控件与自绘控件共用动作；状态/hover/press/focus/过渡、弹层/抽屉用同一容器原语。
3. `aether-skin/src/collections.rs` 与 GPUI 集合消费者：扩展其余导航、标签页、当前路径历史、任务、目录树；文件集合保留虚拟容器。按稳定业务身份绑定模板和激活，禁止重复挂载。
4. `aether-skin/src/views.rs`、`templates.rs` 与 `views/files/`、`preview/`、`chrome/sidebar/tree.rs`：声明文件行/表头/网格/多列/树/预览/空载错状态及度量。原容器只负责虚拟化/列宽/命中/选择/拖放和异步数据；提取 list.rs 已过载部分，删除被模板替代的重复绘制，不能只留新旧两套永久分支。
5. `plugins/skins/default.json`、`views/shell.rs`、兼容投影：原版根结构/模板/样式显式化，处理用户标签方向和开关；外部副本无原版 ID 特判。旧 Shell 的视觉组装退出产品渲染，旧包以同一运行时投影兼容，业务多栏/历史 owner 不变。
6. `examples/skins/`、`ui_test/runner/skins/`、`scripts/check_plugin_ui.py`：三种不同结构的外部 JSON，同一构建安装/热改/重启。核对原版和编译后随机 ID 副本的真实几何及操作，不以 JSON 相等代替验收。

## Atomic Execution

- 先增加 `crates/aether-skin/tests/canvas.rs`，输入独立画布/状态/样式/复用组件及恶意引用，运行 `cargo test --locked --offline -p aether-skin --test canvas` 取得 RED；实现协议后同命令 GREEN。
- 为原生新画布场景增加不存在的新原语/局部状态探针，运行新的 `--output` 门禁确认缺失能力；实现 GPUI 解释器后原场景转绿。
- 集合和文件视图各先补协议/原生反例，再接入真实 owner；每个可用依赖层定向回归并做中文本地提交，继续下一层而非结束任务。
- 最后完成原版与旧包迁移和三风格验收、删除失去消费者的旧分支，跑完整回归并实际检查截图，打包交付。

## Plan Pressure Test / Complexity

`files/list.rs` 当前 845 行，禁止继续堆叠模板分支；新绘制/度量/表头需按职责抽到相邻模块。画布样式/校验/状态/绑定分开，单一解释器不建第二个平台。扩展后的实际渲染必须验证，没有仅序列化但无消费者的协议字段。若某一层失败，修复该 owner 并继续，不缩小“全部完成”的验收清单。

## Repair / Retirement / ADR

修复设计权仍受预绘组件和专用 Shell 限制。旧文件绘制在真实模板迁移回归后删除；旧经典布局在原版/随机副本等权及旧包迁移证据齐全后删除。保留旧 JSON 数据入口，不保留永久平行渲染器。将已执行的合同和取舍增补既有结构皮肤 ADR，同步 DESIGN/STATUS/作者指南与插件索引。
