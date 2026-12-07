# 插件统一横向行与官方禁卸载 - Checkpoint

- Task ID: 2026-12-06-plugin-management-rows
- Current todo: 本切片交付已完成；保留既有外部环境待办。
- Active slice: done
- Blocked on: none
- Next step: 本轮停在运行中的 build 27；不自动恢复 Windows 验收或外部 provider 会话。

原真实 Window RED 在 `/tmp/aether-build27-rows-red.json`，实际暴露官方侧栏卸载入口。四类 renderer 已改为共用 `views/plugins/row.rs`；来源仍由原 Registry 判定。`plugin-rows`、侧栏及主题的生命周期与独立 reload 已通过。材质旧 fixture 将禁用当成卸载，已改为验证安装／参数保留、禁用控件与效果资源撤销；不改实际材质消费合同。

范围维持 GPUI 展示、用户可执行管理动作和直接 fixture。公开 Registry 卸载 API、权限审阅、禁用撤权、Settings CAS 与存储 schema 沿原 owner。Windows 继续暂停，原 provider 会话与 transcript 未操作。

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
