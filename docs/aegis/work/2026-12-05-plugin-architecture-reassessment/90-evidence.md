# 插件体系积木式定制收敛 - Evidence

范围：吸收用户最新的产品方向，修订架构研究、开发指南、阅读版与相同架构任务的工作记录；没有实现插件运行时、工作台组合原型或生产代码。

## Architecture and requirements

- Type: source-review / architecture synthesis
- Sources: `docs/research/2026-12-05-plugin-architecture.md`、`docs/plugins/README.md`、`docs/plugins/sidebar-layout.md`、`DESIGN.md` 与现有侧栏 v1 实现记录。
- Summary: 沿用上轮已核对的当前源码及 14 份官方资料，明确基座、框架与积木的职责；区分可复用插件包与工作台方案；写明稳定贡献 ID、多方冲突、手动覆盖、方案分享、缺包处理及恢复条件。两套外观、布局与入口均有明显差异的工作台组装成为 E0 首个推荐实验。代码、复杂 UI 与文件写入仍由 E1–E3 分别约束；E0–E3 是设计，不是原型验收。
- Compatibility review: `DESIGN.md` 的文件/浏览/任务/操作/Store 唯一 owner、已实施侧栏 v1 和独立保存配色保持不变。

## Documentation and artifact

- Documentation command: `python3 -B scripts/check-docs.py`
- Exit status: 0
- Coverage: 仓库文档链接、留存证据与 Aegis 索引。
- Static report check: HTML 解析；6 个内部导航锚点唯一且有效；本地链接均存在。研究稿和指南均包含 E0、G16、两套工作台名称和成对闭合的 `<spec-entry>`。
- Artifact: version 5, `Aether Plugin Review`；地址 `http://127.0.0.1:3425/a/j7depxkcr24fnndip3ir5k67tq/`。更新了报告与指南日期；v5 首页抬头实际查看。
- Attachment check: 完整阅读版页及 6 个附件/别名均 HTTP 200；6 个附加文件内容与仓库源文件逐字一致。
- Render check: ego-browser 视窗宽 1149px 实际查看 v5 日期、桌面职责图和规模表。v4 上对桌面 E0 两方案验收表及 390px 窄屏工作台规则表的渲染检查继续适用于 v5：v5 仅更新日期文本和附件日期，E0 内容和布局/CSS 未变化，且 v5 页面内容快照一致。未运行或验收 E0 插件原型。
- Browser notice: ego-browser 报告新版本可用，本轮未升级或修改浏览器。

## Repository review and final verification boundary

- Examined the complete changed research/guide sections, sidebar v1 contract and relevant architecture baseline; source/plugin/runtime/window behavior was not changed.
- This turn re-used the earlier review’s source and public-document evidence, read only the requested task transcript continuation summaries, and did not resume/modify the prior provider session or transcript.
- Local-only save: current branch contains a Chinese `docs:` commit of exactly the 17 tracked documentation and Aegis record files for this task. No remote push was made.
- Final checks: after staging, `git diff --cached --check`, `python3 -B scripts/check-docs.py`, and `python3 /Users/macos/.codex/aegis/scripts/aegis-workspace.py check --root .` all exited 0.
- `git status` after the commit retains the five previously untracked `.DS_Store` files; they are unrelated and were not included.
- No product build, runtime test, code-plugin prototype, performance measurement, cross-platform rich-UI embedding test, or device cancellation test is claimed.

## EvidenceBundleDraft

- Artifact key: report-delivery
- Type: artifact-review
- Source: http://127.0.0.1:3425/a/j7depxkcr24fnndip3ir5k67tq/
- Summary: 阅读版v4已发布；桌面三层图与E0表、390px窄屏组合规则表均经ego-browser实际查看；6个附件/别名HTTP200并与仓库源逐字一致；6锚点有效。E0原型并未实施。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: research
- Type: source-review
- Source: docs/research/2026-12-05-plugin-architecture.md
- Summary: 依上轮已核对的源码与14份官方资料；本次重核当前DESIGN与侧栏v1，不变更生产owner。三层职责、分享/恢复合同、E0及G16写入研究和指南。研究建议与运行原型验收区分。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: documentation
- Type: verification
- Source: python3 -B scripts/check-docs.py; HTML/static link checker; JSON parse checks; aegis-workspace.py bundle/check
- Summary: 文档链接、6锚点与4本地链接、E0/G16与spec-entry一致性、全部任务JSON、aegis-workspace bundle/check通过。纯设计文档与工作记录变更；无产品构建或运行时测试。暂存diff检查在精确暂存后单独执行。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: report-delivery
- Type: artifact-review
- Source: http://127.0.0.1:3425/a/j7depxkcr24fnndip3ir5k67tq/
- Summary: 阅读版v5已发布，实际查看当前日期及桌面职责图/规模表。E0双工作台表、390px窄屏规则表已在v4实际渲染检查；v5只更日期与指南日期，E0正文、HTML布局/CSS未变，快照一致。6附件/别名与源逐字一致。E0原型未实施。
- Verifier: root

## EvidenceBundleDraft

- Artifact key: documentation
- Type: verification
- Source: python3 -B scripts/check-docs.py; Python JSON/HTML checks; aegis-workspace.py bundle/check; git diff --cached --check
- Summary: 最终检查通过：文档链接、6锚点与4本地链接、E0/G16与spec-entry一致性、10项任务JSON、Aegis bundle/check与17文件暂存diff。纯设计文档和工作记录，无产品构建或运行时测试。
- Verifier: root
