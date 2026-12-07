# 材质切片交接反思

<spec-entry category="learning" keywords="material,serde,json,owners,retirement" date="2026-12-06" source="crates/aether-core/src/material_plugins.rs；crates/aether-gpui/src/views/glass/integration.rs；docs/aegis/work/2026-12-06-material-plugins/90-evidence.md">

新合同不应把 `deny_unknown_fields` 等同于 JSON object 约束：Serde 的 struct 还可接受字段顺序数组。材质 parser 和 Settings 原始值入口现在由同一 Core owner 检查 object 形状，再进行 typed 验证；公开 raw parser 保留第二次 typed 解码以拒绝重复字段。

旧逻辑定位于 `glass_decision` 只检查 `enableLiquidGlass`，及系统轮询原条件。旧的不经安装 gate 的请求路径已经由有效 Registry gate 替代。系统和壁纸渲染实现、无障碍回退、正常 wallpaper 背景以及 64 KiB 状态账本继续保留，原因是它们仍分别拥有平台效果、用户背景和资源生命周期；没有新 shader／调度平台或多存储 owner。

复杂度增加有边界：新 Core registry 和 GPUI 材质视图各有独立小文件；Settings 和 app 等既有大文件仅做原入口接线。native owner 中增加实际消费端测试，长测试块属于验收证据，后续可随测试增长移出；当前不为两种材质引入通用权限或扩展点平台。

架构对齐为 aligned：静态数据包沿 Settings CAS，宿主保持实际执行 owner。最终已由 root 在插件平台 ADR、DESIGN 和公开指南中同步，Core 与真实 GUI／重启完成，随 build 28 一并交付；证据见本任务 `90-evidence.md` 的最终记录。原 needs-verification 交接已被实际验收关闭，外部系统合成权限仍由独立待办承接。

</spec-entry>
