# 工具栏顺序与显隐设置 - Checkpoint

- Task ID: 2026-12-07-toolbar-layout
- Current todo: 先Core与Window RED再最小实现
- Active slice: baseline
- Blocked on: none
- Next step: 编写计划与失败测试

## Checkpoint Update

- Current todo: 完成修正后实际Window回归、默认库/Clippy、macOS build28与远程plugins提交
- Active slice: verification
- Completed todos:
- Core337项全通过，新增toolbar实际Store/导入/工作台5项通过；实际UI已验证主旅程并暴露手动设置广播缺口
- Evidence refs:
- /tmp/aether-toolbar-core-final.jsonl
- /tmp/aether-toolbar-core-target-final.jsonl
- /tmp/aether-toolbar-broadcast-red.json
- Blocked on: none
- Next step: 读回真实Window结果；源代码冻结后release打包、重启和精确清理；仅提交本连续任务文件并非强推远程plugins

## Checkpoint Update

- Current todo: 官方批量启停和安装默认启用集成终验、preview极矮视口诊断、macOS build28交付与提交推送
- Active slice: 真实Window批量取消/启停/重启与四类安装生命周期
- Completed todos:
- 工具栏主旅程10项/重启1项、GPUI260通过；Core批量四类/CAS/冲突与runtime安装准确授权首轮通过
- Evidence refs:
- /tmp/aether-official28-default-red.log
- /tmp/aether-official28-core-green.jsonl
- /tmp/aether-official28-runtime-green.jsonl
- /tmp/aether-build28-plugin-rows.json
- Blocked on: none
- Next step: 读回当前visual构建和真实UI；修复具体失败，再完成全量Core/runtime、Clippy/fmt与macOS最新包

## Checkpoint Update

- Current todo: 修复preview极矮视口并完成统一回归、新包、推送
- Active slice: 首次使用批量开启通过；preview固定标题
- Completed todos:
- 空库批量装启12款、取消零写入、关闭撤权和独立重启通过；材质9项+重启1通过
- Evidence refs:
- /tmp/aether-build28-plugin-bulk.json
- /tmp/aether-build28-plugin-materials.json
- Blocked on: none
- Next step: 运行修正后preview和archive真实生命周期，统一workspace/default/clippy/fmt，macOS打包重启清理及提交推送

## Checkpoint Update

- Current todo: 本轮功能、验收、打包与清理完成；源码交付归当前plugins分支
- Active slice: delivery
- Completed todos:
- build28工作区776/0，最终GPUI260/0，17个Window场景85markers，签名helper29通过；实际用户profile已切换，过期文件清理完成
- Evidence refs:
- docs/evidence/plugin-platform/build28-checks.json
- docs/evidence/plugin-platform/build28-user-startup.json
- Blocked on: none
- Next step: 外部AX/系统合成/真实picker等待系统权限恢复；Windows继续暂停。提交与远端状态以plugins Git历史及工作状态为准。

## DriftCheckDraft

- Scope status: 用户追加工具栏与官方首次批量装启已纳入原计划；本轮仅macOS
- Compatibility status: Settings/Store/Registry和原权限owner保持；旧设置、第三方、CAS及回退兼容已验证
- Retirement status: 硬编码顺序、重复色卡、官方卸载和空库禁用批量入口退役；低层staging与公开卸载API保留
- New risk signals:
- 外部AX仍permission_denied，Windows暂停，均由独立待办承接
- Advisory decision: continue
