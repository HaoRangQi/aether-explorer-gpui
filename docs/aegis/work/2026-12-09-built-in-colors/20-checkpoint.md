# 基础配色新增白黑豆芽绿 - Checkpoint

- Task ID: 2026-12-09-built-in-colors
- Current todo: 真实 Window、签名打包和用户重启
- Active slice: verification
- Blocked on: none
- Next step: GPUI 275 项已通过；继续 Clippy、release／visual 与主题选择、独立重启、23 色布局和插件主题回归。

## Checkpoint Update

- Current todo: 真实窗口与 build 40 交付
- Active slice: verification
- Completed todos:
- 新增三色、灰阶及原20色保留；GPUI275通过，Clippy/fmt通过
- Evidence refs:
- /tmp/aether-build40-gpui-green.log
- Blocked on: none
- Next step: 完成 release/visual，运行5个Window场景，检查浅深实图后签名ZIP与原profile重启

## DriftCheckDraft

- Scope status: 范围保持：前三项新增和原20色顺延
- Compatibility status: 原Content路径和Settings格式保持；GPUI275通过
- Retirement status: 固定20项/索引假设已删除，灰阶由新增测试覆盖
- New risk signals:
- mod.rs 804行含423行既有测试，保留canonical owner并monitor；尚待真实Window/包启动
- Advisory decision: needs-verification

## Checkpoint Update

- Current todo: 文档检查与精确提交推送
- Active slice: git-delivery
- Completed todos:
- 23色顺序与中英法俄翻译就位；白黑使用灰阶表面且浅色端点94、深色端点12保留层次；豆芽绿保持Content
- RED→GREEN：新增顺序与灰阶合同先失败，修复后GPUI 275 passed、0 failed；Clippy与fmt exit 0
- 5个真实Window场景28 markers通过；六幅新色浅深、文件区、23色设置页与重启画面已实际查看
- release/visual构建、ad-hoc签名ZIP（453项/111文件一致）与两次隔离启动通过
- build40于2026-12-09 16:56沿原profile启动PID 49650；Settings/Registry/Workbench不变
- Evidence refs:
- docs/evidence/plugin-platform/build40-checks.json
- docs/evidence/plugin-platform/build40-ui.json
- docs/evidence/plugin-platform/build40-macos-package.json
- docs/evidence/plugin-platform/build40-user-startup.json
- Blocked on: none
- Next step: 检查文档、Aegis与精确暂存范围，中文提交后正常推送origin/plugins；保持build40运行

## DriftCheckDraft

- Scope status: 范围保持：前三项新增、原20色顺延，未扩展配色插件
- Compatibility status: 原Content路径、Settings格式与当前用户选择保持；GPUI275与重启验证通过
- Retirement status: 固定20项/旧索引/以白色强调检查色相的假设已退役；灰阶由新合同覆盖
- New risk signals:
- mod.rs 804行含423行既有测试；保留canonical owner并monitor，后续新增生成规则再提取
- Advisory decision: continue
