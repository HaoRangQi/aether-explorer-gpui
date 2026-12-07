# 主题插件双分类与真实撞色小卡片 - Reflection

<spec-entry category="arch" keywords="theme,owner,retirement,compatibility" date="2026-12-06" source="crates/aether-gpui/src/theme/plugin.rs；crates/aether-gpui/src/views/settings/palettes.rs；docs/aegis/plans/2026-12-06-plugin-theme-collections.md">

## 冻结时的实现判断

- 保留原 Settings CAS、ThemeRegistry、Workbench 与 theme 的状态 owner；独立 theme/plugin.rs 只持有双色 Scheme 合成和原有有界缓存，不新增持久状态。
- 旧八色库、安装 CTA 和 PALETTES 常量退役；基础 SEEDS、任意旧十六进制主色、高级覆盖和旧主题 JSON 解析继续有效。测试 fixture 通过正式 ThemeRegistry 安装数据，不保留产品的经典色路径。
- 官方 0.2.0 保留原前八及精选四款的 ID；旧安装不会被读取目录时更新，用户点击随附版本安装才替换。
- 原工作台缺包仍以主 seed 快照恢复，并清除上一方案背景种子。独立审查发现仅保存 15 项 colors 无法恢复完整 Scheme；最终增加可选 `surfaceSeed`，仍由原 Settings 唯一持久化，预览、应用与保存使用同一算法。基础 seed 选择与显式 accent-only 导入均清除旧种子，无关局部导入保留现值。
- theme/mod.rs 仍少于 800 行，双色合成已分出 owner；分类布局和单张卡片在原插件主题视图内拆为两段函数，删除旧卡片路径后总体职责稳定。既有 appearance 与 render_theme_plugins 长函数未在本切片重构。

## 最终验收责任

root 已消费冻结候选及独立审查结果，完成最终 GREEN、实际渲染图、macOS build 28 包与重启，统一更新架构基线和交付记录。最终证据见本任务 `90-evidence.md` 与工具栏收尾记录；外部 AX、OS 合成和 Windows 保留原环境边界。

</spec-entry>

Method Pack output does not grant completion authority.
