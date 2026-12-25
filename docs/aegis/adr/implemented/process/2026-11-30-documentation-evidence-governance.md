# Agent Note: 当前状态与验证证据的维护边界

Status: implemented

## Problem
迁移规格仍以未创建应用的时点叙述，已交付切片的检查点混有initial状态，工作索引混用列表与表格。运行报告和截图大多仅在本机，存在文档链接本机可用、单独检出后失效的问题。

## Decision
`docs/STATUS.md`拥有当前交付与剩余验收；迁移手册保留有日期的规格，Aegis记录理由与过程，证据目录保存候选快照。已完成切片的检查点首先给最终状态，整体迁移仍保留真实缺口。历史授权和进程号不能作为新会话操作依据。

<spec-entry category="quality" keywords="documentation,release,evidence,manifest" date="2026-12-25" source="docs/evidence/manifest.json；docs/STATUS.md；scripts/check-docs.py">

[证据清单](../../../../evidence/manifest.json)分别记录公开版本（`releaseTag`、`currentBuild`、`releaseCommit`）和功能复验源码（`implementationRef`、`implementationBaseCommit`）。`currentBuild` 是公开 macOS 包的构建号。没有单独开发包或候选时，`developmentBuild` 或 `candidateBuild` 为 `null`，不能把旧开发序列的最大值当成公开包。`currentReports` 只列当前查阅入口，旧分组保存在 `historicalReports`，入库证据必须由 `assets` 枚举。

保留紧凑报告及代表截图；原始 AX、日志、包和数据继续在本地，不删除。新增证据人工审阅并明确暂存。旧项目仓库外来源用路径说明，不要求检出父项目才能读本仓库。

</spec-entry>

`scripts/check-docs.py`使用Python标准库和Git索引检查相对链接、资产清单、JSON及索引唯一性，接入本地检查与CI。它不取代应用或系统验收，不更新报告里的通过状态。检查器的失败夹具覆盖缺失/未入库资产、断链、重复索引及无效JSON。

## Alternatives considered
将1581项原始证据全部入库最容易保存现场，但会带入约241MiB本地过程产物且模糊最终候选；因此只保留紧凑报告与选定截图。继续只检查路径存在不增加脚本成本，却无法发现依赖本机未跟踪文件的链接；因此以Git索引为入库依据，并在仅含暂存内容的独立目录验证。不引入通用Markdown框架，当前简单链接语法由小型检查器覆盖，扩展语法时再升级解析。

## Consequences
独立检出可获得当前状态、决策及最终证据，历史失败和真实验收缺口仍可追溯。维护者新增证据时必须同步manifest；链接锚点和外部网站不由本检查器验证。文档治理不会使历史安全结论自动成为当前提交的结论，也不授予发布权限。

## Baseline sync

2026-12-04 跟进：保持既有文档权威和清单机制，原位同步证据首页的 build 19 入口、STATUS 的交付提交，以及 3 个已完成切片的检查点、恢复提示与 JSON sidecar。历史锁屏失败保留为过程记录，解锁后的实看证据关闭该依赖；真实 NAS、外置盘及整体迁移缺口继续保留。依据为 `bf6dacf`、`e5098e6`、`c32925b` 和 `docs/evidence/ui-feedback.md`。

文档权威顺序与入库规则已同步至`docs/README.md`、`docs/aegis/README.md`和`docs/evidence/README.md`。检索既有8篇实现记录后，本记录与其产品决定无重叠；不改变应用模块、数据或发布架构，架构ADR不另立。`BASELINE-GOVERNANCE.md`保持原规则。退出条件：若仓库迁移到外部资产存储，先迁移全部入库链接与CI校验，再替换本清单机制。
