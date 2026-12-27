# Aether Explorer GPUI 迁移手册 · 2026-11-26 历史规格

查今天的实现与缺口，先读[交付状态](../STATUS.md)和[逐项功能覆盖](../evidence/feature-coverage.md)。本目录回答的是**旧项目有哪些能力、当时打算怎样迁移、应怎样验收**。原项目源码基线为 `f59b1b5b836b52f37a72159c68c31f4481e65c93`。原任务卡和用例保留当时的文字，不作为今天的待办或已通过记录。

[1.0.1-beta 发行说明](../releases/1.0.1-beta.md)提供 macOS Universal 和 Windows x64 下载。Windows 部分功能仍有兼容性问题或尚未完善，见[平台说明](../windows.md)。当前操作步骤见[使用指南](../usage.md)。旧版升级测试和本次已纳入的 macOS 废纸篓修复见[专项验收](../evidence/2026-12-25-community-and-draft.md)。

## 从功能编号追溯原需求

在[原功能清单](inventories/features.csv)查找编号及 `task_id`、`acceptance_id`，再查下表中的原用例。该清单的 `current_status` 是旧项目状态。用同一编号对照[12 月 1 日历史采样](../evidence/feature-coverage.csv)和[12 月 25 日源码对照](../evidence/feature-coverage-2026-12-25.csv)，再核对对应运行记录。例如 F085 原计划推迟；后来有依赖操作回执的撤销，仍不能当作清空废纸篓或恢复任意项目。

| 范围 | 原始行为和验收用例 |
| --- | --- |
| F001–F056 | [窗口、主题、浏览与选择](features/01-shell-browsing.md) |
| F057–F097 | [文件操作、预览、集合与传输](features/02-file-operations.md) |
| F098–F139 | [设置、系统集成与远程访问](features/03-system-settings.md) |
| F140–F170 | [AI、历史、辅助操作与性能](features/04-ai-history-performance.md) |
| 旧版 60 个设置字段 | [字段清单](inventories/settings-fields.csv)与[导入和校验约定](features/05-settings-field-contract.md) |

## 当时的四项结论

原目标是在旧项目子目录建立独立的 `aether-explorer-gpui`，以 GPUI Kit 和 `gpui-kit-material` 构建 Material You 风格的 macOS 文件工作台，完整保留老项目。

1. **可实现，推荐推进一个有验收门槛的新项目。** 原项目已有相当多可复用的 Rust 文件服务和测试；主要重写 UI、前端业务编排及平台接入。
2. **组件库采用用户指定的 `gpui-kit-material`。** 配套 GPUI Kit 提供基础行为，Material 库提供真实组件、动态色、状态层和动效；文件列表、虚拟网格、Miller Columns 与文件操作状态仍由应用实现。
3. **性能提升需要实验确认。** 原项目已经有列表虚拟化和后台目录读取。新项目必须同时解决网格/分组全量渲染、原图缩略图、全目录轮询和状态更新范围；仅更换渲染器不保证磁盘或网络更快。
4. **这是新产品实例。** 新 bundle ID 为 `com.aether.explorer.gpui`，显示名为 `Aether Explorer GPUI`，使用独立数据目录、Keychain 命名和发行渠道。旧应用、旧数据和旧更新源不修改；数据导入只读旧文件。

## 文档导航

| 文档 | 回答的问题 |
|---|---|
| [00 · 选择与可行性](00-decisions-and-feasibility.md) | 为什么可以做、为什么这样做、哪些结论尚需运行验证 |
| [01 · 原项目地图](01-current-project.md) | 旧项目的源码位置、过时文档及可复用的语义 |
| [02 · 目标架构](02-target-architecture.md) | 新项目目录、依赖、线程、资源和责任如何划分 |
| [03 · 共享契约](03-contracts.md) | 路径、元数据、任务、结果、取消、平台、UI状态如何对齐 |
| [04 · 业务与数据](04-core-and-data.md) | 文件操作、远程、AI、历史和旧数据如何迁入 |
| [05 · UI 与 Material](05-ui-and-material.md) | 控件怎么选、三视图怎么写、主题/IME/焦点如何保持一致 |
| [06 · 系统与发布](06-platform-and-release.md) | Finder、预览、权限、剪贴板、打包和独立更新怎么接 |
| [07 · 验证规范](07-verification.md) | 每一步要留什么证据，什么时候可以称为可用 |
| [08 · 问题与改进](08-issues-and-improvements.md) | 原有缺陷、明确改变和后续增强的边界 |
| [09 · 小模型执行指南](09-executor-guide.md) | 如何领取任务、控制上下文、记录进度和处理失败 |
| [任务索引](tasks/index.json) | 原任务 ID、前置条件、负责文件和初始状态 |
| [命令清单](inventories/commands.csv) | 原项目所有注册命令的去向 |
| [功能清单](inventories/features.csv) | 旧项目中已实现、部分完成、已知问题、计划及排除项 |
| [源码清单](inventories/sources.csv) | 所有源文件的规模、职责分组和建议读取批次 |
| [测试迁移清单](inventories/tests.csv) | 哪些旧测试要迁移为新 Rust/GPUI/系统测试 |
| [服务接口清单](references/api-contracts.md) | UI与core/platform方法、事件和更新状态 |
| [上游依据](references/upstream.md) | 固定版本、提交、接口和许可依据 |
| [平台依据](references/platform-evidence.md) | GPUI Fast 平台能力的具体源码边界 |

## 原计划执行顺序

| 阶段 | 任务卡 | 原定阶段产物 |
|---|---|---|
| S · 基线与独立工程 | [S01–S07](tasks/00-foundation.md) | 可构建的新工程、固定依赖、测试入口、样例数据和统一任务桥 |
| C/P早期 · 核心与平台原语 | [C任务](tasks/02-core-data.md)、[P任务](tasks/04-platform-release.md) | 真实目录扫描、文件操作、平台能力和单一存储入口 |
| V · 最小可用验证切片 | [V01–V04](tasks/01-proof-of-concept.md) | Material窗口、大目录三视图、中文重命名、Finder交互、测量报告 |
| U · 完整界面与业务接通 | [U01–U15](tasks/03-ui.md) | 完整浏览、设置、AI、历史和传输工作流 |
| I · 集成和独立发行 | [I01–I06](tasks/05-integration.md) | 全部清单有归属、真实系统验收、安装包与新项目使用文档 |

阶段表用于理解迁移顺序，原任务依赖见[任务索引](tasks/index.json)。C/P/U 中互不共享写入区域的卡可以并行，契约、数据库 schema 和应用状态各自只有一个活跃编辑者。

## 原定范围与完成条件

当时只计划交付 **macOS**，目标是 macOS 12+ 与 Intel / Apple Silicon；最低系统、SDK 和 GPU 能力需经过包和真机验证。Windows / Linux 只要求保留模块边界，不承诺行为等价。远程范围为 SFTP、FTP 和 WebDAV 的连接管理与只读浏览。后来交付的 [Windows 预览版](../windows.md)和通过系统挂载访问 SMB 的能力超出这版规划。

“完成迁移”要求：

- 功能清单中的首版范围全部落实到任务与测试，原有正常文件操作、选择、三视图、多窗口、设置、AI和历史没有静默丢失。
- 文件操作的真实语义、取消、冲突和部分成功可验证；不会以删除源文件换取表面上的移动成功。
- Material主题、中文输入、键盘焦点、缩放、VoiceOver及大目录渲染有实际证据。
- 可独立安装和启动，新数据与旧应用隔离；发布包签名、公证和独立更新按发行条件验收。
- 性能报告同时给出硬件、构建模式、数据规模、缓存状态、测量口径和原始结果，不能只贴“60fps”。

当时的迁移没有自动纳入永久删除、远程写入、云同步、默认文件管理器接管、Touch Bar 和 App Store 发行。后来新增的[永久删除](../../crates/aether-gpui/src/views/permanent_delete.rs)与移入废纸篓不同。原计划保留文件操作的撤销，不要求回退整个项目。

## 文档使用与维护

原规格中的 `src/...`、`src-tauri/...` 和 `codex/...` 来自旧项目。`crates/...`、`Cargo.toml` 和 `scripts/...` 以 GPUI 项目根目录为起点，但当时拟定的文件位置可能已调整；现行路径查[源码对照表](../evidence/feature-coverage-2026-12-25.csv)的 `source_ref`。

原项目代码仅供读取、复制授权范围内的实现和迁移测试，不把新项目反向接入原项目。补充功能证据时保留原清单和采样结论，把对应版本、环境和实测结果记到[证据目录](../evidence/README.md)。

在仓库根目录可分别运行：

- `python3 -B docs/migration/tools/check_docs.py`：核对本目录的原始清单、任务依赖、数据样例与链接。
- `python3 -B scripts/check-docs.py`：检查仓库文档链接、保留证据及 Aegis 索引。

两项检查只验证文档与数据结构，不运行应用或系统验收。
