# MD 菜单选择与初始设置还原 - Reflection

<spec-entry category="learning" keywords="settings,menu,reset,verification" date="2026-12-08" source="crates/aether-core/src/settings.rs；crates/aether-gpui/src/views/settings/maintenance.rs；crates/aether-gpui/src/ui_test/runner/settings_controls.rs；docs/evidence/plugin-platform/build34-checks.json">

结果：build 34 已于 00:21 沿用户原 profile 启动，提交收尾时 PID 39128 仍存活。外观首屏明确选择 MD（默认）／系统菜单，安装与启用提供方不再替用户选择样式；设置侧栏常驻还原入口，Material 确认后沿原 Store CAS 恢复偏好并广播所有窗口。按用户明确偏好，交付时仅通过 Settings／Store CAS 将菜单选择改为 MD（revision 61→62），其他偏好、代码插件和工作台记录保持，未替用户执行初始化。

验证：Core 362 passed／0 failed／0 ignored、GPUI lib 268 passed／0 failed；9 个真实 Window 场景共 54 markers 全部通过，112 个可用搜索目标实际可视且零 Settings 写入。维护场景直接覆盖取消／Escape 零写、陈旧确认拒绝、多窗默认值、壁纸资源释放、用户记录与真实文件保留。全目标 visual-test／ui-profiler Clippy、fmt、默认 arm64 release、deep strict 签名、448 项 ZIP CRC、110 个普通文件逐字节比对及隔离 profile 双启动通过。最后仅改测试模块，不影响已签名的默认 release。

原因与修正：原 Settings 把菜单提供方启用自动投影为样式选择，造成官方批量安装后默认变成系统菜单。现在提供方只拥有可用性，useSystemContextMenu 继续拥有显式选择。原初始化入口藏在文件行为中且使用原生 prompt，现共用 Material 确认；保存前复核 revision、活动任务和草稿，保存后使用 apply_workbench_settings／broadcast_settings 更新所有消费者。旧 profile 的显式系统选择与导入保持。

控件回归保留了 RED：合成拖动中异步等待会混入宿主原生指针事件，现同一同步输入序列内读取并释放；窄窗分类被裁切时，旧脚本误用上一页坐标，现先滚动揭示分类、点击并确认选中，再等待分类动画稳定。最终完整控件场景 8 markers 通过，生产 slider 未改。

架构对齐：Settings／Store 继续是唯一保存 owner，菜单消费者仍使用同一个 bool；初始化共用原维护 owner，未新增 schema、依赖或持久字段。DESIGN.md、计划和语言／菜单指南已同步。ADR Auto Backfill 判断 skip：本轮恢复既有 MD 默认语义并完善原维护 UI，未建立独立的新架构机制。

复杂度：Core settings.rs 1025→1025 行，原 owner 内减少自动投影；app.rs 1508→1509 行仅加 Dialog 变体；dialogs.rs 763→774 行只接分派。maintenance.rs 123→180 行，最长新增确认方法 53 行；新 context_menu.rs 41 行。无新增超过 800 行的生产文件，后续新增设置行为继续放在各自模块。净复杂度为有理由增加，原大文件仅接线，建议 monitor，不新增通用配置或重置框架。

修复与退役：已删除“安装／启用即选择系统”和“选择 MD 即停用提供方”的耦合路径；原生重置 prompt 已替换，文件行为中的旧入口作为到同一确认实现的快捷入口保留，无第二个保存路径。用户数据和独立代码 Registry 保留。最终精确清理 758 个旧普通文件，回收 1,621,639,168 字节文件占用，5,415 个当前文件和全部 7,550 个目录保持；当前 app、ZIP 及恢复包保留。

证据边界：未修改的 helper 合同沿用 build 31；外部 AX／系统合成／真实 picker 仍依赖原有权限，Windows 继续暂停，Finder Services 仅评估。图片缓存 2048 像素与折射 1× 限制保持。证据读取使用本轮 JSON 汇总与有界原始日志回读，未读取旧 provider transcript。

功能目标状态 satisfied，交付验收停止条件 done。本次用户追加的远程保存继续通过正常提交和推送 origin/plugins 完成，实际提交与远端读回结果记录在任务状态中。置信度 B：本轮内部交互、包与启动有直接证据，外部系统验收保留既有依赖。

</spec-entry>

Method Pack output does not grant completion authority.
