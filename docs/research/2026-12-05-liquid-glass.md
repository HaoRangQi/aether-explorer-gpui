# 两个玻璃项目的实现研究与本项目接入判断

研究日期：2026-12-05。研究的是本机源码快照，结论以源码和本次实验为准。交付目标是施工方案，不是已经实现的产品效果。

配套文件：

- [施工方案](../aegis/plans/2026-12-05-liquid-glass.md)
- [可独立编译的 Rust 参考算法](liquid-glass/optics_reference.rs)
- [验证图生成器](liquid-glass/render_probe.rs)与[实际算法验证图](liquid-glass/optics-probe.png)
- [审核记录与本次验证](liquid-glass/review.md)

## 1. 结论：借鉴两个项目的不同部分

推荐保留 Material 3 的布局、色彩和文件工作台结构，只替换少数导航表面。先修复已有原生材质的状态与遮盖问题，再提供明确命名的“应用壁纸折射”来源，通过受控背景、CPU 采样、缓存和 GPUI RenderImage 实现可调的全表面折射。两种来源互斥，不叠加。

这给出两种诚实的能力：

| 来源 | 看见什么 | 谁负责折射 | 工程边界 |
| --- | --- | --- | --- |
| 系统原生 | 系统原生材质允许展示的窗口背景 | AppKit NSGlassEffectView | macOS 26+，效果、背景采样和具体光学参数由系统决定 |
| 应用壁纸 | 本应用自己拥有的壁纸与主题底布 | 应用生成的位移采样图像 | 无屏幕录制权限；支持确定的全卡折射、色散、测试与缓存 |

“应用壁纸”不读取文件行、视频、菜单或其他窗口的像素。如果产品以后明确要求折射任意 GPUI 内容，需要单独改造离屏 renderer；如果要求完全复制 rustyfiles 的实时桌面，需要单独设计 ScreenCaptureKit 的授权、窗口排除和合成路径。不能把这两项写成现成 API。

## 2. 研究边界与快照

| 对象 | 本机位置 / 版本 | 本次阅读重点 |
| --- | --- | --- |
| rustyfiles | /Users/macos/Downloads/Projects_Git/rustyfiles；HEAD 7bf2a7c2，2026-12-01 | rf-app/glass、liquid、glass_watch；rf-win/glass 的 shader、GPU、捕获、线程、生命周期和测试 |
| Web glass | /Users/macos/Downloads/Projects/YanJiu/glass | README、RESEARCH、全部文件结构；app.js 光学、合成、适配和调度；styles.css token 与降级 |
| 本项目 | HEAD f3848ef，2026-12-05；起始 git status 干净 | WindowEffects、VisualAssets、主题、设置、壁纸服务、root、native smoke runner |
| 当前依赖 | gpui-kit 0.11.0，默认 gpui-pre 0.3.14；Material 0.3.0 使用仓库 vendor patch | 以 Cargo.lock 和激活 feature 为准，不因为 lock 中出现 gpui-fast 就当它正在启用 |
| Apple SDK | MacOSX27.0.sdk 的 NSGlassEffectView.h | macOS 26 基础 API；effectIsInteractive 是 macOS 27 才新增的 API |
| 本机系统 | macOS 27.0.1，build 26A434 | 只是本次研究环境，不代表最低兼容系统已经测试 |

Web README 还引用了相邻的 gpui-glass。只把其 README、GPUI-RESEARCH 和 upload/drop_image 片段作为补充交叉证据；它使用 GPUI 0.2.2，不能替代本项目 0.3.14 依赖源码核对。它报告的 8 ms / 31 ms 等数字没有当作本项目性能证据。

近期记录检查：docs/aegis/work/2026-12-01-rustyfiles-adoption、2026-12-03-theme-coherence、2026-12-04-review-fixes 已提供相邻基线；没有把已完成的目录、主题、终端任务重新打开。仓库 Aegis README 明确 baseline 目录尚无独立快照，本次以 DESIGN.md、Cargo.lock 和实际 owner 为准。

## 3. rustyfiles：真正复杂的是背景获取与生命周期

### 3.1 完整数据流

    Windows 桌面
      -> Windows.Graphics.Capture session / DXGI Desktop Duplication
      -> 排除本进程玻璃窗口及相关 popup，处理跨进程玻璃反馈
      -> 裁剪窗口附近区域，留足折射和模糊边界
      -> D3D11 13-tap downsample mip 金字塔
      -> HLSL PSGlass：SDF、Snell rim、采样、调色、高光、shadow、lenses
      -> DirectComposition 的后层 swap chain
      -> 透明 GPUI scene：图标、文字、控件

定位证据：rf-win/src/glass/mod.rs:1–69；engine.rs:254 在同一 HWND 创建 topmost=false 的 composition target；glass.hlsl:1–31 解释单位、色域及 frost；gpu.rs 的 prep/glass_pass 共用于 live 与 offscreen。

这里的玻璃不是 GPUI 的内置 backdrop-filter。GPUI 不被修改，但它上面绘制的是透明 scene，Windows 的另一个 composition target 在后面绘制桌面光学图像。这条合成路线依赖 Windows，不是 macOS 可以直接照搬的布局技巧。

### 3.2 背景捕获的两个分支

- 支持且允许无边框 capture 的系统使用 WGC session 自己的排除表，不把窗口整体从用户截图隐藏。
- 否则使用 Desktop Duplication + WDA_EXCLUDEFROMCAPTURE，代价是这些玻璃窗口也可能从普通截图、录屏和屏幕共享消失。
- session 后续失败会切换捕获后端，不是只在启动时判断一次。
- 多进程玻璃的背后图像可能包含对方旧帧，叠加饱和度等增益形成递归反馈。crossproc.rs 通过 z-order 与相交区域决定排除，并处理排除表被系统拒绝的情况。

可借鉴的是“显式能力、状态和失败原因”，不借鉴“为视觉效果默认要求屏幕捕获”。当前本项目主线不引入这条权限链。

### 3.3 光学实现

1. 用圆角矩形 SDF 计算真实轮廓距离 D。
2. 边缘宽度 B 和厚度 T 确定 bevel；height profile 使用四次超椭圆截面。
3. 从截面斜率得到入射角，以 IOR=1.5 的 Snell 关系得到横向位移。
4. 距离来自真实轮廓；法线来自半径至少为 B 的较圆轮廓，避免小圆角、大 bevel 之间的对角接缝。
5. frost 在背景金字塔中预处理，再做位移；不是把清晰图像折射后随意再模糊。
6. RGB 可按不同位移采样，但当前 regular 出厂参数 dispersion=0、zoom=1；不能仅因 shader 有色散代码就宣称默认效果有明显 RGB 彩边。
7. rim highlight、暗线、shadow、AA coverage 与背景采样分开计算，文字在 GPUI 前景保持清晰。

默认 regular 参数证据：rf-win/src/glass/gpu.rs:156–204。默认 blur 约 10.351 逻辑 px，max_bezel 44，depth 1.6，rim_frost 0.12。是该项目当前参数，不是本项目必须复制的美术标准。

### 3.4 选中 lens 和移动同步

rf-app/glass.rs 把侧栏、设置列表、当前标签、“+”定义为有限 slot；key 区分“换选中项”和“同一项因滚动改变位置”。几何在 GPUI paint 时取得，统一乘 scale 转 device px。

由于引擎后层和 GPUI 前层可能相差 1–2 帧，滚动时 lens 会落后文字。项目没有靠调快动画掩盖，而是使用 Rest / Moving / Settling：移动时同帧绘制普通选中底，稳定 140 ms 后恢复 lens，再保留约 70 ms overlap。换选中项的 glide 另有约 450 ms 容忍窗口。

本项目采用同样的原则：位置过期的折射图像直接不展示，原来的 Material 底始终可用；背景任务完成后按 generation 和几何键提交。

### 3.5 线程、能耗和错误

- 一个引擎线程拥有 GPU/capture 对象；UI 只发命令，不执行捕获和像素处理。
- 不可见、最小化、完全遮挡的窗口不准备、不绘制、不读回。
- 捕获目标上限随电池和前后台变化；隐藏一段时间后释放 session 和背景金字塔。
- Starting / Running / Failed / Off 的状态不是一个 bool；首次有可显示帧后才切透明前景。
- 失败时撤下玻璃并解除 capture exclusion，不把窗口留成空洞。
- glass_watch.rs 的 popup 不无限重试；长期窗口重试也有限次数和延迟。

可移植结论：在原 owner 中加入有界异步状态、几何失效、故障回填、任务停止与图像释放。不能把 Windows 上的 60/30/20 FPS 调度数字直接当作 CPU RenderImage 路线的预算。

## 4. Web glass：全表面位移，而不是更大的 blur

### 4.1 视觉结构

底层程序化场景 + 全表面折射层 + 低强度 tint + 边缘内光与 shadow + 正常 DOM 内容。卡片的布局、文字、进度条都没有进入折射输入。

CSS 负责材质 token、tint、阴影、过渡和可访问性；JS 负责场景、自适应、几何与折射。重要入口：app.js:908 sampleUnderCard，961 applyGlass，1188 drawSyntheticLens，1305 getSyntheticGeometry，1421 buildLens，1555 lensBodyGradient，1600 makeLensMap。

### 4.2 两条输出路径

| 路径 | 做法 | 真实输入 |
| --- | --- | --- |
| Chromium SVG | 2× 位移图的 R/G 编码 dx/dy；feImage + 3 次 feDisplacementMap + 通道分离 + screen 合回 | 浏览器 backdrop |
| Canvas synthetic | 重绘场景中卡片对应区域；缓存偏移；三通道双线性采样；图像放在卡片下面 | 自己持有的 sceneCanvas，不是任意 DOM 截图 |

检测既有 UA 分支又有 CSS.supports，不能把“语法支持”当成实际像素结果。缓存包括尺寸、radius、rim、refraction；移动不重建几何。map decode 完成后用 token 拒绝旧异步结果。

### 4.3 全卡高度场

    u = (x - width/2)/(width/2)
    v = (y - height/2)/(height/2)
    window = (1-u²)²(1-v²)²
    q = 1/[1+0.85((u-0.16)²+(v+0.09)²)] + 0.09 sin(1.6u-1.2v+0.9)
    bodyOffset = analyticGradient(window*q) * bodyGain * bodyRangeMask
    rimOffset = inwardNormal * 1.1*rim*(1-depth/rim)^2.6
    totalOffset = clampLength(bodyOffset + rimOffset, 1.1*rim)

bodyGain 用 25×25 网格估计峰值，把体位移标定到 min(18, 0.36*maxOffset) 逻辑 px。这里沿用参考实现的归一化坐标艺术标定，不再除 halfWidth/halfHeight。若改成物理空间高度梯度，必须整套重标定，不能只加两个除法。

refraction 滑块表示“体折射覆盖范围”：0 仍保留 rim，1 才有完整体位移。它不是总开关。色散采样为 R=(1+s)δ、G=δ、B=(1-s)δ。参考 demo s=0.15；本项目初值 0.03，只在测试展示中使用 0.15。

### 4.4 不能盲抄的数学描述

README/RESEARCH 中“矩形窗在圆角边界高度和导数同时为零”的说法过强。这个多项式只在 u=±1 或 v=±1 的矩形外沿严格归零；圆角弧中间两者通常都没有达到 ±1。配套 Rust 测试 rounded_gate_is_needed 给出了反例。

本方案保留成熟的 bodyGradient，并给体位移乘基于真实圆角距离的平滑 gate；整个位移场作为可控视觉模型，不把修改后的场冒充严格 Snell 解。轮廓法线借鉴 rustyfiles 的分离距离与方向策略。二者都附数值测试。

### 4.5 自适应与可读性

- 5×3 采样；平均亮度剔除最暗和最亮各 2 点；texture 使用完整 15 点范围。
- 深色固定浅 ink；浅色在 0.45/0.55 阈值间迟滞切换，避免闪字。
- density 随文字和背景接近程度、纹理与色度增加；饱和度按 chroma 衰减。
- guardContrast 是 8 次有限尝试，达到 density 上限后仍可能不满足 4.5:1。参考文档自己在 §7.5 说明了这一点。
- 15 个采样点不能证明整块表面最坏对比度。本项目保留 Material 前景色，通过扫描最终背景像素、提高 scrim 到足够强度保证阅读区域；自定义颜色冲突明确提示，不偷偷改用户文字色。
- reduced transparency / forced colors 使用实色；reduced motion 停止装饰动效，但不会阻止拖动时几何立即更新。

## 5. 本项目不是从零开始

| 已有 owner | 本次核实结果 | 施工含义 |
| --- | --- | --- |
| platform appearance.rs:60–242 | WindowEffects 持有主线程 NSWindow/content/effect；LiquidGlass 动态查类，effect 挂在 GPUI content 的 sibling 后层 | 复用 owner；不另建窗口接管器，不擅自 reparent GPUI 根视图 |
| views/appearance.rs:300–361 | revision=(mode, enableLiquidGlass, false)，命中就早退；系统偏好读取在早退之后 | 无障碍动态变化、系统偏好和失败恢复需要完善；重建所有 effect 不是正确的参数更新策略 |
| views/appearance.rs:364–383 | native 已应用才使用 transparency/100；否则壁纸时底色 alpha=.92 | 100 表示不透明，不能反向解释成透明 |
| views/mod.rs:305–350 | 壁纸先以 Cover、opacity=.18 绘制；文件容器覆盖 panel token 不透明色 | 开原生玻璃不代表文件面板会变透明；不要为了看效果全局改 panel token |
| theme/mod.rs | WorkbenchTokens 与颜色覆盖是颜色唯一来源 | 材质 token 消费主题，不复制第二个颜色系统 |
| platform thumbnails.rs:160–270 | 壁纸经 20 MiB 下载限制、Quick Look 限 2048 边、PNG 与可选预模糊 | 只解码这里输出的受限 PNG，不直接解码用户原图，不重复请求网络 |
| app.rs:626–680 | set_setting 负责校验、失效、落盘；已有主题与壁纸广播 | 新字段接此链，不绕过设置存储、导入导出和多窗口同步 |
| ui_test/runner.rs | feature-gated 的真实原生事件 runner，有隔离 profile 要求 | 复用 runner，测试必须使用独立 AETHER_GPUI_DATA_DIR |

发现的问题分级：遮盖和 opacity 可能是有意设计，不当作“删掉背景色”的授权；偏好早退和失败残留是静态代码可指出的风险，但需要故障与偏好切换测试确认修复；已有 sibling 结构不符合“contentView 被包在玻璃中”的保证范围，却不能仅凭此认定完全不绘制玻璃。

## 6. 核实当前 GPUI，而不是照搬过时 demo

本机依赖源码前缀：/Users/macos/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/。

- gpui-kit-0.11.0/src/lib.rs:100–103 默认重导出 gpui-pre；gpui-fast 是单独 feature。
- gpui-pre-0.3.14/src/assets.rs:42–68：RenderImage 缓存 BGRA，new 创建新的 ImageId。
- gpui-pre-0.3.14/src/window.rs:5547：paint_image；5649：paint_surface；5671 起 drop_image 可移出 sprite atlas。
- gpui-pre-apple-0.3.14/src/metal_renderer.rs:1267–1271：surface 只允许 kCVPixelFormatType_420YpCbCr8BiPlanarFullRange，随后创建 R8 和 RG8 两个平面。
- 当前没有应用可用的通用 backdrop texture、register_fragment_shader 接口；canvas 只在 paint 中调用既有 paint API，不是任意 shader 插件。

因此：本轮选择 RenderImage 是确定存在的应用接口。NV12 不适合作为保留透明圆角和 RGB 色散的直接输出。单独 CAMetalLayer 不会自动解决 GPUI 层级、clip 或背景获取；renderer fork 则增加持续维护责任，不是首选施工路径。

## 7. Apple 原生 API 的准确范围

以本机 SDK 头文件为直接证据：

    /Library/Developer/CommandLineTools/SDKs/MacOSX27.0.sdk/System/Library/Frameworks/
      AppKit.framework/Versions/C/Headers/NSGlassEffectView.h

NSGlassEffectView 从 macOS 26.0 提供 style regular/clear、cornerRadius、tintColor、contentView。effectIsInteractive 标为 macOS 27.0，必须单独检查 selector / 版本；不能看到类存在就发送这个新 selector。

头文件明确只保证 contentView 被放进 glass，任意 subview 的 z-order 没有同样保证。本项目现有 sibling 路线应作为待原生验证的既有结构保留，不能在小任务中把 GPUI contentView 换成包装器：依赖源码还有直接取得 NSWindow.contentView、处理 native view、输入与 resize 的消费者。

官方在线核查入口为 Apple Developer Documentation 的 AppKit / NSGlassEffectView。本次 web 工具没有返回可引用正文，因此没有把网页结果当作证据；相关版本结论来自实际安装的 SDK。Windows capture 结论来自 rustyfiles 的实现，未在这台 Mac 上运行 Windows 渲染器。

## 8. 取舍与反证

| 方案 | 选择 | 关键理由 / 反证 |
| --- | --- | --- |
| 只改 alpha、加渐变和边框 | 拒绝作为完整实现 | 没有背景坐标位移；只能当过渡和故障实色 |
| NSGlassEffectView | 保留、修好状态 | 用系统能力展示原生材质；不能承诺可调的 Web 高度场 |
| 受控壁纸 + CPU + RenderImage | 推荐的全表面折射路线 | 所有输入可得、API 已核实、独立单测可运行、静止零重算；代价是动态图像更新受 CPU/上传预算限制 |
| GPU + NV12 paint_surface | 不采用 | 色度降采样、无透明通道、固定 surface shader；不能直接提交 RGBA |
| 自己叠 CAMetalLayer | 不采用通用组件路线 | 不属于 GPUI scene；clip、菜单、滚动和前景层级需要另一套同步 |
| 屏幕捕获 + 自定义桌面玻璃 | 独立未来范围 | 权限、其他窗口排除、移动与多屏同步、反馈循环都是完整子系统 |
| fork GPUI 离屏 renderer | 只有“任意 UI backdrop”成为必要目标才立项 | 否则为静态壁纸引入大维护面，不合比例 |

验收的关键不是“读过两个仓库”，而是：背景可获取、公式有单测、场景坐标一致、失效可控、性能不阻塞文件操作、真实原生页面可见且可读。施工的分步证据和停止条件见主方案。

## 9. 本次实际生成的算法验证图

![纯算法网格折射验证，不是产品截图](liquid-glass/optics-probe.png)

每行从左到右为：原图、range=0、range=0.6、range=1。上排使用高对比棋盘和斜线、identity grade；下排将壁纸按本项目原有的 0.18 强度合成浅底，使用初版 light grade、不透明度 20。所有列使用同一个原图坐标，dispersion=0.03。

280×160、radius=18 的测试 lens 中，中心位移分别为 0、0.732255、2.034043 逻辑 px。实际查看可见：range=0 只有边缘位移；range 增大后中心网格与斜线连续弯曲；下排的折射更克制。上排用于放大检查算法，不代表本项目实际配色或已完成的产品接线。PPM 的 straight-alpha 软件复合也不能替代 GPUI 的 alpha 探针。

复现命令（不依赖图像库；macOS 的 sips 只用于转 PNG）：

```sh
rustc --edition 2024 -O docs/research/liquid-glass/render_probe.rs -o /tmp/aether-glass-render-probe
/tmp/aether-glass-render-probe /tmp/aether-glass-optics-probe.ppm
sips -s format png /tmp/aether-glass-optics-probe.ppm --out /tmp/aether-glass-optics-probe.png
```

单个 44,800 像素 lens 的本次内核耗时约 3.4–4.6 ms，只有一次本机独立进程样本；没有包含受限 PNG 解码、背景 B、缓存、GPUI 上传、布局、系统合成与文件操作，不能当作 T10 的端到端通过证据。
