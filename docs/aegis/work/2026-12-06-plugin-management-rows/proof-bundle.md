# Proof Bundle - 2026-12-06-plugin-management-rows

## Method Pack Boundary

This proof bundle is an advisory Aegis Method Pack record. It does not determine evidence sufficiency, produce authoritative `GateDecision`, or grant `completion authority`.

## Task Intent

- Requested outcome: 四类插件统一紧凑行，官方只能启停、本地可卸载，打包并重启新版
- Scope: GPUI管理行与直接相关fixtures，不改变公共卸载API/存储/权限owner

## Impact

- Compatibility boundary: 仅管理 UI 禁止官方卸载；恢复、管理、测试工具继续使用原 API。
- Non-goals:
- 不合并 Registry
- 不新增协议或存储 owner
- 不恢复 Windows 验收

## Evidence Bundle Refs

- docs/aegis/work/2026-12-06-plugin-management-rows/evidence-bundle-draft-build28-delivery.json

## Drift Check

- Scope status: 用户追加工具栏与官方首次批量装启已纳入原计划；本轮仅macOS
- Compatibility status: Settings/Store/Registry和原权限owner保持；旧设置、第三方、CAS及回退兼容已验证
- Retirement status: 硬编码顺序、重复色卡、官方卸载和空库禁用批量入口退役；低层staging与公开卸载API保留
- Advisory decision: continue
