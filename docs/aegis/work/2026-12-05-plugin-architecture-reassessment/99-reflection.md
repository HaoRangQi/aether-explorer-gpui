# 插件体系积木式定制方向 - Reflection

<spec-entry category="learning" keywords="plugins,customization,composition,architecture,api,lifecycle" date="2026-12-06" source="docs/research/2026-12-05-plugin-architecture.md；docs/plugins/README.md；用户于2026-12-05的新定位；DESIGN.md；docs/plugins/sidebar-layout.md">

## 研究方向的收敛

- 定制工作台而非功能数量成为产品目标：基座持有事实和恢复；框架给出有限扩展区、命令和冲突规则；少量积木提供可配置外观、布局、入口与功能。
- 插件包提供可复用积木；工作台方案记录选用、覆盖、入口与键位。方案不能把本地目录、账户、凭据、任务或操作历史当成可跨机器共享的数据。
- 纯配置定制不需要预设执行代码；复杂算法与界面仍需要真实代码和公开 API。这修正了把重型运行时实验捆成首个 SDK 的顺序，不撤销用户此前对复杂插件、共享 API 和有效开发文档的要求。
- E0 使用同一组积木搭出轻透单栏和紧凑双栏，检验替换、切换、同步、分享与缺包恢复；E1–E3 分别限制代码、富 UI 和写入能力开放。仅换主题不通过。

## 架构对齐与交付边界

- Architecture Alignment: aligned。`DESIGN.md` 的文件、浏览、任务、操作与 Store 唯一 owner 不变；现有侧栏 v1 和独立配色保存行为不变。
- ADR Backfill: skip。此次修订是研究建议和实验门槛，没有实施或接受新的运行时/API 合同；不写 implemented ADR，也不修改 DESIGN 现行合同。
- Goal closure: 已把积木式方向写入研究、指南和阅读版并实际检查；最终 Aegis 检查及本地提交均完成。E0–E3 不是本轮实施验收项。
- Confidence: B。源码和材料可直接核对；E0 组合恢复、运行成本、故障设备取消与两平台富 UI 是后续验证依赖。
- TDD Route: skipped。仅研究、指南、阅读版与记录变更，无生产行为修改。
- Repair track: 研究与指南同步 E0、G16 和基座/框架/积木定义；阅读版 v5 已更新。
- Retirement track: 撤回“E1 必须先于全部定制能力”的旧顺序，按对应能力保留 E1–E3 验证；没有迁移或删除生产功能。
- Evidence used: 当前工作区的完整研究/指南、侧栏 v1 合同与 DESIGN；上轮已核验的源资料结论。原 Orca provider 会话和 transcript 未恢复或改写；只用于找出本次任务必要的交接内容。
- Artifact v5：更新日期后实际重查桌面首页；桌面 E0 表与 390px 窄屏配置规则表由结构与 CSS 相同的 v4 页面实际检查，E0 内容未变；6 个 v5 附件和别名与仓库源逐字相同。

## 下一步的实际 owner 与完成条件

本轮文档 owner 已完成交付、检查和本地提交。等待用户决定是否开始 E0 组合原型，不自动实施或推送。若 E0 获授权，目标仅先证明两套方案复用同一组积木、共用真实文件/任务/恢复基座并能解释替换与缺包回退，不能把 E0 扩成通用代码运行时。

</spec-entry>
