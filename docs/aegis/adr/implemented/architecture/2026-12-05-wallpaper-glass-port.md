# 应用壁纸玻璃与源研究保全

Status: implemented; Windows desktop runtime verification pending

<spec-entry category="arch" keywords="liquid-glass,wallpaper,platform,archive,ownership" date="2026-12-05" source="用户选择性吸收 lgp 与保全研究要求；crates/aether-gpui/src/views/glass；docs/research/liquid-glass/archive/inventory.json">

共享 UI 的每个窗口只有一个 `GlassState`，统一拥有 latest-only 调度、CPU 账本、当前及退休纹理组。后台 `Work` 执行受限 PNG 解码、同源背景合成、位移和前景对比度扫描；UI 线程只创建、绘制和撤下 `TextureGroup`。整组成功后才展示，过期几何立即使用原 Material 底。每窗 CPU 预算为 128 MiB，后台软截止为 250 ms，最多一个运行任务和一个最新待办。

壁纸只来自应用已有的受限缓存 PNG，不抓取桌面或 GPUI 前景。三个槽为侧边栏、中部面板和活动标签；中部默认只绘制工具栏，用户将文件面板颜色设为半透明时扩展到整个面板。`Settings` 是来源、范围和不透明度的唯一持久状态；`transparency` 继续保持 100 表示不透明，0 不额外着色。macOS 缺省来源为 native，Windows 为 wallpaper，功能默认关闭。系统减少透明度或高对比度优先于用户开关。

系统句柄、偏好和原生材质仍通过 `aether-platform`；保留当前 `WindowEffects` owner，不将源分支 AppKit 重写覆盖到生产。macOS 使用 Clear 样式，去掉 Regular 的固定底色；Windows 通过 SPI 读取偏好且失败时保守回退。Windows native 明确 unsupported，Acrylic 不算原生 Liquid Glass。后台 CPU 光学在未优化 debug 超过预算后，应用包的 dev profile 使用 opt-level=2；不提高截止或改变预算。

用户后续要求精确控制透明度：高级颜色保存为兼容的 #RRGGBBAA，原 #RRGGBB 继续有效；强调色仍为不透明 seed。透明度只附着在原颜色字段，配色、恢复和导出不另建状态。原来自动提高底色以满足 4.5 对比度会覆盖用户的 0% 设置，现通过 `liquidGlassAutoContrast` 显式启用，默认关闭；启用时保留原对比度搜索与失败回退。文件底色只绘制一次，避免多层 alpha 叠加变灰。这是在准确遵守用户颜色与自动可读性之间的明确选择，系统辅助功能仍优先。

源 `28126b5` 相对 `f3848ef` 的 108 项差异全部登记去向，63 个研究附件按原路径逐字节保留。7 个原始提交及未接入生产的实现保存在本仓库的增量 Git bundle；共同基线在当前分支祖先中保留。删除源分支不应造成研究丢失，归档检查必须在仅有共同基线的临时仓库恢复成功。

没有选择整体合并：当前 Windows 分支已有平台门面、UTF-16 路径和审查修复。也没有选择 renderer fork、桌面捕获或另一套窗口 owner，它们增加了当前壁纸需求不需要的权限和维护责任。停用、隐藏、失败后撤下纹理及图像预留；存活窗口保留固定 64 KiB 状态开销，关闭时全部归零。

基线已同步至 `DESIGN.md`，现有平台隔离 ADR 继续有效。旧壁纸叠加在壁纸玻璃模式下互斥，未创建第二个壁纸源、设置 owner 或文件操作引擎。历史原生 owner 仅存于归档；将来若替换生产 owner，应同时移除旧实现并重跑原生可见性、输入与恢复验收。Windows 桌面、多屏 DPI 和 GPU 生命周期仍需目标机器实测。

</spec-entry>
