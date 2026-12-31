# macOS 工具栏胶囊玻璃补丁

来源：crates.io `gpui-fast-apple` 0.1.19，保留原 Apache-2.0 LICENSE 及其中的版权声明。

`backdrop-glass-pilot` 保留补丁的 feature 名称；Aether 的默认 `toolbar-glass` feature 在 macOS 启用此能力。材质包仍须显式请求 `backdropRefraction`，系统策略与原插件撤销继续生效。未启用 feature 时不改变 renderer 路径。

`backdrop_glass` 拥有每个胶囊的 GPU 输出纹理与光学 shader，renderer 在最终帧前按 marker 顺序取得应用内部背景，沿 rounded clip 的子 Scene 保留祖先背景并剔除玻璃与后景，避免反馈采样。调用方不回读像素、不采集屏幕，前景继续使用原 GPUI 控件。准备或 GPU 执行失败通过一次性通知触发原材质恢复，失败实例不重试；材质撤销释放输出。

当前每个可见胶囊增加一次整窗背景 render pass 和一次 compute pass；每窗复用一张背景纹理，最多 8,388,608 像素，单个输出最多 2,097,152 像素。除原三个胶囊外，`element.style.material = controlGlass` 可按组件自身圆角、比例和底色复用此路径。每窗每帧额外最多 4 块，单块最多 262,144、总共最多 524,288 设备像素，超出回到基础色。未实现区域采样优化和层叠玻璃。120 帧驻留检查验证内存有界，不能代表 GPU 耗时或所有设备的帧率；扩大范围前应测量 GPU 时间并评估区域采样。

shader 为 Aether 独立实现。FlClash/prism_ui 仅作机制研究与视觉参考。
