# P5 独立 UI 运行时完整迁移 - Reflection

## 架构对齐与基线同步

ArchitectureReviewRequired: yes。本轮按计划完成协议、运行时和旧绘制迁移。`aether-skin` 仍不依赖 GPUI，文件引擎不依赖皮肤；`skin_tree` 只拥有展示和局部状态。Browser、文件身份、扫描、选区、任务、权限和执行保留唯一 owner。原版及编译后随机 ID 副本共用解释器，没有原版或三结构样包 ID 分派。

ADR 选择 amend：补充既有 `2026-12-29-structural-skins.md`，将旧 Shell 持续绘制决定收敛为兼容数据输入。该合同涉及公共 schema、原版来源和兼容策略，有实际的脚本能力／安全边界、自由度／原生行为复用取舍；不是待执行设想。DESIGN、STATUS、作者指南和插件索引均已同步。

## 修复与退休

- Repair Track：通用画布、样式与组件复用、局部事件、真实集合、完整文件模板、原版全窗口 JSON；验收入口为 `scripts/check_plugin_ui.py` 和协议／Core／GPUI／CLI 回归。
- Retirement Track：删除旧 Shell 窗口组装、Composition 绘制、皮肤缩略图专用分支、旧文件项平行绘制。`views/shell.rs` 保留消息生命周期包装，`composition.rs` 只生成本帧只读事实；缺失模板消费原版 JSON，而非重建第二套绘制器。
- 保留旧 JSON 的 `layout.shell/composition` 和非画布树解析，原因是既有安装包仍受支持；通过 `aether-skin::compatibility` 纯投影为同一 Ui。只有未来显式协议迁移才能移除数据入口，没有隐藏的后续清理前置。
- 旧引用已定向搜索并检查实际 diff。生产解释器未增加按皮肤 ID 的 fallback。

## 复杂度变化

- `files/list.rs` 从 845 行降至 525 行，列／单元格绘制按职责拆出。
- 最大文件 `app.rs` 1809 → 1811 行，仅新增 State 字段及初始化；`toolbar.rs` 829 → 826 行，未新增跨 800 行源码。
- `preview.rs` 630 → 696 行；`aether-skin/ui.rs` 335 → 593 行。大块工作由新增 `canvas/views/compatibility` 及 `skin_tree/{state,layout,style,runtime,resize,collections,host}` 分工承接。
- 最长既有绘制块仍是维护压力；本轮删除重复路径，同时保留原虚拟化、拖放和异步 owner，未将其另建为皮肤平台。净复杂度为增加协议能力、减少平行分支。治理建议：监控 schema 校验和预览绘制的增长，后续按职责拆分，不继续向既有 800 行文件堆叠能力。

## 验收带来的修正

实际截图发现仅有 bounds 断言不能证明标签真的绘制：固定横向槽位继承了其他皮肤的竖向偏好。当前活动树解析覆盖 Use、Switch、局部条件、组条件与 header；有 `TabLayout` 能力时尊重偏好，否则由实际槽位／集合轴决定，不写回用户设置。来源：`views/skin_tree/state.rs` 与 `full_window.rs` 的真实反例。

旧导航的父级行方向不能同时表达横顶栏与窄竖轨。兼容投影为 Transfer 明确增加 70 dp 列容器，原生测试同时约束轨道宽度、设备按钮纵序及抽屉可达性。旧宽窗内联搜索合同保留，仅实际工具区不足时换行。来源：`compatibility.rs`、`skins/scenes.rs` 与 `skins/usability.rs`。

样包的 seed 按色样自身明度生成底布，不能把深 seed 放在 light 槽后期待宿主强制变亮；只修三个样包并增加色调反例，不改主题 owner。`$inspector` 语义色已接到实际详情区令牌，主画布和交互态共用。来源：`views/skin.rs`、`skin_tree/style.rs`。

## 证据边界与剩余风险

最终候选的命令、退出状态、截图与交付物以 `90-evidence.md` 为准。隐藏内屏测试使用真实 GPUI 指针／按键分派，未模拟系统窗口激活；Windows 实机继续按用户要求暂缓。普通包为本地 arm64 ad-hoc 签名，未公证、未推送、未发布。未计算覆盖率百分比。历史会话只作为范围索引，源码、实际报告和截图决定结论。
