# 文档治理校验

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

## 修复与保留

- 新增当前状态与文档入口，区分产品范围、设计、日期化规格、决策和候选证据。
- 统一Aegis索引与切片检查点，消除已交付任务开头的initial状态；整体迁移保持acceptance_pending，安全报告需对当前代码重核。
- 保留顶层紧凑JSON、文字报告/表格及13张代表/直接引用截图，以manifest明确入库；原始AX、日志、下载包、应用及数据库仅留本地，未删除。
- 旧项目仓库外链接改成有来源的路径说明，本地包/日志不再用检出后失效的Markdown链接呈现。
- 文档检查器接入check.sh与CI，在Cargo清理/编译前运行。使用Python标准库和Git索引，无网络或新运行时依赖。

## 校验记录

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

## 退役与残余风险

退役：过时的当前任务入口、重复/断开的索引组织及对父项目检出的链接依赖。历史过程仍作为有日期的记录保留；原始证据若以后需要长期共享，须先审查并迁入manifest或正式资产存储。

当前文档权威顺序与既有产品模块边界一致；没有修改BASELINE-GOVERNANCE规则、数据库或发布架构。原生build 6的184测试/50检查沿用对应历史报告，本轮不重跑。上游lib测试阻塞、安装窗AX及整体安全/系统/发行验收缺口见STATUS。
