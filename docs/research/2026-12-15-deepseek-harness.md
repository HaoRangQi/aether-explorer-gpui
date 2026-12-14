# DeepSeek Harness 给 Aether 的启发

本次在 Aether 验证两种扩展。一种允许第三方替换工具栏样式，另一种允许独立插件给已选窗口材质追加色卡。两者都能在应用运行中安装和撤销。窗口折射算法目前仍在宿主中。

## DeepSeek 如何把默认产品也做成插件

调研依据为 DeepSeek 官方仓库 [5cbf6b8](https://github.com/deepseek-ai/deepseek-harness/tree/5cbf6b8d614020bb10f4c1343b0f26c61a40767f) 的文档、实现和测试。

1. **产品由一组默认插件组成。** [架构说明](https://github.com/deepseek-ai/deepseek-harness/blob/5cbf6b8d614020bb10f4c1343b0f26c61a40767f/docs/architecture.zh.md)把服务的定义、实现和使用者分开。连 Agent 的默认运行循环都由独立包实现。启动配置组装整棵插件树，用户可替换其中的实现。使用方只依赖稳定的服务名和接口。
2. **插件也能开槽。** [Web Client Slots](https://github.com/deepseek-ai/deepseek-harness/blob/5cbf6b8d614020bb10f4c1343b0f26c61a40767f/docs/subsystems/slots.zh.md) 中只有 `root` 是内建声明。父组件可以声明子槽位，其他插件等它出现再挂入。父组件移除，子槽位和绑定到它的注册一同撤销。通用设置分组就是这样拥有自己的设置行。
3. **新增、替换和包装有各自的规则。** `single` 选一个实现，`list` 按 ID 追加条目，`keyed` 根据调用方给的键取实现，`chain` 选择首个匹配项，`hoc` 层层包装已有内容。复用列表中的同一个 ID 可以替换该行。`priority` 数字越小越优先，`order` 决定不同列表条目的排列位置。[槽位单测](https://github.com/deepseek-ai/deepseek-harness/blob/5cbf6b8d614020bb10f4c1343b0f26c61a40767f/packages/client/ui-slots/tests/core.client.spec.ts#L143-L231)还覆盖了重复注册、顺序相同、释放后重新注册。
4. **注册和释放成对出现。** [设置插件](https://github.com/deepseek-ai/deepseek-harness/blob/5cbf6b8d614020bb10f4c1343b0f26c61a40767f/packages/client/ui-settings-general/src/client/index.ts#L255-L295)先等待访问条件和 `sidebar.settings`，再注册快捷键与设置入口，并声明标题、操作列表等子槽位。释放函数同时调用 `disposeCommand()` 和 `disposeSlot()`。这是停用功能后快捷键也随之失效的直接依据。
5. **行为扩展有明确的调用点。** [工具执行管线](https://github.com/deepseek-ai/deepseek-harness/blob/5cbf6b8d614020bb10f4c1343b0f26c61a40767f/packages/core/tools/src/pipeline.ts#L314-L333)将执行前决策、[执行本体](https://github.com/deepseek-ai/deepseek-harness/blob/5cbf6b8d614020bb10f4c1343b0f26c61a40767f/packages/core/tools/src/pipeline.ts#L421-L430)、[结果处理](https://github.com/deepseek-ai/deepseek-harness/blob/5cbf6b8d614020bb10f4c1343b0f26c61a40767f/packages/core/tools/src/pipeline.ts#L622-L636)分开。使用 [Cordis 的 `waterfall`](https://github.com/deepseek-ai/deepseek-harness/blob/5cbf6b8d614020bb10f4c1343b0f26c61a40767f/docs/cordis-primer.zh.md) 时，观察者调用 `next()` 继续分派，拥有决策权的监听器可以直接返回。前置决策放行后，执行管线仍会检查自身的约束。

公开槽位会形成兼容负担。DeepSeek 的[设置迁移指南](https://github.com/deepseek-ai/deepseek-harness/blob/5cbf6b8d614020bb10f4c1343b0f26c61a40767f/docs/upgrade-guide/v0.2.3-alpha.2/general-settings-group-slots/guide.zh.md)记录了一个具体问题。内置行移动到新分组后，第三方沿用旧槽位会多出一行。Aether 的 `backgroundPresets` 因此只描述能力。宿主可独立调整页面位置、窄窗布局和搜索导航。

## Aether 如何划分宿主和插件的职责

| 能力 | 插件带来的内容 | 目前能换到哪一层 |
| --- | --- | --- |
| [ZIP 压缩](../plugins/archive-and-overrides.md) | 可执行的编码算法 | 用户选择同一槽位的编码器。宿主提供有限输入输出、验证和提交。代码插件已有 `replaces`，替代指定的插件贡献需要用户确认。 |
| [工具栏材质](../plugins/material-plugins.md) | 颜色、渐变、圆角、浅深色和阴影 | 同一程序能加载[玻璃](../../plugins/materials/toolbar-glass.json)或[冰蓝](../../examples/toolbar-ice.json)。GPUI 负责画图、按键、点击和辅助功能。该接口只表达样式。 |
| [窗口材质](../../plugins/materials/wallpaper-refraction.json) | `native` 或 `wallpaper` 选择值、当前来源的预设 | 两个渲染后端、滑杆和系统调用仍在宿主。第三方包尚不能提供第三种折射算法。 |
| [独立色卡](../../examples/glass-swatches.json) | 预设按钮、搜索词、色值和点击后应用的参数 | 依赖已选且启用的窗口来源，多个包可以同时生效。宿主负责控件绘制和写入检查。 |

## 本版的选择与验证

<spec-entry category="arch" keywords="materials,extension,slots,lifecycle" date="2026-12-15" source="crates/aether-core/src/material_plugins.rs, crates/aether-gpui/src/views/settings/colors/presets.rs, crates/aether-gpui/src/ui_test/runner/material_plugins.rs">
保留现有 `MaterialRegistry`。由公开的类型和校验规则定义两个扩展点。`toolbar_style()` 返回一个可选的绘制方案，空槽沿用原控件。发生同来源冲突时由用户明确停用旧包，避免安装顺序改变界面。`selected_color_presets()` 返回当前来源及其扩展的有序列表。`None` 表示父来源不可用，空列表表示仍可使用基础透明度控件。

设置同步时刷新材质快照。编辑器和搜索从同一解析规则获得有效项。停用后下一次查询自然去掉对应贡献，点击时再次核对所属包和预设内容。这样无需另外维护每个插件的 UI 注册表。宿主定义了这两类槽位，插件不能任意声明新的槽位类型。所有绘制都使用已验证的数据，避免每次重绘执行外部代码。
</spec-entry>

原生场景 `plugin-materials` 在同一进程切换普通、玻璃和冰蓝工具栏，核对第三方包像素，卸载后核对原主题底色。`material-slots` 先安装独立色卡，再安装窗口来源，点击「潮汐蓝」得到 `#589AD866`。停用窗口来源后不透明度和预设消失，重新启用后恢复。`material-slots-reload` 用同一份设置重启并卸载色卡，官方预设和已选颜色保留。搜索单测单独检查中文名、英文名及停用后的匹配结果。

下一项值得验证的是第三方折射算法。先定义受限的图像输入、输出和取消接口，测量拷贝与计算开销能否满足现有 128 MiB、250 ms 预算，再决定是否复用现有 Wasm 运行时。系统窗口调用、权限校验和纹理回收仍由宿主负责。要证明核心体积变小，还需在移出算法后对比最小发行包及依赖。
