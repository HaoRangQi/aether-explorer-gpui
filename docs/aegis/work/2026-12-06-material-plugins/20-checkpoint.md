# 材质插件交接检查点

<spec-entry category="quality" keywords="material,plugins,tdd,handoff" date="2026-12-06" source="crates/aether-core/tests/material_plugins.rs；crates/aether-gpui/src/views/appearance/native.rs；crates/aether-gpui/src/ui_test/runner/material_plugins.rs">

已完成：schema 1／严格未知字段和 object 形状、来源枚举、16 KiB 包与 16 包/256 KiB Registry 边界；同来源启用冲突；安装和替换均停用；Settings CAS 与导入清官方来源；旧设置空库；Workbench 不携带材质库；真实 decision gate、原生撤效和壁纸取消/迟到结果拦截；官方管理和本地 JSON picker；外观来源按钮安装/启用状态；无 provider 时隐藏透明玻璃预设；新 UI 主场景/独立重启场景和三项旧专项的显式 fixture。

API：`MaterialPackage::parse`；`MaterialRegistry::{from_settings,install,set_enabled,uninstall,has_installed,is_source_installed,is_source_enabled}`；`MaterialSource::{Native,Wallpaper}`。UI 场景为 `plugin-materials` 和 `plugin-materials-reload`，已排除普通默认 fixture。root 的 appearance section gate 使用 `has_installed()`。

冻结：所有材质 production 于 2026-12-06 18:28:39 +0800 freeze；随后只修正新 runner 资源释放断言到原合同固定 `SNAPSHOT_OVERHEAD`（64 KiB），没有改 production。`settings.rs` 所有权已移交 theme owner。没有 commit、push、app 重启或产物清理。

已确认的证据：首轮 Core 3/3 实际 RED；第一轮合同 9/9 GREEN；native consumer 缺包仍请求 Native 的真实 RED→GREEN 1/1。额外 object 数组伪装反例已 RED，Core owner 已修复；最后新增 Workbench/形状后共 11 项 Core tests，最终 GREEN 和真实 GUI 由 root 的统一候选继续，不能把 earlier 9 项替代最终 11 项结果。

下一步 owner 为 root：统一 visual 增量编译后运行新主场景＋同 profile 独立重启、三项旧材质/设置专项、workspace/Clippy 和包内两份 JSON 验收；将统一 ADR、INDEX 和主交付证据同步。仅在实际失败或独立审查反馈后解冻对应源文件修复。

后续真实反馈：`/tmp/aether-build26-md3-settings.json` 的 6 个前置 marker 通过，Reduce Motion 空间量为 12 而失败。诊断追到旧 fixture 仅改 `App.reduce_motion`，真实 native owner 在下一次 render 从 OS 读取并恢复为 false。生产 owner 与 OS 策略合同正确，不能为了测试停止同步。修复改在既有 platform `test-support` 边界：scoped、线程局部的 Reduce Motion override，真实 UI fixture 先从源注入并通过 render 断言 native 已同步 App，再执行原点击／空间与 alpha 断言。未更改 native production 的策略读取或效果逻辑。新增两项 guard 测试覆盖嵌套恢复、其他 OS 字段不变和线程隔离，等待 root 释放 Cargo 锁后回归。

</spec-entry>

## Checkpoint Update

- Current todo: 完成主题保存修复、统一真实GUI、macOS build26和当前产物清理
- Active slice: build26-integration
- Completed todos:
- 两个声明式材质包与实际consumer接线冻结，独立规格/质量审查通过
- Evidence refs:
- /tmp/aether-build26-native-before.json
- /tmp/aether-build26-python-final.log
- Blocked on: 外部AX实际permission_denied；Windows按用户暂停
- Next step: 主题owner定向RED/GREEN冻结后统一visual、生命周期与重启、workspace、Clippy、release

## DriftCheckDraft

- Scope status: 原生玻璃与壁纸折射两个可选静态材质包沿原渲染owner接线；主题完成原需求的保存恢复
- Compatibility status: Settings CAS唯一owner、材质旧偏好保持、旧主题JSON和Workbench兼容；Windows暂停
- Retirement status: 撤销缺包亦能请求玻璃的旧路径；不复制shader或新增执行权限；旧经典库和提示退役
- New risk signals:
- 外部AX仍拒绝，OS合成与真实picker未通过；自有Window与包验收待统一运行
- Advisory decision: continue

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
