# 文档治理校验（2026-11-30）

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
