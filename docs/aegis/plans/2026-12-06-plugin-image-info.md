# 图像信息插件与真实输入回验

<spec-entry category="coding" keywords="plugins,image-info,csv,bom,sdk,verification" date="2026-12-06" source="a989e68；docs/plugins/code-plugins.md；examples/plugin-data-preview/src/parser/csv.rs">

沿公共 API 0.1 完成本轮功能开发与实际应用，不增加宿主内部能力或 Windows 验收。TDD Route: strict。ArchitectureReviewRequired: yes，检查 guest／分发／权限／任务消费者保持既有 owner。

1. CSV：为 UTF-8 BOM + quoted header、单字节 Reader、非起始 BOM 与非法引号添加回归；用 build 23 的真实 Component 确认 RED。CSV 入口最多预读三个字节，统一移除完整起始 BOM，再送入原 `StrictQuotes` 和 parser，保留严格引号与 typed errors；运行 parser 和真实组件测试。单字节反例证明只增加校验状态仍会让下游 BOM 识别失效，因此不采用两套独立的 BOM 规则。
2. 图像信息：建立独立 SDK-only 工程，支持 PNG、JPEG、GIF、WebP、BMP 的实际内容格式识别、宽高、像素数及大小。仅解析头部，不解码像素，不报告未经验证的 EXIF 方向或图片完整性。单文件输入至多 32 MiB，选区至多 1024，表格遵守 128 行／96 KiB 批次及 8 MiB 总文本预算。先写有效格式、伪扩展名、坏头、预算、未知大小、typed 取消／撤权／发布失败和多批结果的 RED，再实现。
3. 复用现有 `plugins/official.json`、公共 CLI 和 catalog；补真实 host 安装／授权／运行／停用／卸载路径。用仓库外 cleanroom 仅复制 SDK/WIT 和新工程，独立构建、validate／pack／inspect、安装运行，证明无内部 crate 依赖。
4. 扩展实际 GPUI official 场景，验证七包管理、图片结果、BOM CSV 及失败输入后可继续运行。查看应用自有 render，保留系统合成／外部 AX 的真实权限边界。
5. 运行相关 workspace／guest tests、Clippy、fmt、Python 构建夹具和文档检查；生成默认 features 的 macOS build 24，ad-hoc/JIT 签名读回、包内 helper、隔离 profile 启动。按各用途最新成功 Cargo 图清理过期 regular files，保留在用文件和所有目录；中文本地提交，不 push／merge。
6. 实际图片表格暴露共同行布局问题：调宽按钮占用标题空间，真实 GPUI RED 测得标题仅 23 px。只修改 `results.rs`，标题独占一行，调宽按钮在第二行；保留列宽、排序和横滚，并检查七列标题可用宽度与实际画面。
7. CSV 补丁暴露目录安装入口问题：原投影按 ID 隐藏随附包，导致已安装 0.1.0 时无法从官方页安装 0.1.1。先用 Official／Local 与四版本矩阵取得 unit RED，再只按 ID＋version 隐藏相同包；明确展示随附版本和手动安装动作，不假定版本新旧。用隔离 UI 将旧 Local 包启用后手动安装官方新包，确认停用、清授权和前版本保留，重新明确授权后运行 BOM CSV。

Pre-edit complexity：CSV 约 60 行 owner 原地修复；图像算法独立 `info.rs`／`table.rs`，不向 app／SDK 增加分支。三个已读参考是 data-preview 的错误透传、text-analysis 的多文件 typed 行错误和 selection-report 的有界 table。退役仅限把起始 BOM 当普通字段的旧状态；原严格引号、权限和预览默认语义保留。

新增问题的 owner 边界：`runtime.rs` 的目录投影保持纯读取，真正安装和授权仍由原 Runtime／Core 管理；退役按 ID 整项隐藏的旧投影，无自动更新或授权继承。`results.rs` 只重排既有控件，不新增列宽状态或表格实现。相邻模式为原目录卡片、既有 Core install 清授权行为、既有结果表列宽／排序／横滚。

停止条件：上述切片交付、真实开发与使用链路通过且无已知切片阻断问题。外部系统权限依赖与正式发行签名单列；不声称所有未来插件问题已穷尽。

执行结果：七项均已完成，macOS build 24／七包／中国色 32 色交付。workspace 660／0／16、真实 GPUI 七流程、签名 helper 18 组件、CSV native 12 和图像 native 11 通过；Clippy／fmt／Python、包内目录、独立重启和最终精确清理已读回。完整量值、已修问题及原生边界见 `docs/evidence/plugin-platform/build24-development.json` 和本任务完成检查点。

</spec-entry>
