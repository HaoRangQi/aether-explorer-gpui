# 皮肤区域组合与独立交付 - Reflection

<spec-entry category="arch" keywords="skins,composition,plugin-boundary" date="2026-12-30" source="ce01900；974f0e7；e15311b">

验收标准是让发布后的宿主消费未见过的皮肤。以编译后生成的 ID 和原生布局几何作为证据，可以同时排除预先注册和仅更换颜色的实现。

皮肤作者只分发 JSON。组件与动作由 GPUI 提供，试用会话持有候选注册表，确认后才写入设置。文件模型不依赖皮肤，作者工具不依赖文件核心。应用仍负责验证设置、执行文件操作和保存状态。新增控件或业务操作需要相应的新能力，不能用皮肤脚本绕过宿主。

</spec-entry>
