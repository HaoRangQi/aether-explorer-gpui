# 声明式皮肤组件树 - Reflection

<spec-entry category="quality" keywords="skins,ui-tree,hit-targets" date="2026-12-30" source="1ae2146；crates/aether-gpui/src/views/skin_tree/layout.rs:94；vendor/gpui-kit-material/src/components/button/hit_target.rs:65；target/p4-gate-14.log">

竖排图标看起来分开，实际命中区却能重叠。首次测量中，列表和网格的起点分别是 119 和 159 dp，命中区高度都是 48 dp，重叠了 8 dp。原因是 Material 用负外边距扩展了高 32 dp 的按钮。树渲染器现在为列内按钮及同类工具组件预留完整命中高度。保留相邻按钮边界不重叠的原生断言。

协议只决定组件顺序、可见条件和动作名称。工具按钮与原菜单共享动作定义和启用条件，执行仍走宿主入口。验证时既要看控件移动，还要点击改稿后的界面并检查文件浏览状态。

</spec-entry>
