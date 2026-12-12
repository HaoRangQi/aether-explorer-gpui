# 浅深配色绑定与工作台视觉收敛

<spec-entry category="arch" keywords="theme,bindings,contrast,zoom,appearance" date="2026-12-13" source="用户本轮浅深主题绑定方案与自动文字颜色要求；DESIGN.md；settings/colors.rs；app.rs::apply_theme">
## Goal

浅色和深色分别记住完整配色，默认白色和黑色；基础色、雅色与自定义方案共用规则。所有配色所见所得，不因绑定浅／深槽而改变：主题只调度整套配色。切换方式默认跟随系统，也可固定浅色、固定深色或自定义两个本地起始时间；支持跨午夜，拒绝同一时间，启动／唤醒校正。列表下限为 50%，分栏仍为 70%。

## Architecture / Tech Stack

Rust / GPUI / Material，Settings 仍是唯一持久 owner。新增有界的 `themeBindings` 两槽，沿现有保存配色的 seed、surfaceSeed、15 色与 exact 快照恢复，不复制插件库或增加存储表。当前扁平颜色字段保留作为编辑与旧消费者的活动投影。修改当前配色自动记入当前浅／深槽；另一个槽只在明确“使用当前配色”或恢复默认时改变。切换模式恢复对应槽；跟随系统沿现有窗口 appearance observer，定时只在既有 App 生命周期内低频核对本地墙钟。旧 profile 缺字段时保留当前配色，并初始化另一槽为默认，不重置字体、文件布局、插件启停或用户数据。基础色按自己的色样明暗生成一次固定视觉方案，雅色使用固定原色角色，自定义保留完整快照；渲染不以当前调度槽改变配色。

## Baseline / Authority

用户明确提出绑定机制，取代“把浅深作为两套配色”以及“给雅色派生明暗”的前述建议。`DESIGN.md`、`settings/colors.rs`、`settings/palettes.rs`、`theme/plugin.rs` 为直接基线。雅色 exact 三色与非雅色 UI 禁用合同继续有效。已有官方包要求显式升级；旧 1.0.0 不自动覆盖，改为在更多配色附近提供明确的升级动作。

## Compatibility / Ownership

绑定是配色快照，删除自定义库条目不删除已绑定快照。插件引用仅在包仍可用时恢复 active；独立快照保证已明确保存的颜色可恢复，沿现有 Workbench 缺包恢复语义。普通主题选择、微调、绑定和恢复均沿原 Settings CAS。底色明暗决定默认文字，不能用“浅／深槽标签”决定文字；用户显式细调保持有效。

## Tasks / Verification

1. 修改现有缩放回归：列表 50/60/70 均可保存，49 拒绝，分栏 69 拒绝；运行 RED。修改 Core 范围、ViewMode、slider 与 runner 范围，运行 GREEN。
2. 为绑定补最小 Core 回归：白黑默认、原子校验、基础／插件／自定义快照、浅深往返、旧 profile 与存储 round-trip、定时边界／跨午夜／同值拒绝。RED 后在 `settings/theme_bindings.rs` 内实现，Settings 仅接入字段与校验；Workbench 包含绑定和定时字段。
3. 在外观明暗控件下提供两条紧凑绑定行，显示名称、色点、使用当前、恢复默认。普通选色自动保存当前槽；切换模式/系统/重启共用恢复 owner。新增 UI runner 验证真实点击和重启。
4. 在共用主题解析器固定配色输出（明暗槽不参与改色），修正缺省正文／选中前景：按实际背景选择深浅字并保证 4.5:1；覆盖全部基础色和 10 套雅色，断言两槽产生相同 Scheme。隔行底色降低常驻对比，选中行不被 hover 擦除，缩小非活动控件色块；不引入色卡外常驻雅色底色。
5. 运行 Core、GPUI visual-test、fmt/Clippy 与定向 smoke，检查实际浅底、深底、雅色、自定义和 50% 列表窗口。复用 `target/release` 缓存交付新本机 App/ZIP，保留当前可回退包直到新包可用；历史产物只留最新，不清空废纸篓。

## Pressure Test / Risks / Retirement

`settings.rs` 与 `app.rs` 已较大，绑定序列化、校验、快照应用放入专属 settings 子模块；UI 绑定行独立于外观大函数。无新服务、无第三方依赖、不改正式签名边界、不动拼音。原有活动字段不删除，以保护导入、AI 设置、工作台与旧调用入口；不新增第二个持久 owner。最重要风险是模式恢复盖掉新选色，因此选色与槽记忆必须在同一内存变更及 CAS 保存中完成，覆盖批量选择和系统切换路径。
</spec-entry>
