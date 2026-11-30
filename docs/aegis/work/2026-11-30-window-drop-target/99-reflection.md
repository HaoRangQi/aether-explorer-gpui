# 整窗拖动非标签区落点修复 - Reflection

目标修复与本地build7交付已完成。原标签栏命中没有扩大，错误来自整窗共用单标签的无效落点取消。`gestures::sample`现明确区分真正strip拒收与普通非strip窗口落点；未在平台或松手后新增补移逻辑。

架构对齐：符合Explorer/Tab、Windows与AppServices现有所有权。既有标签窗口ADR原地补充落点边界；DESIGN、README、spec与F116同步。没有新增决策分支、配置或数据格式。ADR Backfill采用amend；无需第二篇相同决定。

复杂度：生产文件由460到463行，局部12增9删；既有980行tab_windows runner仅加子模块声明，新218行场景放在子模块。没有新生产owner、fallback或adapter，净复杂度稳定，无新增重构要求。

Repair Track：修正整窗非标签区落点分类，RED直接复现后7项定向及54项相关原生派发回归通过。
Retirement Track：替换`over_app && target.is_none()`统一误拒收；真正strip拒收、单标签内容区拒收、Escape/目标失效与提交失败恢复继续作为不同契约保留。没有遗留第二套分类逻辑。
Residual Risk：真实鼠标、跨屏/全屏等系统输入仍待实机验收；整体迁移、安全与发行验收不在本修复完成结论内。

用户已明确授权本地Git提交。交付、证据、文档门禁与暂存审阅已完成，执行已授权提交；不推送。工作记录保存检查命令和边界，不代替真实结果。
