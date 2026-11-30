# 侧栏初态与主题绘制修复

Goal: 默认展开个人收藏、设备、远程访问；默认收起类型、位置、标签；选择配色后真实绘制随之改变。
Architecture: SidebarState拥有分组初态；theme模块拥有配色与过渡；Explorer设置写入与重载必须提供同一seed。
Tech Stack: Rust、GPUI、gpui-kit-material、隔离SQLite原生场景。
Baseline/Authority Refs: PRODUCT.md、DESIGN.md、用户截图及本轮明确修复授权。
Compatibility Boundary: 保留显式自定义颜色、炭灰深色表面、主题动画、用户其他设置与既有未提交工作。
Verification: 先运行失败回归，再修正唯一根源；cargo test/build/clippy/fmt；原生场景验证真实控件点击、快速换色、设置重载和截图；正常包签名后重启。

TDD Route: auto/strict。ArchitectureReviewRequired: yes（主题输入、Material绘制和工作台token跨模块链）。

## Tasks

1. 新增SidebarState默认值断言；新增theme-sidebar原生场景，在对比明显的seed间点击切换，记录预期palette和实际Material paint；运行RED定位源头。
2. 修复SidebarState默认值，分类场景显式打开分类；根据RED证据在canonical owner修复主题。不在各视图铺局部颜色补丁。
3. 原生回归覆盖浅/深、快速切换、持久化/重载及显式覆盖；检查截图与选择对比度；运行workspace测试与静态检查。
4. 更新设计依据与证据，正常构建，备份用户配置与现有应用，签名并替换本地包，优雅重启并确认设置保留。

Plan Pressure Test: SidebarState和theme已有清晰owner；原生输入验证生产者与消费者；不新增主题存储或fallback。
Plan-Time Complexity Check: theme约300行，直接修正；app.rs较大，仅在证据指向主题输入时做小范围修改，不借机重构。
Repair Track: 原生RED确认settings重载沿用旧seed、强调色输入旧缓存；色相RED确认选中容器与主色相差150度。统一apply_theme输入，删除palette错位色相，复用输入失效；SidebarState明确六分组初态。
Retirement Track: 删除错误默认/失效路径，不保留并行配色owner；原有显式覆盖继续使用。
Risks: 现有工作树有大量既有修改；仅修改所需文件。实时窗口AX权限缺失不阻塞隔离原生渲染，但不能声称已通过实时窗口GUI检查。

## 执行结果

四项实现与验证已完成。183项workspace测试、54项原生场景全部通过；Clippy、fmt与排除既有CSV CRLF后的diff检查通过。原生截图确认蓝/绿主题浅深色、同色系文件选中与侧栏折叠。正式build 4及profile备份、配置保留、启动与ZIP检查以`docs/evidence/theme-sidebar-product-delivery.json`为准。
