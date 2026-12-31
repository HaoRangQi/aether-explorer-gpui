# macOS 工具栏胶囊玻璃补丁

来源：crates.io `gpui-fast-apple` 0.1.19，保留原 Apache-2.0 LICENSE 及其中的版权声明。

`backdrop-glass-pilot` 保留补丁的 feature 名称；Aether 的默认 `toolbar-glass` feature 在 macOS 启用此能力。材质包仍须显式请求 `backdropRefraction`，系统策略与原插件撤销继续生效。未启用 feature 时不改变 renderer 路径。

`backdrop_glass` 拥有每个胶囊的 GPU 输出纹理与光学 shader，renderer 在最终帧前按 marker 顺序取得应用内部背景，沿 rounded clip 的子 Scene 保留祖先背景并剔除玻璃与后景，避免反馈采样。调用方不回读像素、不采集屏幕，前景继续使用原 GPUI 控件。准备或 GPU 执行失败通过一次性通知触发原材质恢复，失败实例不重试；材质撤销释放输出。

每个可见胶囊仍有一次背景 render pass 和一次 compute pass；只栅格化本帧最大宽高加采样余量的矩形。每窗复用一张底板和独立深度纹理，最后一块消失时释放。负 viewport 原点只影响光栅化，片元恢复窗口坐标；采样核或折射上限变动时同步调整边距。仍需遍历背景场景，不支持层叠玻璃。

窗口最多 8,388,608 像素，单个输出最多 2,097,152 像素。除原三个胶囊外，`element.style.material = controlGlass` 可按组件自身圆角、比例和底色复用此路径。每窗每帧额外最多 4 块，单块最多 262,144、总共最多 524,288 设备像素，超出回到基础色。

测试构建设置 `AETHER_GLASS_TIMINGS=1` 可按 Metal 命令缓冲区记录微秒数。M1 Pro 上交错运行两轮 `glass_pilot --verify`，各阶段略过前 32 次：背景中位数由 2.81 / 2.66 ms 降至 0.42 / 0.36 ms，计算由 0.074 / 0.092 ms 变为 0.195 / 0.308 ms。各阶段调度可重叠，不能据此推算整帧帧率。首轮五张对照图每张最多 11 个像素变化，最大通道差 1。

shader 为 Aether 独立实现。FlClash/prism_ui 仅作机制研究与视觉参考。
