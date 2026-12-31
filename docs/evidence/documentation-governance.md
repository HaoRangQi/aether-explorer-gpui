# 文档治理校验

## 2027-01-01 · 开发分支：从文件窗口查设置和操作指南

在文件页按 `⌘F` 或 `⌘K`，输入 `s::壁纸 模糊` 找控件，输入 `s::恢复误删` 找操作步骤。两种入口共用设置页的搜索目录，控件排在指南之前。见[中文手册](../usage.md#从文件窗口直达设置开发分支)、[英文手册](../usage.en.md#jump-to-settings-from-files-development-branch)和[指南内容](../../crates/aether-gpui/src/views/settings/guide/content.rs)。本轮以 `f4bcc16` 为功能基线，未改动官网对应的社区 build 5。

### 应用内与手册同步

- 保留 15 个主题，说明从 69 条增至 82 条。新增内容涵盖设置跳转、历史与恢复、智能操作变更、SFTP、ZIP、插件及皮肤工作室。德、法、俄、日、韩语言包补齐指南标题和新增正文，未收录的旧正文仍按原规则回退。
- 中英文 README、手册与插件文档区分 `⌘K` 查已知位置、`⌘L` 输入路径。英文手册补上鼠标侧键、批量改名、按进度分组及 ZIP 浏览。
- [文档检查](../../scripts/check-docs.py)对照内置指南和两本手册中对应章节，检查设置跳转、鼠标侧键、插件批量改名、ZIP 浏览和代码预览。测试包含缺少标题、重复标题、章节为空和步骤写到错误章节等情况。

### Apple Silicon 本地复验

使用 release 构建、隔离配置和 GPUI 隐藏窗口直接派发输入，检查窗口截图和应用内无障碍标签。范围不含外部系统辅助功能自动化。

- [设置搜索](../../crates/aether-gpui/src/ui_test/runner/settings_search.rs)检查 121 个可见控件的实际定位。覆盖逐字输入、全角粘贴、`set:` 兼容、空查询、无匹配、键盘确认、鼠标点击及取消后恢复原筛选。另有 6 项快速前往回归，覆盖标签、异窗、收藏和不可用位置。
- 操作指南检查中英文、宽窄窗口、明暗主题、展开收起、滚动和用户修改后的快捷键。[语言切换](../../crates/aether-gpui/src/ui_test/runner/localization.rs)覆盖 7 种语言，法语输入 `s::Restaurer des fichiers` 后点选，核对展开并高亮的标题为 “Restaurer des fichiers supprimés”，独立进程重启后仍选中法语。
- 工作室和皮肤检查通过，含 `skin-inspector`、`skin-scenes`、`skin-scenes-reload`、`skins` 和 `skins-reload`。工作室的低对比度样例依赖浅色背景，`c7ad218` 固定测试主题，未调整产品判定阈值。
- GPUI 库测试通过 485 项。默认忽略的 4 项中，大目录路径查询另跑通过；2 项 Wasm 材质管线与 1 项官方插件菜单测试需独立插件宿主和对应包，本轮未执行。
- 官网图片检查覆盖 14 个文件、19 处引用。站点和多语言测试共 40 项通过，另核对了中文桌面和英文深色窄屏截图。

## 2026-12-28：1.0.1-beta 双平台同步

以合入 `develop` 和 `master` 的 `a313ed9` 为打包基线。应用内操作指南、双语 README 和使用指南统一了同层勾选、插件初始状态、终端配置与 Windows 能力范围。升级说明区分了 schema 7 → 9 的数据库备份和完整用户数据备份。历史报告保留原始版本和测试范围，从[交付状态](../STATUS.md)查阅当前结果。

官网的 [15 个截图槽位](../site-images.md)和分享图均来自新版中文窗口，使用演示目录。中英文共用图片，分别维护图注、替代文字和下载提示。桌面与窄屏两套主题、语言切换、轮播、无脚本回退和下载区的 38 项测试通过。

## 2026-12-25：封版前文档复核

[交付状态](../STATUS.md)统一回答哪些功能已经发布、哪些只在源码中、哪些还缺实测。旧开发包、分支和进程快照保留在[历史交付记录](../STATUS-history.md)和下方各日期的记录中；其中的操作步骤只适用于当时的任务。

### 公开包与仓库源码

- [社区预览版](../releases/0.0.1-draft.md)来自 `35447fc`，macOS 为 Universal build 4。未在 Intel 实机启动；隔离包 build 1 → 2 的升级结果不能代替公开包 build 3 → 4 的端到端验收。[Windows x64 便携版](../windows.md)部分功能不兼容或尚未完善，未完成桌面验收。
- `master` 和 `develop` 均包含侧栏 Clippy 修正（`b2a21a8`）和[废纸篓交接与失败恢复修复](2026-12-25-community-and-draft.md)（R1，`1e38fdd`），公开 build 4 不含这两项修复。此前托管 macOS 作业没有分配到测试机，不能计为测试通过或失败。

### 文档与证据

- 中英文 README、产品说明、设计与决策记录、发布流程和官网维护指南区分公开下载与源码构建。插件、SDK 和示例说明按 11 个官方代码插件更新；数据备份说明以数据库 schema 7 为准。Aegis 交接保留原始锁屏与失败记录，移除依据旧进程直接恢复工作的指令。
- 复核 33 篇决策记录，修正 9 篇的标题、实施状态或章节结构。明确[旧雅色退役后的配色迁移](../aegis/adr/implemented/architecture/2026-12-13-theme-bindings.md)、[侧栏单包导入的启用行为与平台 ID](../plugins/sidebar-layout.md)及[托管作业未执行时的处理](../release.md#macos-检查排队时)。
- [迁移手册](../migration/README.md)保留原需求，[逐项对照表](feature-coverage-2026-12-25.csv)按 `1e38fdd` 复核 170 项：114 项找到主要实现，38 项部分实现，1 项未找到入口（F150：剪贴板纯文本粘贴为 TXT），9 项原计划推迟，8 项原范围排除。分类反映[源码覆盖范围](feature-coverage.md)，不是测试通过率。
- [证据清单](manifest.json)将原有 493 条报告原序保存在 `historicalReports`；`currentReports` 单列专项验收、覆盖说明、逐项 CSV 和本记录。公开版本与复验源码分别标识，未指定新开发包或候选包。

### 本地校验

[文档检查器](../../scripts/check-docs.py)新增规格元数据与闭合检查、Markdown 内 HTML 资源检查、发布入口交叉核对、报告分组与逐行覆盖表校验，并检查 Aegis 子目录的 Markdown 是否纳入索引。回归用例覆盖三种容易漏掉的错误：图片主文件存在但 `srcset` 失效，README 指向仍存在的旧发行说明或错误的源码提交，同一报告同时列为当前和历史。

仅导出 Git 暂存内容建立独立副本，避免引用本机未入库的文件。文档检查器回归 27 项通过，Python `trace` 统计[检查脚本](../../scripts/check-docs.py)的行覆盖率为 93.6%。仓库文档、迁移资料、Aegis 工作区及 33 篇决策记录的目录、链接和格式检查均通过。复验命令见[文档入口](../README.md#提交前离线检查)。

独立副本首轮[官网测试](../site-i18n.md#验证文案与布局)中，暂停轮播后切换语言的用例失败。将轮播导航滚到屏幕中央可复现：测试在平滑滚动结束前读取按钮坐标，点击落在视口外。[测试助手](../../scripts/test_site_i18n.mjs)改为即时滚动后再定位，保留真实鼠标点击和原断言。官网与双语测试 38 项通过；图片检查覆盖 15 个文件、20 处引用。未修改网页的滚动行为。

文档复核未运行桌面应用或测试 Windows。

### 封版前分支同步

从 `develop` 创建 `master`，保留全部提交历史，包括文档治理（`cac15c3`）和双语 README 与使用指南（`d937c0a`）。`develop` 仍是默认开发分支。本次只同步源码和文档，不更新 Release 或 Sparkle 更新源。

## 2026-12-05：全部开发分支归并

用户明确要求将产品仓库所有现存开发分支完整合入 `develop`，再删除其余开发分支。范围是 `aether-explorer-gpui`；保留 `master` 和 `develop`。原性能备份“不并入主线”的分支约定由本次授权覆盖，性能诊断继续暂停。

归并前本地与远端的分支尖端一致：

| 分支 | 原提交 | 处理 |
| --- | --- | --- |
| `master` | `0ee9bf0bb59eea96927c9bc4d7e872d3ffd31fb7` | 保留稳定主线 |
| `develop` | `0ee9bf0bb59eea96927c9bc4d7e872d3ffd31fb7` | 集成目标 |
| `backup/performance-checkpoint-20261202` | `0a4e039a82cf26b1e328cfaa9c3d82a1f7253144` | 全部历史纳入 |
| `feat/remaining-delivery-20261203` | `4cb9eb326d47118dd24a099bc5d01843b60ae71d` | 全部历史纳入 |
| `design/ui-demo-review-20261202` | `ee9a0cf024ff8b20dd8138655e420630bbd013e5` | 全部历史纳入 |

两个 worktree 均无未提交内容。性能与 remaining-delivery 尖端均是设计分支祖先，旧 `develop` 相对设计分支为 0／17 条独有提交。先在设计分支提交测试修复 `dd53b607639cc73bedf285a3c5a323f0dddeba52`，再以 `--no-ff` 合入 `develop`；未产生冲突，合并树与本地已测候选完全相同。

合并提交 `931f7e2d25dd12a1b6502805b1d954ef45713fad` 已推送，第一父提交为旧 `develop`，第二父提交为 `dd53b60`。所有原尖端及测试修复完整保留，没有 Squash 或历史重写。

### CI 测试修复与验证

原设计提交的 GitHub Actions `47368398071` 在平台测试处失败：根卷协议探针要求 `protocol("/")` 必须返回非空元数据；runner 未提供协议，平台结果为 33 通过／1 失败，后续 Clippy 与构建被跳过。生产接口本来返回 `Option<String>`，缺失协议时不将卷分类为物理外置设备。

修复只调整 `volumes/device.rs` 的测试适用范围：根卷正向硬件探针保留原断言并改为显式运行；默认测试独立验证临时目录下不存在的卷返回 `None`。既有确定性分类测试继续覆盖真实协议、未知／空协议、虚拟设备、系统卷和快照，未修改生产分类或增加 CI 环境分支。

本地 `cargo test --workspace --locked` 为 377 项通过、4 项忽略；新增忽略项是硬件协议探针，其余 3 项为既有微基准／桌面集成检查。硬件探针在本机通过以下命令显式运行，1 项通过：

```sh
cargo test --locked -p aether-platform-macos --lib volumes::device::tests::root_device_protocol_can_be_read_without_mounting_or_ejecting -- --ignored --exact
```

`cargo fmt --all -- --check`、工作区 all-targets Clippy（`-D warnings`）、`cargo build --locked -p aether-gpui`、12 项文档回归与文档门禁均退出 0。生产逻辑复杂度不变；测试文件增加 7 行，无新依赖、fallback、API 或 schema 变化。

合并提交的远程 CI `47372474980` 全部成功：文档、格式、工作区测试、Clippy、原生构建及收尾均通过，耗时 12 分 13 秒。

### 分支清理与当前入口

合并提交 CI 成功后，重新读取实时远端列表，并用 `git merge-base --is-ancestor <原尖端> origin/develop` 逐一证明 3 个远端尖端和本地修复尖端均已包含，全部退出 0。远端通过限定各分支精确预期 SHA 的原子删除完成清理；本地用 `git branch -d` 删除对应分支。最终实时远端列表与本地分支列表均仅有 `master` 和 `develop`，稳定主线仍为 `0ee9bf0`。

主 worktree 已切到 `develop`；另一个 `gpui-delivery` worktree 在再次确认无未提交内容后转为 detached，仍停在 `4cb9eb3`，目录和文件保留。没有删除 worktree 或用户文件。

README 中英的克隆命令与开发说明、STATUS、证据首页均改指 `develop`；性能检查点及恢复提示改用固定提交，保留历史保存约定与未完成项。文档权威、证据清单和产品模块继续符合既有治理 ADR；本次属于分支与入口治理，使用此轻量记录，无需新增 ADR。

当前文档的链接／证据／索引门禁、Aegis 工作区和 22 篇 Agent Note 的目录、链接及格式检查均通过；受影响的性能工作记录 proof bundle 已重建。最后的文档提交只同步本次归并结果，源码验证以合并提交的完整 CI 为依据。

### 恢复与未测范围

公开历史需要撤回归并时，使用 `git revert -m 1 931f7e2d25dd12a1b6502805b1d954ef45713fad` 形成新提交，不对共享分支强制重置。性能原始检查点仍可用 `git show 0a4e039a82cf26b1e328cfaa9c3d82a1f7253144` 读取，分支删除不影响已纳入 `develop` 的提交。

本次未操作用户数据库或重启应用。旧 `develop` 只支持 schema 1，当前源码支持 schema 4；回退代码不能代替数据恢复，旧二进制须配迁移前备份的独立 profile。真实 NAS、外置硬件、系统鼠标路径和整体性能等既有验收缺口保持；没有以分支归并宣称产品整体验收完成。

## 2026-12-14：本地与 GitHub 只保留 develop

用户最终要求本轮收拢后只留下 `develop`，不再保留稳定分支或其他历史开发分支。该要求替代旧记录中的 `master` 稳定分支安排。分支删除范围是 `aether-explorer-gpui` 这个 GitHub 项目及其本地仓库引用；其他 Tauri 仓库不属于此范围。干净的旧 worktree 文件不因分支整理而删除。

### 整理前尖端与恢复检查

操作前重新读取本地分支、全部 worktree、远端 `ls-remote` 和 GitHub 当前默认分支；此前独立 root worktree 检查确认 `HaoRangQi/docs-branch-status-summary` 指向旧 `master` 同一个 `0ee9bf0`，未发现未归档的额外提交。干净的 `master` 及 `HaoRangQi/lgp` worktree会保留为 detached，不移除目录。

| 分支／引用 | 操作前尖端 | 覆盖／恢复依据 |
| --- | --- | --- |
| `develop` | `f3848ef63ce851fc2173251bc954604ac7bcd837` | 原集成目标；后续接收 `plugins` 快进 |
| `plugins` | `f5252f02583dc0c3af479a2f99fb010b614bdf60` | 当前有 2 条未推送提交及 34 个主题退役工作区文件；已纳入本轮有测提交 |
| `HaoRangQi/Windows` | `0a954ae0c50e8015002eb153b7d6452c31ee504e` | 全部成为 `plugins` 的祖先；本地尖端另含 5 个未推送提交 |
| `master`、`HaoRangQi/docs-branch-status-summary` | `0ee9bf0bb59eea96927c9bc4d7e872d3ffd31fb7` | 两分支指向相同提交，均为 `develop` 的祖先 |
| `HaoRangQi/lgp` | `28126b5353dff009323a13d9f3ddee985d37c136` | 7 条独有提交，由仓库版本化的 `docs/research/liquid-glass/archive/lgp-28126b5.bundle` 保存；独立恢复测试不依赖原源分支 |
| `origin/feat/windows-port`、`origin/research/liquid-glass` | 均为 `f3848ef63ce851fc2173251bc954604ac7bcd837` | 与操作前 `origin/develop` 相同，没有独有提交 |
| `origin/HaoRangQi/Windows` | `5b6b15dfe0d35a7fb5807f868ca96867d895cde6` | 为本地 Windows 提交链的祖先 |
| `origin/plugins` | `aa9aa64ca8976ddb4c8ab2dbfa4f4e5de0da5a03` | 已由 `plugins` 当前提交包含 |

完整操作前 ref 集另有 Git common-dir 内的完整 bundle。两份 bundle 的 `git bundle verify` 均通过；玻璃 bundle 的 `scripts/check_liquid_glass_archive.py` 报告恢复 **7 个提交**，计入全部 **108 个**文件，且以共同基线加 bundle 独立还原成功。

### 集成、文档与验收

中国雅色 1.x 退役及迁移代码已以 `629fb6d5391a865f1c6c415ebd3a46771c021910` 提交到 `plugins`。`cargo test --workspace --locked --no-fail-fast --quiet`、`cargo fmt --all -- --check`、`python3 scripts/test_windows_build.py`（**19 项通过，9 项因目标环境缺失跳过**）、文档门禁回归（**12 项通过**）、液态玻璃独立恢复器和 `git diff --check` 通过。前序 `develop` 文档同步 workflow 被取消而不是测试失败；原分支合并 `931f7e2` 的 workflow 曾完整通过。最终归并 push 的 workflow 状态会在后续核对后补入。

`README.md`、`README.en.md` 的克隆命令与分支说明改指 `develop`。`docs/STATUS.md` 增加本次入口状态，同时保留历史 build、`master`／`plugins` 和先前分支整合记录，不将其误写为当下状态。

### 收尾顺序与停止条件

1. 从 `plugins` 快进切换到 `develop`，并推送其完整可测历史；非快进不得执行。
2. 将 GitHub 默认分支切换至 `develop`，读回 `origin/HEAD`／GitHub API，并确认没有开放中的 pull request。
3. 完整验收推送后的 `develop` CI。
4. 远端各待删分支使用整理前所读尖端作为 lease 预期值删除；删除期间有分支前进则停止并复核，不能覆盖新工作。
5. 将各活动非 develop worktree 转为 detached 以保留文件；删除本地非 `develop` 分支，prune 远端追踪引用，再复核唯一 ref 与 `develop` 跟踪状态。

未完成这些步骤和远端读回前，不报告只剩一个分支。清理不删除工作区目录，不改写公开提交历史。用户若要撤销已推送合并，应使用 `git revert` 产生新提交而非强制回滚。

## 2026-12-04：build 19 交付后同步

对应产品交付提交 `bf6dacf`，开发包为 0.1.0 build 19；本轮同步文档状态与证据入口。后续 UI 追加反馈由独立修复记录承接。

- 证据首页与 manifest 的版本标记对齐：正常预览 build 8、未安装的独立候选 build 9、设计分支开发包 build 19。`currentReports` 提供不同版本及补充专项的入口，各报告仍按原候选解释。
- STATUS 补齐 build 15／18／19 的交付提交，单列真实 NAS 和外置盘的待验收范围；旧 AX 权限结果标回原采样时点。
- 3 个已完成切片的文字检查点与 JSON 首先给最终状态及提交，完成项从恢复提示的 `knownPartialWork` 移除。build 18 解锁后实看已经关闭原依赖，历史锁屏失败保留在过程章节。
- 移除 build 19 的空证据占位句；原位修订治理 ADR，并将 8 篇既有决策的标题、状态和章节整理为 Agent Note 格式，保留闭合的 `spec-entry` 元数据、原理由和来源。

本地以下检查均退出 0：

```sh
python3 -B -m unittest discover -s scripts -p test_check_docs.py
python3 scripts/check-docs.py
python3 /Users/macos/.codex/aegis/scripts/aegis-workspace.py check --root .
env AGENT_NOTE_ROOT=docs/aegis/adr node /Users/macos/.codex/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts
env AGENT_NOTE_ROOT=docs/aegis/adr node /Users/macos/.codex/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts
```

文档检查器 12 项回归通过，22 篇 Agent Note 的目录／链接及格式通过；3 份受影响 proof bundle 已重建。定向核对确认 3 组文字／JSON 完成状态及交付提交一致，manifest 保留 533 项资产，build 19 的 8 份报告仍为 52 项通过。首轮 Agent Note 格式检查明确失败于上述 8 篇记录，修正后才通过。

架构与既有文档权威和证据模型对齐，现有治理 ADR 原位修订；应用模块及数据库合同不变，无需新 ADR 或架构快照。退役的是过时的当前状态、待提交步骤、锁屏等待和空证据占位；历史过程与真实 NAS、外置盘、系统输入及整体迁移缺口保留。本轮沿用原产品验收，不重跑应用测试。

## 2026-11-30：首轮治理

对应产品实现提交：`35eb7a5`，本地预览0.1.0 build 6。本轮只调整文档、证据保留与文档门禁，不修改或重启应用。

### 修复与保留

- 新增当前状态与文档入口，区分产品范围、设计、日期化规格、决策和候选证据。
- 统一Aegis索引与切片检查点，消除已交付任务开头的initial状态；整体迁移保持acceptance_pending，安全报告需对当前代码重核。
- 保留顶层紧凑JSON、文字报告/表格及13张代表/直接引用截图，以manifest明确入库；原始AX、日志、下载包、应用及数据库仅留本地，未删除。
- 旧项目仓库外链接改成有来源的路径说明，本地包/日志不再用检出后失效的Markdown链接呈现。
- 文档检查器接入check.sh与CI，在Cargo清理/编译前运行。使用Python标准库和Git索引，无网络或新运行时依赖。

### 校验记录

以下命令在本地及仅由Git暂存区导出的独立副本均退出0：

```sh
python3 -B -m unittest discover -s scripts -p 'test_check_docs.py'
python3 scripts/check-docs.py
bash -n scripts/check.sh
python3 /Users/macos/.codex/aegis/scripts/aegis-workspace.py check --root "$PWD"
AGENT_NOTE_ROOT="$PWD/docs/aegis/adr" node /Users/macos/.codex/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts
AGENT_NOTE_ROOT="$PWD/docs/aegis/adr" node /Users/macos/.codex/skills/write-notes-like-deepseek/scripts/verify-agent-note-format.ts
```

独立副本通过`git checkout-index`导出暂存文件，在临时目录初始化Git并仅将导出内容加入索引，没有复制本机未入库证据。206项资产、98条唯一索引、9篇决策记录通过检查；检查器12项回归全部通过。上面的Aegis与Agent Note工具为维护者本机工具，不是项目文档门禁的运行依赖。

首轮独立副本发现helper要求的空`baseline/`目录未被Git保留；已增加`.gitkeep`并重新通过工作区检查。没有补造架构快照。最终差异检查使用`git -c core.whitespace=cr-at-eol diff --cached --check`，保留既有CSV的CRLF。

检查器12项回归覆盖：有效仓库、断链、未跟踪链接、仓库外链接、代码段/外链/锚点跳过、reference链接与编码空格、缺失/未跟踪证据、清单覆盖、重复/缺失索引、无效JSON。

Aegis可用sidecar的5份proof bundle已按当前文档重组；工作区结构检查通过。两个早期手写记录（zoom、tab-window-drag）没有helper所需的task-intent-draft.json，bundle尝试在zoom处明确报缺失，未补造历史意图或执行结果；原文字证据及系统验收缺口保留。此限制不影响文档链接/入库校验，也不据此宣称产品整体完成。

### 退役与残余风险

退役：过时的当前任务入口、重复/断开的索引组织及对父项目检出的链接依赖。历史过程仍作为有日期的记录保留；原始证据若以后需要长期共享，须先审查并迁入manifest或正式资产存储。

当前文档权威顺序与既有产品模块边界一致；没有修改BASELINE-GOVERNANCE规则、数据库或发布架构。原生build 6的184测试/50检查沿用对应历史报告，本轮不重跑。上游lib测试阻塞、安装窗AX及整体安全/系统/发行验收缺口见STATUS。
