# Aether Explorer 液态玻璃施工方案

- Goal：在本项目已有 Material 3 文件工作台中，实现可见、可读、不会阻塞文件操作的液态玻璃；保留系统原生材质，同时提供可确定复刻的应用壁纸全表面折射。
- Architecture：一个窗口级材质决策入口，选择 Solid / Native / WallpaperLens；AppKit 仍归 WindowEffects，图像与异步生命周期归 VisualAssets 中的 GlassState，颜色仍归 theme；不捕获桌面，不 fork GPUI。
- Tech Stack：Rust 2024；gpui-kit =0.11.0，当前 Material 默认启用 gpui-fast 0.1.19；仓库 vendor 的 gpui-kit-material =0.3.0；image 0.25 的 PNG；macOS AppKit。
- Baseline / Authority Refs：`DESIGN.md`、`docs/STATUS.md`、`Cargo.lock`、`docs/aegis/BASELINE-GOVERNANCE.md`，以及[本次源码研究](../../research/2026-12-05-liquid-glass.md)。研究起点 HEAD=`f3848ef`，2026-12-05；实施 T00 的既有文档改动与隔离环境见[实施证据](../../evidence/liquid-glass.md)。
- Compatibility Boundary：默认保持关闭；原设置、文件动作、文字、字号、点击区、布局、颜色覆盖、原生预览、主题广播、输入法与快捷键都保持原合同。新增模式只影响启用玻璃后的指定导航表面。
- Verification：独立算法测试 → 设置与调度测试 → 当前 GPUI 接线探针 → feature-gated 原生事件测试 → 浅深主题与真实截图 → 性能与资源回收 → 文档与正常 feature 构建。
- Status：实施中。T00–T06 已通过，T07 正在执行；系统原生、完整视觉矩阵和端到端性能必须按各任务验收，不能从方案审阅推出产品已经通过。
- Review：三轮审核已闭环；[审核记录与实际验证](../../research/liquid-glass/review.md)保留每条发现、修订及施工期仍需取得的证据。
- ArchitectureReviewRequired：yes。TDD Route：逻辑 strict；纯视觉使用原生截图与像素对照。方案不授予发布、修改真实用户配置或替换正在运行应用的权限。

## 0. 给执行模型的首屏指令

按 T00 → T11 的顺序做，不跨过“通过条件”。每次只完成一个可验证切片，再继续下一项。不要先修改一堆背景透明度再补测试。

本方案的完整交付包含两条来源：

1. **系统原生**：已有 NSGlassEffectView 的可靠接入、准确状态、无障碍刷新和故障恢复。
2. **应用壁纸**：对应用自己拥有的壁纸与底布做真实坐标位移、全表面折射、微弱色散、高光和受控 tint。文字、图标和文件行在上面正常绘制。

两条来源互斥。选择“应用壁纸”且无可用壁纸时显示实色和“请选择壁纸”，不悄悄换成桌面采样。系统原生不可用时显示实色和原因，不谎称已经实现可调折射。

当前主线不让玻璃折射任意 GPUI 组件，也不读取其他应用窗口。这是源码核实后建议采用的方案范围；如果验收目标必须是 rustyfiles 的实时桌面捕获，先执行第 12 节的独立立项条件，不能把“壁纸折射”冒充成它。

必须先读的文件只有这组：

```text
Cargo.toml
Cargo.lock
DESIGN.md
crates/aether-core/src/settings.rs
crates/aether-gpui/src/app.rs                       # 设置入口、广播、job、窗口初始化
crates/aether-gpui/src/views/appearance.rs           # VisualAssets、壁纸、native effects
crates/aether-gpui/src/views/mod.rs                  # 根层级、壁纸与不透明文件面板
crates/aether-gpui/src/views/settings/numeric.rs     # 所有数字 slider 的注册 owner
crates/aether-gpui/src/theme/mod.rs                  # 颜色唯一 owner
crates/aether-platform-macos/src/appearance.rs       # AppKit owner、系统偏好
crates/aether-platform-macos/src/thumbnails.rs       # 受限壁纸服务
crates/aether-gpui/src/ui_test.rs
crates/aether-gpui/src/ui_test/runner.rs
docs/research/liquid-glass/optics_reference.rs
```

不要修改 `~/.cargo/registry`；本方案所列依赖源码只用于查证。不要改用另一个版本的 GPUI 示例绕过类型错误。

## 1. 固定范围、视觉目标与非目标

<spec-entry category="arch" keywords="liquid-glass,backdrop,material,gpui,compatibility" date="2026-12-05" source="user-request-2026-12-05;docs/research/2026-12-05-liquid-glass.md;crates/aether-gpui/src/views/mod.rs">

### 1.1 必须达到的视觉结果

- 壁纸的网格、斜线或明暗边界在玻璃内部真实改变位置，中心区域也有位移；不能只给边缘加一圈渐变。
- 折射范围=0：保留边缘 bevel，中心无体位移；范围=100：中心及大部分内部有连续体位移；关闭玻璃：恢复原 Material 绘制。
- 本项目正文、路径、数字、图标、checkbox 和输入光标不被扭曲，不被放入折射源。
- 浅深模式沿用当前主题与显式颜色覆盖；自定义颜色不被自动换掉。
- 侧栏和工具栏的尺寸、间距、圆角、焦点顺序与动作不变。文件阅读面仍使用原来的不透明 panel；不对每个文件行生成一张 lens。
- 滚动、resize、标签转移、弹层打开时，折射图像与真实控件不能错位。拿不到新图就显示同帧 Material 底。
- 减少透明度或增强对比度开启后使用实色；减少动态效果关闭材质的装饰动画，几何与输入仍即时响应。

### 1.2 首批消费位置

| slot | 实际位置 | 处理 |
| --- | --- | --- |
| Sidebar | `views/chrome/sidebar.rs` 中侧栏外层 | 一个背景 surface；内部行、选区、拖放和滚动保持原生 GPUI |
| Toolbar | `views/chrome/toolbar.rs` 的导航工具栏外层 | 一个背景 surface；路径输入等控件原样 |
| ActiveTab | `views/tabs/strip.rs` 的当前标签背景 | 只对一个活动标签成像，使用 selected_bg tint；保持标签文本与按钮前景 |

设置页使用上述模式的实际参数说明；不新增常驻动画展示卡。文件面板、设置正文、右键菜单、对话框、Quick Look、AVKit/PDFKit 原生视图本轮保持原样。native 来源只在原窗口级材质显示的范围生效，不声称每个控件都是独立原生 glass。

### 1.3 不扩展的功能

不升级整套 GPUI，不切换 gpui-fast，不重写主题，不改变用户壁纸，不默认弹出屏幕录制权限，不加每帧 CPU 屏幕截图，不对任意滚动内容或视频做背景捕获，不增加无休止的水波动效。

</spec-entry>

## 2. 主线选择：先证明输入，再谈 shader

### 2.1 为什么采用现有 DynamicTexture

T00 实施核实修正了研究期的后端判断：当前 Material 已启用 GPUI Fast 0.1.19。它通过现有 `gpui_kit` facade 公开 `DynamicTexture`，应用可在 UI 线程创建独立 BGRA 纹理、在 canvas 绘制并显式回收。应用拥有受限 PNG，后台只做解码与重采样。不增加直接 fast crate 依赖。

原 `RenderImage + drop_image + 两次 repaint` 路线不能证明 atlas tile 重用时 GPU 已读完；MetalAtlas 的 contains 也未覆盖 trait 的默认 false。两次 repaint 仅隔离 CPU scene，不能充当 GPU fence。因此第 6.4 节和 T02 改用现成动态纹理；原像素、故障、整组提交和回收验收保持。实核依据见[实施证据](../../evidence/liquid-glass.md)。

当前 `paint_surface` 只接受 NV12，不是透明 RGBA 图像接口。单独加 CAMetalLayer 也不会取得 GPUI 已绘制的像素，还会增加 clip、菜单和层级同步。为静态壁纸 fork renderer 的维护成本超过收益。

CPU 路线适合**输入不变时零重算、少量表面、按需更新**。如果 T10 的真实预算不通过，本切片保持实色，不用“将来 GPU 优化”当作本轮通过。只有背景采样部分将来可以替换实现，不能提前创建空 Metal 后端。

### 2.2 First-principles / Decision Hygiene Review

| 问题 | 决定 |
| --- | --- |
| 不可削减的结果 | 背景坐标真的位移；文件工作台仍清晰、可操作 |
| 不可违反的约束 | 没有可用背景输入就不能折射；UI render 不做像素计算；不改变文件操作语义 |
| 删除的假设 | “Kit 的 canvas 可跑任意 shader”“NSGlassEffectView 已挂上就必然可见”“NV12 surface 等于 RGBA 输出” |
| 新 owner | `GlassState` 只拥有窗口的材质、几何、任务和图像；不拥有 Store、Pane 或主题 |
| 保留 owner | `WindowEffects` 拥有全部 AppKit 对象；`ThumbnailService` 拥有原图获取和限额；`theme` 拥有颜色 |
| 旧路径处置 | 关闭时原 Material 保留为用户选择；请求失败时同一路径回填。它不是待删除的临时兼容层 |
| 需要退场的旧状态 | 用准确的 material decision 替代分散的 native bool 裁决；不让两个布尔各自决定透明窗口 |
| 反证场景 | 无壁纸、OS 不支持、减少透明度、100% 不透明度、过期几何、关闭窗口、连续换壁纸、多窗口 |
| 结论 | 按以下有限任务施工；运行时能力由 T02 和 T08 门槛证明 |

Plan Pressure Test：owner 单一；原生与壁纸显式互斥；本轮不引入权限或 renderer fork；每个能力都有直接测试与失败回填。没有以测试未执行来宣称产品可交付。

Plan-Time Complexity Check：`app.rs` 已 1338 行、`settings.rs` 约 897 行；只插入设置失效与初始化调用。新逻辑放 `views/glass/` 与 `theme/glass.rs`。不要把算法塞进 app.rs，也不为三块表面建立跨应用材质服务。

## 3. 文件施工地图

下表“新建”是未来实施文件；这些路径目前不存在并非链接丢失。算法附件已经存在，可以复用其中完整代码。

| 文件 | 操作 | 唯一职责 |
| --- | --- | --- |
| `crates/aether-core/src/settings.rs` | 小范围修改 | 字段、默认值、枚举和数值校验、旧配置导入 |
| `crates/aether-gpui/Cargo.toml` | 修改 | 增加直接 image 0.25/PNG 依赖 |
| `crates/aether-gpui/src/theme/glass.rs` | 新建 | 根据 WorkbenchTokens 推导材质参数，不持有任务或图像 |
| `crates/aether-gpui/src/theme/mod.rs` | 修改 | 声明子模块；颜色解析规则不改 |
| `crates/aether-gpui/src/views/glass/mod.rs` | 新建 | GlassState、请求、提交、决策与资源释放入口 |
| `crates/aether-gpui/src/views/glass/pipeline.rs` | 新建（T05 owner 拆分） | Send 请求、后台流水线、共享 deadline 与 CPU 资源快照 |
| `crates/aether-gpui/src/views/glass/memory.rs` | 新建（T05 owner 拆分） | checked 内存准入、RAII reservation 与阶段额度移交 |
| `crates/aether-gpui/src/views/glass/optics.rs` | 新建 | 纯几何、采样、调色；不依赖 GPUI/AppKit |
| `crates/aether-gpui/src/views/glass/backdrop.rs` | 新建 | 受限 PNG 解码、Cover、底布复合；无网络 |
| `crates/aether-gpui/src/views/glass/scheduler.rs` | 新建 | latest-only、generation、关闭、有限重试的纯状态机 |
| `crates/aether-gpui/src/views/glass/surface.rs` | 新建 | 布局探针和装饰层；事件仍由原控件接收 |
| `crates/aether-gpui/src/views/appearance.rs` | 修改 | VisualAssets 加 GlassState；壁纸加载交付与原生状态桥接 |
| `crates/aether-gpui/src/views/mod.rs` | 修改 | 声明 glass 模块，排除重复底图/重复 tint，回收已不引用图像 |
| `crates/aether-gpui/src/views/chrome/sidebar.rs` | 修改 | 消费 Sidebar surface，不改里面的文件与导航逻辑 |
| `crates/aether-gpui/src/views/chrome/toolbar.rs` | 修改 | 消费 Toolbar surface |
| `crates/aether-gpui/src/views/tabs/strip.rs` | 修改 | 消费 ActiveTab surface |
| `crates/aether-gpui/src/views/settings/appearance.rs` | 修改 | 复用现有开关、slider 与选项控件，展示来源与真实状态 |
| `crates/aether-gpui/src/views/settings/numeric.rs` | 修改 | 为 liquidGlassRange 注册 NumericSetting 与 slider 格式；漏注册会 unreachable! |
| `crates/aether-gpui/src/app.rs` | 小范围修改 | 新字段失效、多窗口重载、关闭时取消；不放新状态机 |
| `crates/aether-platform-macos/src/appearance.rs` | 修改 | 原生能力、偏好通知、effect 生命周期与原窗口状态恢复 |
| `crates/aether-gpui/src/ui_test/runner/liquid_glass.rs` | 新建 | 原生事件、像素与状态验收场景 |
| `crates/aether-gpui/src/ui_test/runner.rs` | 修改 | 注册 liquid-glass 场景 |
| `crates/aether-gpui/src/ui_test.rs` | 修改 | 将需要 AppKit 的新场景归入原生执行路径 |
| `crates/aether-gpui/src/i18n/en.tsv` | 修改 | 补来源、范围、失败原因、不可用原因文案 |
| `docs/evidence/liquid-glass.md`、`docs/evidence/manifest.json` | 实施后修改 | 保存真正的原生截图和测量结果，按已有证据清单登记 |

不预先修改数据库 schema、AI plan 的字段白名单、`vendor/gpui-kit-material` 或平台 native preview owner。若新增设置进入导入导出，沿既有 Settings 管道完成，不做第二份 JSON。

## 4. 数据合同：执行时按这个实现

### 4.1 设置字段与兼容

| 字段 | 类型、默认值 | 定义 |
| --- | --- | --- |
| `enableLiquidGlass` | 已有 bool，false | 总开关，不迁移默认值 |
| `liquidGlassSource` | 新 string，`native` | 只能为 `native` 或 `wallpaper`；旧配置缺字段按 native |
| `liquidGlassRange` | 新整数，60 | 0–100，除以 100 得 body_range；0 只保留 bevel，关闭请用总开关 |
| `transparency` | 已有整数，100 | 表面**不透明度**，100 为实色，0 为低浓度清玻璃；不要反向解释 |
| `wallpaperUrl`、`wallpaperBlur` | 原样 | 获取、保留、预模糊和引用仍归已有服务 |

新增字段必须同时进入 FIELDS、默认值、枚举校验/RANGES、旧配置导入、导出重载及测试。numeric 字段沿现有规则只接受有限整数。`liquidGlassSource` 缺字段时 `Settings::string` 只返回空串，因此不能仅在 validate 枚举中加一项，必须在归一化入口或读取 accessor 提供缺省。

建议新增一个无持久状态的 accessor，并让校验和 UI 共用：

```rust
pub fn liquid_glass_source(&self) -> &str {
    self.values.get("liquidGlassSource")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("native")
}
pub fn liquid_glass_range(&self) -> u32 {
    self.values.get("liquidGlassRange")
        .and_then(serde_json::Value::as_f64)
        .filter(|v| v.is_finite() && v.fract() == 0.0 && (0.0..=100.0).contains(v))
        .map(|v| v as u32)
        .unwrap_or(60)
}
```

Accessor 的 fallback 只服务缺字段兼容；新写入仍必须 validate 拒绝错误类型、越界及不认识的 source，不以 getter 掩盖错误配置。现有整数校验允许 JSON 的 100 与 100.0，legacy 归一化还会产生 float；getter 必须同样读到 100，不能用 as_u64 让 100.0 静默变回 60。新增 0、0.0、60.0、100.0 的等价测试。导入旧配置由现有 default+merge 路径补字段。旧二进制可能拒绝新字段，回退使用升级前导出的配置；不宣称没有 DB schema 迁移就自动可以用旧二进制读新配置。

AI 设置白名单保持不变：本轮不顺便让模型写新增字段。通用设置导入导出和人工 UI 支持新增字段即可。

### 4.2 唯一材质决策

新增普通 Rust enum，不把 OS 对象放入其中：

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GlassBackend { Solid, Native, WallpaperLens }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GlassReason {
    Disabled, ReduceTransparency, IncreaseContrast, NativeUnsupported,
    NativeFailed, MissingWallpaper, Loading, ImageFailed, OverBudget,
}
```

按这个优先级决定：

1. 总开关 false → Solid/Disabled，撤下原生层、撤下 lens、取消待执行任务。
2. Reduce Transparency 或 Increase Contrast → Solid，对应原因；保持用户总开关和来源不变。
3. source=native：类不可用 → Solid/NativeUnsupported；attach 成功 → Native；失败 → Solid/NativeFailed。
4. source=wallpaper：**先撤 native 并恢复窗口不透明**；没有壁纸 → Solid/MissingWallpaper；CPU 准备和 GPU 整组上传中 → Solid/Loading；匹配的 cohort 真实绘制成功并回报后 → WallpaperLens；失败或超预算 → Solid/对应原因。创建 texture 成功不足以切换 effective。
5. Reduce Motion 不更改 backend，只关闭装饰过渡；禁止把正常布局更新一起停掉。

参数不变不是忽略系统偏好变化的理由。decision key 必须包含：总开关、source、主题 generation、reduce_transparency、increase_contrast、native capability、wallpaper revision、range、不透明度；DPI/viewport/slot 几何属于图像键。

屏上状态分 requested、effective、reason。Loading 不能显示“折射已生效”；Native 的 applied 只说明 view attach，真正视觉结果还要 OS 合成截图验收。Wallpaper 另有 Prepared（CPU 完成）、PaintReady（当帧预检通过）、Visible（真实 paint 回报）内部阶段，只有 Visible 对外报告已生效。

### 4.3 坐标与图像合同

| 数据 | 单位 / 约定 |
| --- | --- |
| slot rect / viewport | 窗口内容区左上角起算，x 右、y 下，逻辑 px，不是屏幕坐标 |
| native frame | AppKit 坐标；只在平台边界转换，不能混入 lens 算法 |
| backing_scale | 显示器的物理缩放，可能变化，不假设恒为 2 |
| raster_scale | 实际成像分辨率，0.5–2；可低于 backing_scale，布局仍使用逻辑尺寸 |
| 输出尺寸 | ceil(logical_width × raster_scale) × ceil(logical_height × raster_scale) |
| pixel center | `(px+0.5)/raster_scale`，再加 slot origin |
| 内部颜色 | sRGB 编码 0–1，RGBA8；与参考艺术模型一致 |
| 输入 alpha | 透明 PNG 先与当前底布复合成不透明背景；双线性采样不混入透明黑 |
| DynamicTexture bytes | BGRA8 straight alpha；只在最后交换 R/B 一次，alpha 不交换 |
| 可见图像 bounds | paint_dynamic_texture 的 bounds 使用原逻辑 slot rect；完整纹理映射到该 rect，raster 尺寸不参与布局 |
| alpha 边缘 | 参考算法输出 straight alpha；T02 必须核对 GPUI 当前上传/混合实际结果，必要时只在 adapter 转换一次 |

Cover 公式必须同 root 壁纸一致：

```text
k = max(viewportW/sourceW, viewportH/sourceH)
cropX = (sourceW*k - viewportW)/2
cropY = (sourceH*k - viewportH)/2
sourceX = (windowLogicalX + cropX)/k
sourceY = (windowLogicalY + cropY)/k
sampleIndexX = sourceX - 0.5
sampleIndexY = sourceY - 0.5
```

移动窗口在屏幕上的位置不改变 wallpaper 坐标；窗口 resize、DPI 或 slot 位置变动才失效。不要额外乘 OS 屏幕 scale，再在 Cover 里乘一次。

DynamicTexture 不记录本方案的 raster_scale。canvas 显式使用逻辑 bounds，不能用纹理物理尺寸驱动布局。生产使用第 6.4 节的整组 canvas 绘制。

## 5. 光学、背景和可读性

### 5.1 可复制的核心算法

[optics_reference.rs](../../research/liquid-glass/optics_reference.rs) 是完整 std-only Rust，不是省略号示意代码。执行命令：

```sh
rustc --edition 2024 --test docs/research/liquid-glass/optics_reference.rs -o /tmp/aether-glass-optics-tests
/tmp/aether-glass-optics-tests
```

把 Vec2、Optics、body_gradient、rounded_sdf、Cover、Image、Grade、render、contrast、rgba_to_bgra 及相关测试复制到 `views/glass/optics.rs`。把 LatestOnly 放 `scheduler.rs`；不复制独立探针入口。随后按项目样式 rustfmt。

算法步骤固定：

1. 计算真实圆角矩形距离，外正内负；超出轮廓不做折射。
2. rim=min(44,0.14×短边)，再限制到至少 4、至多半短边，避免小 pill 没有内部。
3. 方向用半径 max(radius,rim) 的平滑轮廓；距离仍用真实 radius，避免圆角斜缝。
4. body 使用参考偏轴穹顶的解析梯度和 25×25 标定；加真实圆角距离 gate，修正文档声称的圆角归零错误。
5. bodyRangeMask=t×[1−(1−t)×smoothstep(depth/maxDepth)]；t=0 的含义见第 1 节。
6. 总位移限制到 1.1×rim；RGB 乘 1+s、1、1−s，s 默认 0.03，测试最大 0.15。
7. 从背景采样，之后按 saturation → brightness → tint → rim light 的顺序合成。
8. 编码圆角 AA coverage；正文、图标、输入和选区框由原 GPUI 组件覆盖在上面。

不要直接复制 Web 的 8-bit RG 位移图：GPUI 的软件路线直接使用 float 位移，减少量化、base64 和 image decode 成本。采样 clamp 到有效源像素，不用 unchecked 下标。

### 5.2 背景必须是同一张图

Wallpaper 模式进入时，把既有 ThumbnailService 的受限缓存 PNG 路径、source revision 和 BackdropSpec 交给调度器。只有获得 running 准入后才读取/解码；相同 source key 的已解码 Arc 可以复用。禁止重新下载、重新解码原始大图，禁止在 UI render 中 image::open。pending 不预先解码或构造 B。

本轮 wallpaper 模式的 root 背景定义为一个明确的受控层 B：当前主题底布（含 enableGradient 的同一公式）上，以原有 0.18 强度绘制壁纸。透明 PNG 按自身 alpha 再乘 0.18。B 的 alpha 为 1，不依赖桌面；lens 始终采样 B，而不是采样已经 tint 过的玻璃或带文字的屏幕图像。

为避免 root 的 GPUI gradient 与软件采样出现细微坐标差，**启用 wallpaper 模式时，root 和 lenses 都消费同一份 B**。关闭或 Native 模式仍沿旧路径。B 的生成和 root 上传也在同一代完成，不允许 root 用新壁纸、lens 用旧壁纸。生成 viewport B 前检查像素预算；也可按 Cover 直接从受限原图采样同一个纯函数，但 root 必须使用该纯函数的结果，不能独立调参。

wallpaperBlur 是既有服务对受限 PNG 的预处理，保持原单位；本轮不再加第二遍 blur，也不把物理 scale 乘进 wallpaperBlur。未来增加不同 frost 时，必须定义原图重用和独立预模糊级，不能在已经模糊的缓存上叠加同名强度。

### 5.3 材质初值与不透明度

只在 `theme/glass.rs` 定义初值。以下是待 T09 美术验收的起点，不是参考项目或系统保证值：

| 参数 | light | dark | 备注 |
| --- | --- | --- | --- |
| saturation | 1.10 | 1.05 | 比 Web demo 克制，保留 Material 配色 |
| brightness | 1.02 | 0.92 | 用户颜色覆盖继续优先 |
| tint | 当前 app/panel theme token | 当前 app/panel theme token | ActiveTab 用 selected_bg |
| 最低 tint alpha | 0.08 | 0.12 | 由 opacity slider 增加，不做纯透明文字背景 |
| rim_light | 0.18 | 0.12 | 只影响图像边缘；不加第二圈强边框 |
| dispersion | 0.03 | 0.03 | 不增加用户滑块，调试 fixture 可用 0.15 |
| body_range | range/100 | range/100 | source=native 时禁用此 slider，说明由系统控制 |

基础 alpha=`alpha_min + (1-alpha_min)*(transparency/100)`；100 得到完全不透明 tint，0 得到最低浓度。保留“100 表示不透明”的合同，不能为让截图好看偷偷把保存值从 100 改为 30。启用但值为 100 时说明“当前表面不透明度为 100%，降低后可见折射”；测试 fixture 显式设为 20，不能借它篡改产品默认。

### 5.4 可读性要检查最终图像

沿用 theme.tokens().text / secondary / selected_fg；本轮不让文件工作台的文字在深浅间自动跳色。Web 的 5×3 指标只用于估计初始 density，不能作为 AA 证明。

生产实现按 surface 实际文本前景检查其承载区域内的最终背景像素：使用 `contrast` 的 sRGB 线性化公式，记录 primary/secondary 的最小值；ActiveTab 检查 selected_fg，以及关闭按钮实际使用的 Material 前景色。检查圆角 coverage 与正式底色复合后的背景，不把透明 RGB 当成最终色。若小于 4.5，在 alpha_base 到 1 之间取最多 8 个递增候选，每个候选逐像素扫描前景承载域内的最终背景，找到同时满足前景集合的首个值才使用。不要假定多个前景/任意用户颜色的对比度随 alpha 单调，也不要只测 15 个点。仍失败或扫描超 deadline，则使用原 Material 不透明底并报告可读性回退；如果用户显式覆盖的文本与原 Material 底本来就冲突，保持覆盖并在设置提示，不声称强制达标。

<spec-entry category="debug" keywords="liquid-glass,readability,foreground-domain" date="2026-12-05" source="/tmp/aether-liquid-glass-proof/t06-contrast-domain-product.log;crates/aether-gpui/src/views/tabs/strip.rs">

T06 的真实 release 证明，扫描整个包围矩形会把没有文字的圆角外 B 当成文字底；仅排除 coverage=0 也不足以修复。ActiveTab 的 coverage=0.15091096 外缘像素 contrast 为 3.938016，而同一 alpha=1 候选的全覆盖像素最小值为 4.597755，默认主题前景没有冲突。实际图标、标题和关闭按钮各有独立布局与颜色，不能用 selected_fg 检查无该前景的整个边缘。

因此 ActiveTab 用透明 Element wrapper 委托原元素的 layout/prepaint/paint，在唯一 GlassUi 寄存器记录实际 bounds∩content_mask；不插入布局容器、不改变 ID、焦点或事件。每个前景域向外扩一个实际纹理 texel，覆盖 bilinear 采样支持，再与同一 field 的非零 coverage 相交逐像素检查；遇到 partial AA 仍必须检查，不能按 coverage 阈值任意跳过。缺失/非法域不得以空 minima 伪装通过，完全裁出视口须与未登记明确区分。域与稳定 tab_id 进入同一几何键；另存每个 slot 和 foreground 最终交集的 raw 空/非空位，避免 0 与 0.1 px 被数值量化合并。同状态的小抖动仍去抖。旧 Foregrounds 全域入口、Sidebar/Toolbar 保守扫描合同保留。最终 103 项 glass、223 项 lib、完整产品和五类既有回归通过；T06 两阶段审查闭环，提交 47443e5。

</spec-entry>

原生来源无法读取系统合成后的真实背景；采用原 Material 阅读面、足够强的 chrome scrim 和实际浅深截图验收，不能复用软件 lens 的对比度测量声称验证原生 desktop。高对比度系统偏好直接实色。

## 6. 调度、几何和内存：必须先于 UI 扩散

### 6.1 每窗一个 LatestOnly

`scheduler.rs` 使用附件 LatestOnly 的 permit 接口，把裸 u64 ID 包成递增 request generation。每窗只有一条流水线，从解码开始就受同一个 running 管理：

```text
GlassRequest {
  generation, wallpaper_revision, theme_revision,
  viewport_logical_size, raster_scale,
  source: bounded PNG path + source revision,
  backdrop_spec: theme base/gradient + Cover + wallpaper opacity,
  cancel: Arc<AtomicU64>,  // 当前代；或同等可跨线程读取的取消 token
  surfaces: [slot, logical_rect, radius, params, expected_key]
}
Running pipeline {
  decode/reuse DecodedWallpaper -> build/reuse opaque viewport B
  -> build/reuse fields -> sample/grade/contrast -> BGRA
}
GlassOutput {
  同一 generation 和 backdrop key,
  backdrop: Arc<OpaqueBackdrop>,  // 这里明确就是 viewport B
  root image + 各 slot 图像或该 slot 的明确回退原因,
  cpu_bytes, pixel_count, build_ms, sample_ms
}
```

DecodedWallpaper 是受限 PNG 解码后的原图；OpaqueBackdrop 是窗口 viewport 对应的不透明 B，不得混用。pending 只保留轻量路径/spec/最多 3 个 slot 几何，不能持有新解码图、B、field 或整幅结果。任务开始后用同一 deadline 覆盖以上全部阶段。

窗口最多 1 个真实 running + 1 个轻量 pending。生产统一从 dispatch 进入：

1. 新请求一律调用 request_with_permit(id, false)，只替换一个轻量 pending，然后尝试 dispatch。取消标记写共享 Atomic generation，新 worker 周期读取，不只是比较自己 snapshot 里的常数。入队本身不得 reserve 内存。
2. dispatch 先进行无副作用检查：running=None、pending 存在、窗口可见、未关闭、需要 wallpaper、没有 Prepared、retired 已清；不满足就直接返回，不能预留资源。满足后只为该 pending 的 ID/完整键 try_reserve，拿到 RAII ticket 才调用 start_pending(true)。返回 ID 必须与预留时相同，否则立即归还 ticket；所有操作由 UI owner 串行完成。拿到 ID 和 ticket 才 spawn。
3. 真实 worker 返回后，成功、失败、过期、取消都先调用 complete_with_permit(id, false) 释放 running；此处**不能**调用默认 complete 自动启动 pending。
4. 若 current 不匹配则丢 CPU 结果；匹配成功则放 Prepared；匹配失败则记录 Material 原因。再统一调用 dispatch，不能直接 start_pending 绕过准入。scratch ticket 随阶段释放，仍由输出/图片持有的容量 ticket 随资源转移，不能 worker 返回就把仍驻留的内存从账本扣掉。
5. Prepared 等待真实 paint 门槛；被新请求淘汰时，**从未尝试 preflight/paint** 的可直接释放；一旦尝试过，整组 Arc 必须进第 6.4 节退休，即使从未 Visible。产生 retired 就先等清完再 dispatch。关闭后的弱回调只释放数据，不做 AppKit 调用。

这样 current+running 与 current+retired 是互斥持有阶段，不会一边等待图像退休一边连续生成大图。附件的 request/complete 是默认 permit=true 的演示便捷入口，生产不得用它们绕过窗口准入。

准入失败时按预算降 scale 后最多重新估算一次，仍失败则记录当前键 OverBudget 并清掉该 pending，不在每次 notify 反复预留。source/settings/几何变化或用户明确重试可产生新键。minimum tests：running 中 1000 次 request 不增加 ticket 数/bytes；无 pending 的 dispatch 不 reserve；try_reserve 失败和 start ID 不符时 ticket 全部归还；输出驻留期间不能提前归还其容量。

`Explorer::job` 可以作为已有任务桥，但不能每次几何变化直接调用 job 而绕过 latest-only。弱回调、generation 与取消行为参照 appearance.rs 的 wallpaper_generation 和目录快照的有界提交方式。

### 6.2 失效表

| 事件 | 做什么 | 不做什么 |
| --- | --- | --- |
| 普通文件滚动 | 保持静态 sidebar/toolbar 图像；若活动 tab rect 未变也保持 | 不为每个文件行重算 |
| slot 移动或 resize | 标记该 slot 当前图像不可用，显示同帧 Material 底；合并最新 snapshot | 不在新位置展示旧几何图像 |
| 选择另一标签 | 更新 ActiveTab slot 的稳定 tab_id 与几何 | 不改变 sidebar 的选择模型 |
| 壁纸/blur 改变 | source generation++，取消旧 pending；首帧前保持原实色；root/lens 成对提交 | 不短暂展示新旧两套坐标 |
| theme/颜色/gradient 改变 | theme revision++；统一重建 B 与材质 | 不复用旧主题图像直到动画结束 |
| range/opacity 改变 | 仅材质请求失效；合并 slider 事件；静止后提交最终值 | 不新建 native effect，不落盘每个后台帧 |
| DPI/viewport 改变 | 图像尺寸与 Cover key 失效 | 不把 DPI 当恒定 2 |
| source 切换 / 关闭 | generation++，停止 pending，撤下另一后端并恢复清晰实色 | 不叠加两种材质 |
| 最小化/窗口不可见 | 不启动新采样；保留最后图像或释放，恢复时重新校验键 | 不用固定定时器持续请求帧 |
| 窗口销毁 | 标记 closed，清 pending、observer、任务和图片；旧回调不提交 | 不影响正在后台运行的文件传输 |

改变几何可以通过一个无交互 canvas/Element 在 prepaint 得到 Bounds。只记录到共享的轻量几何寄存器；若量化键真的变化，再 defer 一次窗口更新，由 Explorer 发请求。禁止 prepaint/paint 中文件 IO、解码、逐像素循环或同步更新正在借用的 Explorer。

生命周期接真实 API：窗口创建时用 cx.observe_window_visibility(window, …) 保存 subscription；window.is_visible() 包含最小化、完全遮挡与休眠显示器。不可见时更新共享取消代、不启动新 worker，但必须等已有 worker 真正退出才归还 running。恢复后比较当前键再请求；cx.observe_window_display 负责跨屏 scale 失效，cx.on_release 负责关闭。subscription 与 GlassState 同生命周期，不用 is_active 代替可见性，失焦但仍可见不应永久停更。

量化：先把 origin/size 量化到 `1/raster_scale` 的网格，再构造整数键；不对浮点原始 bits 直接做永久缓存。slot 缺席一帧后撤除，不能留下已关闭标签的 lens。后台请求还必须包含 viewport clip，完全不在窗口内的 slot 不生成图像。

### 6.3 缓存和预算

- 三个 slot 各保留当前几何一份；位置变化只重采样，不重建 dx/dy/coverage 几何；尺寸、radius、range 或 raster_scale 变了才建新 field。
- 初版先移植参考 render 验证正确，再把其中 offset/coverage/light 循环提为 build_field；render_from_field 只做采样、grade、编码。f32 field 对比 f64 参考，每通道误差不超过 1 个 byte 值后才切换；不同时要求逐字节全等。
- CPU field 使用 f32 dx/dy/coverage/light，16 bytes/sample；引用通过 Arc，不复制旧 field 进每个请求。不要保留“最近 100 个尺寸”的缓存。
- 起始上限：输出三 slot 合计 1,000,000 个 sample；单个 slot 小于 1,000,000；B 最大 2,000,000 像素；单个 PNG 最大沿用 2048 边；像素缓冲所有乘法 checked_mul。
- raster_scale 起点 min(backing_scale,1.0)；按总面积降低，使 sum(ceil(w*s)×ceil(h*s)) 不超过上限；低于 0.5 仍不够则该次过大 slot 使用实色，不分配超限大图。T06 稳定输入实测原 2× 起点曾在 251 ms 触发 250 ms deadline，故在唯一 RasterPlan 降低起点，为三个 slot 留出预算；实际 backing_scale、逻辑 bounds、光学参数均不变。该调整已经过代表 viewport 的 RED/GREEN，真实性能仍须 T10 验收。
- B 与 slot 共用窗口逻辑映射，B 的 raster scale 可与 slot 不同；采样时显式换单位。不能为了让 B 满窗而按 5K 物理尺寸无上限创建。
- 自有 CPU 分配准入上限 128 MiB/窗：分配前 checked reservation，按 unique Arc 只计一次、Vec 按 capacity 计，不等 T10 才查总量。包含受限 PNG 解码、B、field、图像、压缩读取缓冲和 decoder scratch。进程工作集还包含 allocator/驱动开销，必须在 T10 实测；GPU/atlas 增量目标≤64 MiB/窗。两者都是实施门槛，不是已测结果。
- 不用固定 60 Hz 动画。稳定输入下 10 秒内采样 job 数增量必须为 0；resize/slider 合并事件，最长只排最新一项。

内存 ledger 至少列下表；B 的 RGBA 与 root 的 BGRA 是不同缓冲，不能误当同一 Arc 扣重：

| 角色 | 允许持有 | 分配前如何计数 |
| --- | --- | --- |
| decoded wallpaper | 当前 source 最多 1 份、running 新 source 最多 1 份 | 每份 width×height×4；无用旧 source 及时释放，pending 为 0 |
| B | current 与 running 各最多 1 份 | 每份≤2,000,000×4 bytes；source/theme/viewport 键相同则复用 Arc |
| f32 fields | current 与正在建的各最多 1 组 | 每组≤1,000,000×16 bytes；不可积累历史尺寸 |
| root+slot BGRA CPU bytes | current+running 或 current+retired，共最多 2 组 | 每组≤(2,000,000+1,000,000)×4 bytes；Prepared 替代 running 结果，不复制 |
| PNG/decoder/临时输出 | 一个 running 的阶段性预留 | 优先 BufReader 流式读取；image::Limits 限尺寸/max_alloc；scratch 与转换用的双缓冲都占 reservation |
| pending | 1 个轻量 snapshot | 不保留 decoded/B/field/完整输出；路径字符串等小对象也计入固定 overhead |

前四项在全部 cap 同时取最大时约 100.67 MiB（两个 decoded 共 32 MiB、B 15.26 MiB、field 30.52 MiB、两组输出 22.89 MiB）；这**不**意味着剩余预算总能容纳 decoder。对照真实阶段先 reserve scratch/读取/结果容量，超 128 MiB 则先降 B/slot scale、释放不再使用的缓存或实色，本次不先分配再检查。image::Limits 不是进程内存硬隔离，T10 必须测实际 RSS/工作集和 atlas staging 峰值。

最低测试：在预算恰好足够/少 1 byte/checked_mul overflow、换 3 张不同 2048² 图、retired 未清又来 1000 个请求、decode 返回 Err 的情况下，账本无负数、无重复归还，最大只有 1 个 worker；最后所有 reservation 归零。

### 6.4 DynamicTexture 整组上传与回收（T00 实核修订）

在 aether-gpui Cargo.toml 加与平台 crate 相同约束的依赖：

```toml
image = { version = "0.25", default-features = false, features = ["png"] }
```

后台在交付前调用 rgba_to_bgra 一次。surface.rs 只接收已经转换好的 BGRA8 straight alpha；禁止在 UI 上逐像素交换、预乘或克隆整幅缓冲。创建纹理是必要的 UI/backend 上传工作，T10 必须测其成本。

T06 的真实 1× raster 放大验证发现，产品 lens 的透明圆角 texel 经线性采样会在底部留下细暗点。生产 pipeline 因此在同一输出缓冲内，按真实逻辑像素中心将光学 coverage 就地合成到同代同源 B，产品上传 alpha 固定 255，再执行最终对比度扫描与 BGRA 交换；不增加整幅分配。原始 optics RGBA 与通用 surface straight-alpha 合同保持，T02 透明校准继续有效。产品截图已复验圆角暗点消失；不能在 UI 再重复套同轮廓 AA。

```rust
use gpui_kit::DynamicTexture;

struct TextureGroup(Vec<DynamicTexture>);
impl Drop for TextureGroup {
    fn drop(&mut self) {
        for texture in &self.0 {
            (*texture).remove();
        }
    }
}
```

每个 frame 先检查非零尺寸、checked width×height×4、stride 与长度。`window.create_dynamic_texture(size, bytes, row_bytes)` 接受完整 BGRA；全部成员成功才把候选整组放入 Prepared。第 k 个 create 失败时，局部 TextureGroup 的 Drop 回收前 k−1 张，不修改 front。不能原地逐成员 update front，因为后项失败无法撤销先前 update。Window 只留在 UI 线程。

**Prepared 不等于 Visible。** 使用公开 canvas/paint_dynamic_texture 实现共同 generation 的 cohort painter，不改 renderer：

1. 根部无交互装饰层位于全部原控件之前，包含 root canvas、按 slot 的 clip wrapper/canvas、末尾 finalizer canvas。root canvas 当帧检查完整 key、当前有效 slot 和全部 texture handle；用共享 UI 线程 FrameGate 保存结果，不在 paint 中借用 Explorer。任一不匹配则全组 Material。
2. 当帧 gate 聚合不可被后来的成功覆盖：Pending→Ready/Failed，Ready 只能保持或降为 Failed。每次可见 paint 都检查 Result。
3. 全部装饰 canvas 都先于原前景绘制。paint 失败可能发生在先前 primitive 已插入后，公开 scene 没有回滚，finalizer 必须先以 alpha=1 的 root 清掉已插入贡献，再重建完整 Material 背景。随后原控件正常绘制前景；不能仅回填失败的最后一个 slot。T02 将故障帧与纯 Material 基线逐像素比较。
4. 根 painter 不继承子树祖先裁剪。每个 placement 记录原始完整 slot bounds、有效矩形 mask 及祖先圆角 clip；矩形使用公开 with_content_mask，父圆角通过相同 bounds 的无交互 overflow_hidden/rounded Div wrapper 复现，不调用 pub(crate) rounded-clip API。用 mask/clip 限制绘制，不缩小 texture bounds 后重新映射。T02 覆盖活动标签越过横向滚动边界、toolbar 父圆角和不透明正文。wallpaper 模式相关父背景交给共同 painter，具体责任见 T06；不能让后画的父 bg 或 selected/hover bg 盖住 lens。
5. finalizer 每帧只通过 `window.defer(cx, … weak.update …)` 回报一次；owner 再校验 generation，全部 paint 成功才标记 Visible。失败键记住 ImageFailed，同一键不每帧重试。晚回报只回收自身整组，不能影响新代。

实核接口：gpui-fast 0.1.19 `fast/dynamic_textures.rs` 的 Window create/update/paint/remove 与 DynamicTexture::remove；Apple backend 同名文件。create 使用新的独立 MTLTexture；update 通过 staging + sampling command buffer 的 blit 排序；ID 单调且不复用。无需把两次 repaint 当 GPU fence。

DynamicTexture handle 是 Copy，没有 RAII Drop；backend map 是进程 static，关窗不会自动回收。TextureGroup 唯一拥有 remove 责任，包括部分 create 失败、旧 Visible、过期 Prepared、off/native/错误和窗口关闭。`.remove()` 不依赖活窗口。元素暂持有的整组 Rc 保持到本帧结束；退场时强制完整刷新，使 retained scene 不再重放旧纹理。

旧组撤出后最多保留一组 retired，强制绘制不含旧组的 Material 或新组；实际 paint 回报清理后才准入下一任务。不可见或关闭路径直接撤出 scene owner 并 remove，恢复时重新校验键。GPUI 已编码的 Metal command 保留已引用资源；remove 删除 metadata、backend map 和未编码 staging，不复用旧纹理坐标。

100 次压力轮次必须包含不做每轮 readback 的普通呈现；末尾才 readback 建立收敛点。检查旧色不出现、remove 后 update/paint 被拒绝、owner ledger 回零及实际驻留。ledger 回零不能代替驱动驻留测量。

只在有 retired 且窗口可见时请求必要清理帧，清空后停止。retired 未清时只留轻量 pending，不上传第三代。不得以读回同步掩盖生产时序问题。动态纹理 remove 无 Result，重复 remove 安全，绘制已 remove 的 handle 返回 Err。

图像自己编码圆角 AA，img 不再重复加一遍圆角采样；容器的 hit bounds 与原圆角不变。T02 使用透明边界彩条检查实际混合，不凭“看起来没问题”跳过 alpha 约定。

## 7. 施工任务与逐步通过条件

### T00：冻结基线和独立研究环境

Files：不改 src；新建实施记录 `docs/evidence/liquid-glass.md`，最终再登记 manifest。

1. 运行 `git status --short`、`git rev-parse HEAD`，确认当前实际分支与本方案起点是否一致；冲突范围内已有未提交改动时停止覆盖并报告。
2. 对照 `Cargo.lock` 的版本，执行 `cargo tree -p aether-gpui -e features`，记录实际活动后端。T00 已实核为 gpui-fast 0.1.19，保持现有默认 feature，不从 lock 中同时存在 pre 推断活动后端。
3. 读前述 read-set 和最近 7 天相邻工作记录，记录本次差异；不恢复已完成历史任务。
4. 为原生测试创建独立的 `/tmp/aether-liquid-glass-profile` 和单独输出目录。不要使用真实 profile、不重启现有用户窗口。
5. 建立 `before-light.png`、`before-dark.png` 及 baseline 性能记录后开始 T01。实施模型可用已有 app 的隔离测试实例，不在本轮研究中替换运行包。

通过：read-set、依赖后端、基线截图、隔离路径可核实。提交只包含本任务文件；是否提交与推送服从当时授权。

### T01：先完成设置与纯材质决策

Files：`aether-core/src/settings.rs`、`views/glass/mod.rs`、`views/glass/scheduler.rs`、模块声明。

1. 写 RED 测试：旧 JSON 缺 2 个新字段仍有效；默认 false/native/60；0 与 0.0、100 与 100.0 读数相同；非法 source、range=-1/101/0.5/字符串均拒绝。
2. 写 decision 表测试：总开关、系统减少透明度/高对比、缺壁纸、native 不支持、读取失败、成功之间的优先级；保证不会有两个 backend 同时有效。
3. 按第 4 节增加字段与唯一 resolver；保留原设置名、默认值和 revision 协议。
4. 复制附件的 LatestOnly 及测试，补“后台失败也释放 running”“切换 source 立即使 running 过期但不能凭空认为它已经结束”的测试。
5. 运行以下命令到 GREEN：

```sh
cargo test -p aether-core --locked settings
cargo test -p aether-gpui --locked glass
```

通过：老配置加载后行为不变；每个结果有 requested/effective/reason；没有 UI 或 AppKit 依赖进入 core。完成后单独检查 diff 再提交这一切片。

### T02：最小 GPUI 图像接线探针，先解决格式和层级

Files：`aether-gpui/Cargo.toml`、`views/glass/surface.rs`、`ui_test/runner/liquid_glass.rs` 初始场景、`ui_test/runner.rs` 与 `ui_test.rs` 的最小注册；不扩散到三个业务位置。

1. 先写 adapter 测试：红蓝色块交换一次后字节正确；长度错误、0 尺寸、溢出返回 Err；透明边缘保留 alpha。整组 owner 对部分上传失败和 Drop 显式 remove。
2. 只在隔离 visual-test 场景中画一张 64×64 RGBA fixture，后台转 BGRA，经整组 create_dynamic_texture → 根部 cohort 装饰层/paint_dynamic_texture，前景加现有 Material 按钮和输入框。
3. 运行一次不加 AA/圆角的彩条，再运行参考 coverage 的圆角。确认红不是蓝、颜色不是重复预乘、半透明边缘没有黑边。
4. 把装饰图像置在事件控件下面；复现真实 toolbar 父 panel、活动 tab 的 selected/hover 背景与横向滚动 clip，正文保留不透明 panel。检查 lens 没被后画背景遮住、部分越界 slot 不溢出且不重映射、父圆角不漏像素。真实点击按钮、输入中文、Enter、Tab、Escape 必须仍到原控件，不能添加抢焦点的装饰 view。
5. 故障注入“root 创建成功、后续 slot 创建失败”及第 k 个可见 paint 失败，再切到另一键：不得泄漏像素、不得报告生效，部分创建的整组纹理必须回收。另测 off/native/失败后的 Material 帧清退休、恢复准入，后画成功不能覆盖先前失败。验证真实 staging-full 错误及绘制后恢复。替换 100 次 fixture，至少包含无逐轮 readback 的呈现，检查 scene reuse、remove 后拒绝与驻留；最后读回校验像素。只有格式、层级、提交、错误与回收通过，才允许扩散接线。
6. 此时就注册 runner.rs 的 mod 和场景 match，并把需要 AppKit 的新场景放入 ui_test.rs 原生例外。报告写专属标记 liquid-glass-probe-complete；必须检查该标记，防止未知场景静默跑到通用 run。T09 只扩展测试矩阵，不推迟注册。

命令：加 image 后先 `cargo check -p aether-gpui` 让 Cargo 合法更新 lock；检查 lock diff 只由新增直接依赖边带来，不接受全家桶升级。后续恢复 `--locked`。再运行 `cargo test -p aether-gpui --locked glass`、`cargo build -p aether-gpui --features visual-test --locked`。

真实运行探针：

```sh
mkdir -p /tmp/aether-liquid-glass-profile /tmp/aether-liquid-glass-proof
env AETHER_GPUI_DATA_DIR=/tmp/aether-liquid-glass-profile AETHER_UI_SCENARIO=liquid-glass target/debug/aether-gpui --ui-smoke /tmp/aether-liquid-glass-proof/probe.json
```

二进制路径若使用 CARGO_TARGET_DIR 按实际修改；启动不等于通过，确认专属标记与探针截图。

通过：当前 pinned GPUI 的真实图像像素与输入均成立。**若失败，停在本任务修 adapter；不切换依赖、不写 NV12 绕过。**

### T03：移植纯光学并对齐数字

Files：`views/glass/optics.rs`。

1. 把附件完整算法和测试复制入新模块，先运行原测试，不顺便改美术常数。
2. 另写测试：range 0/0.6/1、DPI 1/1.5/2、圆角 0/14/半短边、2×2 小表面、非有限输入、极大尺寸拒绝。
3. 验证中心位移非零、边缘位移朝内、幅度不超上限；检查四角外侧 alpha=0、内部 alpha=255、边缘 coverage 单调。
4. 构建纯色、棋盘、斜线、灰阶和单像素彩条 fixture；dispersion=0 不给灰阶引入 RGB 彩边；0.15 在有位移的斜线处能分离通道。
5. 执行 `cargo test -p aether-gpui --locked glass::optics`。把算法结果和参考 fixture 比对，记录任何美术常数变化及原因。

通过：数值与图像验证均通过。rounded_gate_is_needed 必须保留，避免未来“清理无用 gate”时退回圆角错误。

### T04：生成同源背景 B 与位移 field 缓存

Files：`views/glass/backdrop.rs`、`optics.rs`、`appearance.rs` 的壁纸加载交付。

1. RED：同一个 backdrop 在 root 与 slot 的点采样相等；横图裁成竖窗、竖图裁成横窗、1.5 scale 和非整数 origin 不漂移。
2. 从 ThumbnailService 得到的受限 PNG 路径读入并验证尺寸、格式和解码后字节数；透明图先复合 theme base。读取、解码、背景合成全在后台。
3. 按第 5.2 节一次生成 B，受 viewport 像素 cap 限制。把 root 成像与三个 lens 成像放同一 generation 的 output，准备好再原子替换显示 snapshot。
4. 把参考 render 中“每像素的 offset、coverage、edge light”拆成 build_field，输出四个 f32；render_from_field 复用它。缓存键不含 slot origin，包含尺寸/radius/range/scale；grade 若不影响 field 就不进 field key。
5. 测试原 render 与 field renderer 在 f32 误差允许的每通道 ≤1/255 范围内一致；只改 origin/grade 不建新 field，改尺寸/range 必须建。执行 `cargo test -p aether-gpui --locked glass`。

通过：背景同源、无双重 blur、无网络重取、几何缓存命中计数可观察。退场项：启用 wallpaper 时旧 root 壁纸 img 不再同时画第二遍；关闭时旧绘制路径原样恢复。

### T05：异步任务、超时与图像提交

Files：`views/glass/mod.rs`、`scheduler.rs`、`surface.rs`，`VisualAssets` 只加字段。实施复杂度检查将纯 CPU 流水线和内存账本分别放在 `pipeline.rs`、`memory.rs`，避免混入窗口协调或复制现有调度 owner；`optics.rs` 只给固定三 slot 的 `FieldCache` 增加 O(1) Arc 快照能力。

1. 写带可控假后台的 RED 测试：请求 A 运行，B/C 到来只保留 C；A 失败或成功都不能覆盖 C；关闭后不提交；切换主题后旧结果丢弃；双窗口 generation 互不影响。
2. request snapshot 只包含 Send 的普通数据/Arc；Native object、Window、Context 不进入后台。
3. 实现 running+pending，获得准入时建立 250 ms 的**合作式软 deadline**，覆盖读取、解码、B、field、采样、对比度扫描与 BGRA。每阶段前后、每扫描 16 行/slot 边界检查共享 cancellation generation 与同一个 deadline；自有循环超时立即返回。单次文件读取/PNG decoder 调用不保证可抢占，用尺寸/内存限制缩小阻塞面，并在其返回后检查过期。UI 可以先显示实色，但**真实 worker 返回前 running 一直占用**；不能 timeout/abort spawn_blocking 后先腾槽再启动新 worker。
4. 后台完成所有 RGBA→BGRA 与可能的 alpha 转换。UI 提交前再校验 wallpaper/theme/geometry/source/current generation 全一致；匹配才 O(1) 包装 Prepared cohort。第 6.4 节的当帧 gate 和 deferred paint 回报通过后才置 Visible；retirement 不在 paint 里 drop 图像。
5. 连续 1000 次 slider 事件的 fake scheduler 测试必须证明任务数上限 1 running+1 轻量 pending；慢 decode 超时后 C 到来，A 真实返回前不得启动第二个 worker；Prepared/retired 未清时回调不得绕过 permit 自动续跑。故障注入后窗口可操作且显示实色。运行 `cargo test -p aether-gpui --locked glass`。

通过：旧结果从来不盖新设置；错误路径不锁死 running；连续坏输入不每帧重试。静态解码失败只在 source/settings 改变后重试，或用户点“重试”时重试；不加后台无限 retry timer。

### T06：先接一处 sidebar，再接另外两处

Files：`surface.rs`、`chrome/sidebar.rs`、`chrome/toolbar.rs`、`tabs/strip.rs`、`views/mod.rs`。

1. 先只替换 sidebar 的外层背景：保留原 Material 底；使用第 6.4 节的根部共同 painter，在内容之下绘制匹配的 lens；不要移动原控件或重建语义 ID。
2. 用 prepaint 探针记录实际 bounds 和窗口 scale；只有量化 key 变化才 defer 发起请求。首次布局没尺寸时只显示 Material。
3. 静止、滚动、折叠分类、侧栏开合、resize 下确认几何正确；旧位置图像不可显示。该处通过再接 toolbar，最后 ActiveTab。仅在 wallpaper 模式，将原文件外容器背景责任分为 toolbar 的共同 painter 背景，以及文件内容、错误和 status 的原不透明 panel 底；原容器尺寸、圆角、clip 与布局不变，off/native 沿原父 bg 路径。不能留一个后画的不透明父 bg 盖住 toolbar lens。
4. ActiveTab 取稳定 tab_id，不使用 tab 数组 index；切选中、新建、关闭、重排、拖成新窗口时检查 slot 缺席和回收。wallpaper 模式的活动 tab 装饰底交给共同 painter，非活动 tab 与前景事件保持；hover/selected 不再用不透明背景盖住有效 lens。拖拽 opacity=0.42 的状态回填 Material，不让独立背景保持全亮。记录真实滚动 mask 与父圆角给共同 painter，不能只用 viewport clip。

<spec-entry category="debug" keywords="liquid-glass,tab-transfer,bootstrap" date="2026-12-05" source="crates/aether-gpui/src/views/tabs/transfer.rs;crates/aether-gpui/src/app.rs;/tmp/aether-liquid-glass-proof/t06-tear-off-bootstrap-red/product.json">

T06 拖出新窗口的实际 AppKit RED 证明：创建后覆盖 settings 会被已经启动的 Store bootstrap 晚回覆盖，主题与壁纸一起失配。必要相邻修复在原创建边界传入可选继承快照，由唯一 bootstrap 选择继承或 Store，复用原完成时的主题、壁纸、快捷键和预览恢复。继承快照也必须成为构造首帧的 settings 初值，否则默认 40 px 行高会先恢复滚动锚点，再被继承的 44 px 改写；实际 RED 为 offset=-700 → -704、首个可见项 scroll-007 → scroll-008，不能靠修改滚动算法掩盖。普通 `new/create_window` 的 None 入口继续用默认初值并从 Store 初始化；删去创建后覆盖及下游重复刷新，不增加第二 settings owner。此修复与普通新窗、单标签原窗复用和标签转移一起验收。

</spec-entry>

5. 跑原有 theme-sidebar、zoom、dual-pane、tab-windows、directory-gestures 与新 liquid-glass 场景；检查 focus、命中和原操作结果。

通过：实际页面有真实折射，正文没有变形、透明重复或悬浮错位。已有 file panel 的 `.bg(theme::tokens().panel)` 保留；不通过全局改 token alpha 让截图“更玻璃”。

### T07：修复已有 native owner 的偏好刷新与错误恢复

Files：`aether-platform-macos/src/appearance.rs`、`views/appearance.rs`，现有 app observer 接线。

1. RED：reduce_transparency 在设置不变时仍触发 decision；native apply Err 后 applied=false 且 window opaque=true；LiquidGlass → Solid / wallpaper 后原 opaque/background 恢复。
2. 扩展 SystemAppearance 包含 increase_contrast；初次创建读取一次，监听 **NSWorkspace 的 notificationCenter** 的 NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification。不要错订到 default notificationCenter。明确使用 main queue 接收通知，不能因 token 由主线程持有就假定回调一定在主线程。observer token 留平台主线程 owner，Drop 时先 removeObserver。
3. 通知只增加系统偏好 revision/发送轻量事件；GPUI 窗口在已有 UI 调度中消费，不从 AppKit 回调重入正在渲染的 Explorer。所有窗口收到变化，恢复原开关意图。
4. 早退前比较包含系统 revision 的 decision key。分开“需要重建 effect”“只需更新 appearance/tint”“只需更新 GPUI 不透明度”；opacity 改变不 remove/recreate 原生 view。
5. 每个失败分支统一更新真实状态并恢复 window background；先有成功有效 effect 才设置 Transparent。保持 GPUI contentView / first responder 结构；不包装或替换 NSWindow.contentView。不使用仅 macOS 27 的 effectIsInteractive，除非单独版本/selector 检查且有对应测试。

验证：`cargo test -p aether-platform-macos --locked` 覆盖纯 policy；Native view 生命周期通过隔离 AppKit 原生测试覆盖。类存在只算能力，不等于截图上的 glass 已可见。

若现有 sibling 结构在本机原生测试不能呈现预期效果，记录 `NativeFailed` 并保留可操作实色；继续修复该结构的 frame/z-order/opacity。更换 GPUI contentView 的方案会影响依赖源码的输入/native-view/resize 合同，必须重新设计并补完整验证，不能作为小修直接落地。

### T08：设置界面、多窗口、导入导出与原因文案

Files：`settings/appearance.rs`、`settings/numeric.rs`、`app.rs`、`i18n/en.tsv`、相关 core/import/store 测试。

1. 保留总开关，新增两项来源选择：“系统原生”“应用壁纸”。先在 settings/numeric.rs 的 NumericSetting::for_key 注册 liquidGlassRange（0–100、整数步进、百分比读数），补 lookup 与交互测试，再调用现有 slider；否则当前默认分支会 unreachable!。wallpaper 模式显示“折射范围”，native 时禁用范围 slider 并说明“由系统控制”。
2. 不透明度沿旧字段；100 的状态旁提示降低后才可见折射，不自动改用户值。缺壁纸显示选择入口，复用原 choose-wallpaper，不发网络/权限请求。
3. 展示有效来源和唯一原因：关闭、系统实色、系统不支持、正在准备、图片不可用、预算回退、已使用应用壁纸折射。错误本地化走 UiError，不把凭据、网络原文或本地调试堆栈展示在 UI。
4. 新字段接 set_setting、已保存设置广播和 import reload；所有窗口失效，缓存各窗独立。保存失败沿旧错误机制，不因后台成像完成另写 settings revision。
5. 测试旧导出导入、新导出重载、坏枚举、缺字段、两个窗口修改、仅壁纸变更、AI 设置撤回未触及新增字段时保留人工玻璃设置。执行 `cargo test -p aether-core --locked` 和 `cargo test -p aether-gpui --locked glass`。

通过：保存/重启行为确定，旧数据可读，新增设置不绕过 Store；不升级数据库 schema。文案明确两种来源的背景含义。

### T09：真实视觉与无障碍验收

Files：`ui_test/runner/liquid_glass.rs`、`ui_test.rs`、`runner.rs`、最终 evidence。

1. fixture 使用带斜线、细网格和色块的本地 PNG；显式开 wallpaper/range=60/opacity=20。测试只写隔离 profile。
2. 保存下表全部组合的截图和 status/geometry key，先看真实图片，再写通过。采用下述 scene/OS 双轨截图。主截图至少 900×600 和 1440×900；在可用显示器核对 1×/2×，无设备的组合明确未测。
3. 使用 pointer/key 真实事件验证：开关、来源、slider、移除壁纸、选壁纸、切主题、缩放、侧栏开合、tab 拖转移、路径输入和菜单。
4. 系统偏好用注入 policy 做自动覆盖，再在宿主真实设置切换做人工验证；测试结束还原此前值。不用 defaults 直接永久改用户无障碍设置。
5. 浅深图逐项检查：中心折射、色散克制、圆角 AA 无黑边、前景清晰、selected/focus 可辨、文字对比与错误/disabled 状态。失败项先修再截图，不收集更多截图稀释失败。

| 组合 | 必须结果 |
| --- | --- |
| 总开关 off | 与本次基线同布局、同颜色规则；无 lens job |
| wallpaper + range 0 / 60 / 100 | 中心体折射从 0 增加，rim 一直存在；不把 0 当总关闭 |
| transparency 0 / 20 / 100 | 合同不反转；100 不声称可见清玻璃 |
| 系统原生 light / dark | 正确窗口状态；文件正文面板仍清晰；没有假装支持自定义 range |
| 无壁纸 / 损坏 PNG / 旧异步晚回 | 实色和准确原因，无闪回旧图 |
| Reduce Transparency / Increase Contrast | 实色、停止新采样；关闭偏好后按用户原选择恢复 |
| Reduce Motion | 没有装饰移动/过渡，正常输入、几何更新不中断 |
| 主题/颜色覆盖 + 导入 | 颜色来自现有主题 owner，显式覆盖保留 |
| 视图/双栏/原生 preview | 没有背景绕到视频或 popup 前面，无新焦点 owner |

场景在 T02 已注册，此处扩展全部矩阵。使用现有 runner 的实际参数形式：

```sh
mkdir -p /tmp/aether-liquid-glass-profile /tmp/aether-liquid-glass-proof
cargo build -p aether-gpui --features visual-test --locked
env AETHER_GPUI_DATA_DIR=/tmp/aether-liquid-glass-profile AETHER_UI_SCENARIO=liquid-glass target/debug/aether-gpui --ui-smoke /tmp/aether-liquid-glass-proof/native.json
```

若使用既有 CARGO_TARGET_DIR，替换最后命令的二进制路径；不再造第二个 target 缓存。检查 liquid-glass 专属完成标记，不以通用 runner 成功代替新场景执行。

**截图证据必须分开保存并命名：**

- `scene-*`：runner / `--capture <path>` / `--capture-page` 最终调用 window.render_to_image，只含 GPUI scene。适合 WallpaperLens 像素、alpha、布局和前景；不能证明 AppKit sibling 或桌面背景合成。不要杜撰 `--ui-report` 参数。
- `os-native-*`：原生来源必须使用系统合成截图，保留隔离窗口的可辨识标题、来源状态、主题/不透明度、OS 版本和原始图片。已有系统截图权限时，可人工选定该测试窗口，用 macOS 截图工具取得最终像素；例如 `screencapture -i -W /tmp/aether-liquid-glass-proof/os-native-light.png`，由操作人点击隔离测试窗口。自动化若能通过已授权的系统截图 API 获取相同窗口也可，但必须核实捕获内容确实包含玻璃后层。
- 若缺少系统捕获权限或没有可交互宿主，Native 视觉项记“未验收，待操作人提供系统合成截图”。不默认弹新权限，不用 scene 图冒充通过。原生输入测试与 WallpaperLens 的其余证据仍可独立推进。

### T10：端到端性能与释放验收

Files：只加 feature-gated 计数/测量，不往普通日志每帧输出。

1. 在 release 候选测量 before/off 与 after/on：同一目录、窗口、viewport、主题，至少重复 5 轮。记录 CPU kernel、B 生成、上传提交、原生 frame interval，不能只写算法耗时。
2. 交互期间 UI 同步工作目标 p95≤2 ms；开玻璃相对 off 的 frame interval p95 增量≤2 ms；单次后台 render 超过 250 ms 要取消或回退。目标不通过先缩减 raster_scale/表面面积，不阻塞 UI 等待。
3. 静止 10 秒 job 数不增加；resize 5 秒最多 1 running+1 pending；切换 100 次主题/壁纸、开关 100 次后内存不能线性增长；对比第 20/50/100 次稳定驻留。
4. 在窗口最小化、移到后台、关闭后继续观察 10 秒：无 lens 后台采样；文件传输仍正常。两个独立窗口同时变化不串图、不互相取消 generation。
5. 记录 CPU 工作集和 GPU/atlas 的实际增量，与第 6.3 节预算比较；清理测试图片和临时 profile 前保留证据。使用 Instruments/现有 profiler 时保留测量对象和时间，不借用相邻项目数据。

通过：静止零重算、输入不退化、驻留有界、所有资源与 observer 正确关闭。目标系统不具备的最低 OS/Intel/多屏组合记为未验收，产品发布范围不能超出证据。

### T11：总回归、文档、回退与交付

1. 全部切片通过后运行：

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build -p aether-gpui --locked
python3 -B -m unittest discover -s scripts -p 'test_check_docs.py'
python3 scripts/check-docs.py
```

2. `scripts/check.sh` 会 cargo clean；执行时机应在当前开发作业允许清理缓存之后，不能为验证方案随意清理或重启他人任务。
3. 将真实截图/JSON/测量登记 evidence manifest，更新 DESIGN/STATUS 的相关事实与 Aegis 索引；记录新增 owner、互斥来源和为什么未 fork renderer。ADR 归类为已实施，只能在代码确实落地后写。
4. 回退测试：关总开关立即恢复原 Material、原窗口 opaque/background；不改壁纸/主题/文件配置；部署回退使用变更前配置备份，不能让旧二进制解析未知字段后崩溃。
5. 完成需求—测试追踪表与已知未验收组合，再交付源码和证据。只 stage 明确文件，不 `git add .`；不自动 push、打包替换真实应用或向用户宣称目标系统全部通过。

## 8. 验收追踪矩阵

| 要求 | 实现任务 | 直接证据 |
| --- | --- | --- |
| 两个项目机制明确 | 本研究报告 | 源码路径、版本、光学与捕获链 |
| 真正全表面折射 | T03、T04、T06 | 中心非零测试 + range 对照真实截图 |
| 微弱色散 / bevel / 高光 | T03、T09 | 灰阶无色散基线、彩条通道分离、视觉检查 |
| 本项目正确接入 | T02、T06 | pinned GPUI 图像、alpha、事件接线 |
| Native 状态可靠 | T07、T09 | 偏好切换、错误注入、窗口状态与截图 |
| 文字与动作保持 | T06、T09 | 输入法、焦点、点击、file/pane/tab 原生回归 |
| 可读性和系统偏好 | T01、T07、T09 | 最终图像对比度，实色回填与动态恢复 |
| 异步无闪回 | T05 | A/B/C 乱序、关闭、源切换、多窗口测试 |
| 性能与资源有界 | T05、T10 | job 上限、静止零重算、实际 frame/驻留测量 |
| 设置兼容和回退 | T01、T08、T11 | 旧 JSON、新导出、多窗口、撤回与回退测试 |
| 27B 可执行 | 本文件 + 完整算法附件 | 路径、接口、默认值、精确命令、停止条件和审核问题闭环 |

## 9. 常见失败：按症状定位，不继续堆特效

| 症状 | 首查 | 修法 |
| --- | --- | --- |
| 开启没有任何视觉差别 | opacity=100？不透明 panel 遮挡？当前 source/reason？ | 准确展示状态；用隔离 fixture 的 20 验证；不改默认值掩盖 |
| 只有边缘折射 | range=0？bodyGradient/gain 被删？中心位移为 0？ | 跑 center_is_bent，对照单位，不再加 blur |
| 背景在边缘跳位 | slot origin/Cover/pixel center/DPI 是否重复换算？ | 先用恒等位移比较原背景；坐标正确再打开 optics |
| 圆角有对角缝 | 用真实小半径同时算法线、rim 过宽？ | 距离用真实 radius，方向用平滑 radius；保留 rounded gate |
| 红变蓝 | RGBA/BGRA 交换次数 | 单点红蓝测试；只在上传 adapter 转换 |
| 黑边/灰边 | 透明 PNG 未复合、alpha 重复预乘、双重 AA？ | 校准 T02；输入先 opaque，输出 adapter 只转换一次 |
| 字也扭曲 | 把前景或整屏截图当 backdrop？ | B 只含底布和壁纸，文字永远后画 |
| 拖动标签 lens 落后 | 展示了旧几何图像 | 失效即 Material stand-in，匹配新 key 才展示 |
| 开关越多越卡 | DynamicTexture 缺少显式 remove？每帧重算？ | owner ledger、实际驻留和静止计数；不能仅 clear handle Vec |
| 改减少透明度要重启 | native_revision 早退漏掉系统事件 | NSWorkspace notification → UI revision → resolver |
| 旧图片突然回来 | 只校验 source 字符串，没检查 generation/完整键？ | 每次 request 唯一代，提交前全键检查 |
| 图片失败后永不再生成 | complete 的 Err 分支没归还 running | 错误成功都走相同完成出口，启动最新 pending |

## 10. 风险、退场与停止条件

| 风险 | 影响 | 处理 / 谁继续 |
| --- | --- | --- |
| 本机 native sibling 视觉不成立 | 系统原生模式不能被当作成功 | T07 owner 在原结构内修 frame/z-order/opacity；需要 reparent 则重新设计，wallpaper 来源仍可独立验证 |
| CPU 路线不能达到目标预算 | 高频 resize 质感降低 | T10 降 raster/面积；仍失败则实色，不上线有卡顿的特效 |
| 只在 macOS 27 验过 | 无法推导 macOS 26/旧系统兼容 | 发布说明按实际范围写；系统 class 不在时自动实色仍需模拟测试 |
| 用户需要真正桌面/任意 UI backdrop | 当前 wallpaper 来源不能满足该要求 | 进入第 12 节，重新定义输入权限与 renderer owner，不隐瞒差异 |
| 用户自定义颜色本身不满足 AA | 材质无法保留覆盖又强制改前景 | 保留覆盖、回填实色并提示；不宣称所有配置必然 4.5 |

保留的原 Material 是关闭选择与能力失败的正式路径，不删除。替换掉的分散 native-applied 裁决应在 T07/T08 收敛，UI 只消费统一的 effective decision。首次实验的独立 fixture 入口保留在 visual-test 下；临时日志、真实 profile 改写、运行时强制变量不进入正式默认路径。

方案审核完成条件：所有静态已知阻断点有具体处理，没有虚构 API 或无 owner 的关键任务；算法与例子已执行；独立审核发现已逐项响应。产品施工完成条件仍是 T00–T11 的证据。两者不能互相代替。

## 11. 给 27B 模型的执行提示词

```text
你在 /Users/macos/orca/workspaces/aether-explorer-gpui/lgp 工作。
完整阅读 docs/aegis/plans/2026-12-05-liquid-glass.md 和它列出的 read-set。
本轮已获实施授权，按最新实施检查点继续 T00→T11，一次一个切片。
先写相应测试并看到失败，再最小实现并看到通过，不把中间纯算法或探针当成产品交付。
业务逻辑与文件操作不属于本任务；发现他人未提交改动冲突时停止覆盖并报告。
不要假设 GPUI 有 backdrop_filter 或自定义 shader API，不修改 cargo registry。
复用附件的完整 optics 与 LatestOnly；所有像素工作放后台；请求有 generation；错误也归还 running。
native 与 wallpaper 两来源互斥；wallpaper 只能折射应用受控背景，不能声称采样任意 UI 或桌面。
每项完成回报：改了哪些明确文件、命令与真实输出、截图实际观察、下一项和实际阻断。
测试失败先修当前切片。未通过原生和性能验收前，不写产品已完成，不提交虚假通过记录。
```

## 12. 若验收必须等同 rustyfiles，后续路线怎么进入

本节是条件式后续研究任务，不是混入当前实现的空后端。

### 12.1 实时桌面背景

必须先有明确的“需要观察窗口背后的其他应用”需求与屏幕录制授权。平台 owner 独立验证 ScreenCaptureKit 的当前系统能力，证明：可以得到正确显示器/窗口背后的背景、能排除本应用全部窗口与菜单、普通截图/共享不被破坏、窗口移动/跨屏/最小化可同步、拒绝或撤销权限后立即停止并实色。

接着选择经过实测的 GPU 成像与 GPUI 后层合成接口。当前 NV12 surface 不能直接承载 RGBA/圆角，不默认指定它。不能读自己已经显示的输出制造递归反馈；多窗口的取样依赖必须无环。没有这组证据就不承诺 1:1 桌面玻璃。

### 12.2 任意 GPUI 内容背景

需要 pinned GPUI renderer 的正式 fork 或 upstream API：保持 draw order；在 glass primitive 前把它后面的内容保存到独立 texture；blur/displacement 读取独立输入，禁止读写同一 attachment；处理 content mask、rounded coverage、layer opacity、菜单叠层、sprite/text、原生 view、resize、MSAA/scale、多个 glass 互相遮挡和设备错误。

第一项证据应是一个已画 checkerboard 被玻璃 primitive 正确折射、前景文本不变的最小 renderer 测试；之后才提出生产 API 和文件清单。没有此必要需求时，不为静态应用壁纸承担整套 renderer fork。
