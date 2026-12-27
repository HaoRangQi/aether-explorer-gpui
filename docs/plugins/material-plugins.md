# 表面材质插件

## 给窗口材质加一套色卡

1. 在「设置 → 插件 → 我的插件 → 安装插件…」选择从仓库保存到本地的[玻璃色卡示例](../../examples/glass-swatches.json)。如果还没有选中可用的窗口材质，插件页会显示「已启用 · 等待选择可用的窗口材质」。
2. 在「插件 → 官方提供」安装「原生玻璃」，到「外观 → 表面材质」选中它。搜索「潮汐蓝」，打开「文件区与面板背景」。也可以从「外观 → 高级颜色 → 背景」进入。
3. 点击「潮汐蓝」。颜色变为 `#589AD866`，不透明度为 40%。「薄荷雾」和「杏子茶」来自同一个本地包。
4. 禁用「原生玻璃」。色卡、不透明度控件及对应搜索词随之消失。重新启用后它们会恢复。单独卸载「玻璃色卡」只撤下三项预设，保留已应用的颜色与官方的「透明玻璃」。

复制 `examples/glass-swatches.json` 到可写目录，修改包 ID 和预设，再导入即可增加另一套色卡。插件只在用户点击预设时改动设置。下面这段可以直接存成一个独立的 JSON 文件试用。

```json
{
  "schemaVersion": 1,
  "id": "example.lilac",
  "name": "丁香色卡",
  "version": "1.0.0",
  "contributes": {
    "material": {
      "source": "backgroundPresets",
      "colorPresets": [
        { "id": "lilac", "label": "丁香", "english": "Lilac", "color": "#AA91CE", "alpha": 45 }
      ]
    }
  }
}
```

### 背景预设字段

<spec-entry category="arch" keywords="materials,backgroundPresets,colorPresets" date="2026-12-15" source="crates/aether-core/src/material_plugins.rs, crates/aether-gpui/src/views/settings/colors/presets.rs">

`colorPresets` 每包最多 6 项。当前选中的窗口来源先显示自己的预设，随后按独立色卡包 ID 升序追加，包内按声明顺序排列。不同包可以使用相同的预设 ID。列表和搜索只使用当前生效的预设，点击时重新验证包 ID 和预设内容。

| 字段 | 用法 |
| --- | --- |
| `id` | 遵循包 ID 字符规则，包内唯一 |
| `label`、`english` | 中文名和英文名，各为非空文本，最长 48 字节，不含控制字符。两者均可搜索 |
| `alpha` | 当前背景的不透明度，整数 0–100 |
| `color` | 可选 `#RRGGBB`，省略时保留当前 RGB |
| `surfaceOpacity` | 可选整数 0–100。有此值时同时开启 Liquid Glass，将根表面不透明度设为该值，关闭自动增强文字对比度。省略时只更新当前背景颜色 |

</spec-entry>

## 试用两种工具栏

1. 在「设置 → 插件 → 官方提供」安装随附的「玻璃工具栏」1.1.0。macOS 的单行工具组、视图切换和双栏按钮使用同帧背景折射与边缘高光，换行工具组和其他平台使用包内渐层。不需要开启窗口 `Liquid Glass`。已安装 1.0.0 的用户需通过该入口安装随附版本；升级应用会保留原有插件选择。
2. 禁用「玻璃工具栏」，回到原有按钮。打开「设置 → 插件 → 我的插件 → 安装插件…」，选择 `toolbar-ice.json`。工具栏将换成冰蓝直角底板和小圆角选区。
3. 想自己调色，可复制示例，修改 `id`、`name` 和颜色后导入。先停用正在使用的同类包。卸载本地包后可以重新启用官方包。

[官方玻璃工具栏](../../plugins/materials/toolbar-glass.json)随应用提供；[冰蓝工具栏示例](../../examples/toolbar-ice.json)请从仓库另存到本地。两份包共用同一个绘制接口。布局、点击区、快捷键和焦点仍由原控件处理。系统要求减少透明度或提高对比度时，工具栏恢复普通表面。

### 工具栏样式字段

<spec-entry category="arch" keywords="toolbar,materials,backdropRefraction,compatibility" date="2026-12-26" source="crates/aether-core/src/material_plugins.rs::ToolbarStyle；crates/aether-gpui/src/views/chrome/toolbar/material.rs；crates/aether-gpui/src/views/chrome/toolbar/view_switcher.rs">

`contributes.material.source` 填 `toolbar`，同级的 `style` 必填。尺寸、颜色百分比均为整数。

`selected` 用于预览侧栏、显示隐藏文件等开关。列表、网格、分栏切换组只从材质包取底板，当前视图的实心选区和图标由应用主题配色，避免选区与浅色玻璃融在一起。

| 字段 | 内容 |
| --- | --- |
| `style.backdropRefraction` | 可选布尔值，默认 `false`。`true` 请求宿主 GPU 胶囊折射；macOS 在系统策略允许、尺寸预算内使用，其他平台及失败时使用包内表面。旧包保持原画法 |
| `style.wrappedRadius` | 换行时的外圆角，0–64 |
| `style.light`、`style.dark` | 每套都提供底板 `container` 和选中层 `selected` |
| `container`、`selected` | `radius` 为 0–64，`top`、`bottom` 为上下两端的颜色。两端相同即纯色。可附 `shadows` 数组，最多 3 层 |
| 颜色 | `color` 可用 `block`、`primary`、`shadow` 或 `#RRGGBB`。`opacity` 必填，0–100。`lighten` 表示混入白色的百分比，0–100，默认 0 |
| 每层阴影 | `y` 为 −12 至 12，`blur` 为 0–24，`spread` 为 −8 至 8，`inset` 是布尔值，`paint` 与上面的颜色格式相同 |

</spec-entry>

## 窗口玻璃

在「设置 → 插件 → 官方提供」安装「原生玻璃」或「壁纸折射」。首次安装壁纸折射时，一并审阅 `example.refraction` 计算组件。随后进入「设置 → 外观 → 表面材质」，选择已启用的来源并打开 `Liquid Glass`。

原生包提供效果和半径，行为组件可以按主题重载它们。宿主负责系统窗口调用。系统不支持、减少透明度或高对比度开启时使用实体表面。壁纸模式先在「壁纸与背景」选择图片，独立 Wasm 算法提供形变与高光。宿主负责采样、合成和文字可读性检查。

「壁纸与背景」中的「启用壁纸」可单独关闭普通壁纸和壁纸折射，保留已选图片、模糊度及玻璃参数；重新打开即可恢复。关闭期间仍可选择另一张图片，显示状态保持关闭。「移除壁纸」才会清空图片。原生玻璃独立于壁纸开关。

两个来源可以同时启用，`liquidGlassSource` 只选择一个实际材质。同一来源的两个插件不能同时启用：错误会指出当前 provider ID，请先停用该插件，再启用另一个。

选择壁纸后，普通模式的文件区默认显示连续壁纸。模糊为 0 时，原图以 100% 强度显示，没有默认主题底色；模糊越高，图像越柔和，主题底色越明显。开启壁纸折射时，「表面不透明度」控制玻璃底色上限，实际默认强度为上限 × 模糊度：模糊 50% 且上限 100% 时为 50%，上限 50% 时为 25%。单独设置「面板背景」后，该颜色自己的 alpha 优先；清除这项细节颜色即可恢复默认规则。六位颜色完全不透明，八位颜色的后两位控制 alpha。

根背景的壁纸强度从模糊 0 时的 100% 连续降至模糊 100% 时的 18%，保留轮廓，剩余比例由主题底色补足。图片缓存最长边为 2048 像素，折射按 1× 绘制，大窗口或高分辨率屏幕仍会损失细节。自动文字对比度是显式选项，开启后可能增加底色；系统减少透明度或高对比度优先，使用实体表面。

## 声明窗口来源

将下列内容保存为 UTF-8 的 `my-native-glass.json`，在「设置 → 插件 → 我的插件 → 安装插件…」选择此文件。它与官方包经过相同的 parser、Settings 验证和启停流程，不需要 SDK、Wasm 或原生代码。

```json
{
  "schemaVersion": 1,
  "id": "example.my-native-glass",
  "name": "我的原生材质",
  "version": "1.0.0",
  "description": "使用系统原生 Liquid Glass 材质。",
  "contributes": {
    "material": {
      "source": "native"
    }
  }
}
```

## schema 2 的依赖与子槽

新包使用 `schemaVersion: 2`。`native` 来源声明 `native.effect` 为 `clear`、`regular` 或 `blur`，半径 `radius` 为 0–64，`blur` 固定为 0。参见[原生模糊示例](../../examples/native-blur.json)。`wallpaper` 来源通过 `surfaceField.pluginId` 和 `serviceId` 精确绑定启用中的算法。参见[水波示例](../../examples/ripple.json) 和[形变与行为开发指南](surface-and-behavior.md)。

在窗口材质上声明 `presetSlot`，独立 `backgroundPresets` 包即可用 `extends: {"pluginId":"example.native-blur","slot":"tones"}` 定向追加色卡，见[子槽色卡示例](../../examples/blur-tones.json)。子包也能声明下一层槽位。只从已选且有效的父包展开，缺失或禁用父包、槽名不匹配和孤立循环都不会产生按钮或搜索结果。

官方的三个包位于 `plugins/materials/`。应用运行时从 macOS 的 `Contents/Resources/Plugins/Materials/` 或 Windows 的 `plugins/Materials/` 加载安装目录。请将自制包保存到应用外，再通过本地安装入口导入。

## schema 1 边界

| 字段 | 要求 |
| --- | --- |
| `schemaVersion` | 必须是 `1` |
| `id` | 1–100 字节，ASCII 字母、数字、`.`、`-`、`_` |
| `name` | 非空，最多 120 字节，不含控制字符 |
| `version` | 数字 `major.minor.patch`，最多 32 字节 |
| `description` | 可省略或为空；非空时最多 2,048 字节，不含控制字符 |
| `contributes.material.source` | `native`、`wallpaper`、`toolbar` 或 `backgroundPresets` |
| `contributes.material.style` | 仅 `toolbar` 使用且必填 |
| `contributes.material.colorPresets` | `native` 和 `wallpaper` 可选，`backgroundPresets` 至少一项，`toolbar` 不接受预设 |

整个包最多 16 KiB；顶层、`contributes` 和 `material` 必须为 JSON object。未知字段、重复字段和其他贡献点均拒绝，包括 `script`、`shader`、`permissions`、`capabilities`、`sidebar`、`palettes`、`enabled` 和 `bundled`。安装状态属于宿主 Registry，不能写进包清单。

最多安装 16 个材质包，材质 Registry 最多 256 KiB。相同 ID 的手动安装会替换该包，包括版本或来源更新，成功后默认启用。`native`、`wallpaper` 和 `toolbar` 各自只允许一个启用的提供方。若发生冲突，整次安装或替换失败，原包与启用状态保持不变。请先停用错误中列出的提供方。多个 `backgroundPresets` 包可以同时启用。批量启用只处理选中的包，不自动升级或停用冲突包。

## 停用、卸载与迁移

停用或卸载正在使用的窗口来源后，宿主撤销实际原生材质或取消壁纸折射工作，并释放折射图像缓存和纹理。窗口自身保留原 GlassState 的固定 64 KiB 状态账本。普通壁纸仍由用户的壁纸设置管理。

`enableLiquidGlass`、`liquidGlassSource`、`liquidGlassRange`、`transparency` 和 `liquidGlassAutoContrast` 保持原值。重新启用来源即可继续使用这些参数。

没有启用窗口材质时，外观页和设置搜索隐藏「表面材质」。仅启用工具栏样式或独立色卡时也一样。若上次选择的来源已停用，仍有其他来源可用，页面只提供可用来源供选择，不会自动替换。只有所选来源已启用时，背景编辑器才显示不透明度滑杆、「不透明」「全透明」及插件预设。隐藏这些选项时仍可选色，既有 alpha 值保留。

旧版 schema 1 原生包仍能使用。旧壁纸包缺少服务绑定，保留偏好并等待升级。请在「官方提供」更新至 2.0.0 并审阅相应组件，或导入带有明确 `surfaceField` 的本地新版和对应组件。只停用计算组件也会撤回依赖它的来源、控件、搜索结果和绘制任务。

旧设置没有 `materialPlugins` 时读取为空库，即使旧 `enableLiquidGlass` 为 `true` 也不会隐式安装或启用。全新配置不安装或启用任何材质插件。需要玻璃工具栏时，请按[上面的步骤](#试用两种工具栏)主动安装。升级应用会保留原来的启停选择。工作台仅保存已有材质偏好，不携带包或启用状态，恢复旧工作台仍需通过当前安装 gate。

设置导入可以迁移材质库，但所有包都会重新标记为本地来源。官方标记仅来自宿主的官方安装入口，不是材质能力或系统权限。导入同样验证字段、数量、冲突和大小。

## 实现入口与验收

Core `material_plugins` 模块定义 `MaterialPackage`、`MaterialRegistry` 和 `MaterialSource`。`has_window_material()` 决定是否显示窗口材质区域，`is_source_enabled(source)` 决定来源按钮，`selected_window_enabled(settings)` 判断当前来源是否可用。`selected_color_presets(settings)` 返回 `None` 时隐藏背景不透明度控件，返回空列表时仍提供基础按钮。`toolbar_style()` 独立返回工具栏样式。持久化沿用 `Settings.materialPlugins` 和现有 Store CAS。

GPUI 的 `glass_decision()`、系统偏好观察和壁纸折射调度消费同一启用 gate。安装、替换、停用、卸载与工作台恢复后，原有渲染 owner 继续处理取消、迟到结果和资源回收。

定向回归入口：

```text
cargo test -p aether-core --test material_plugins --locked
cargo test -p aether-gpui --lib material_provider_must_be_installed_and_enabled_before_real_decision_can_request_glass --locked
AETHER_UI_SCENARIO=plugin-materials
AETHER_UI_SCENARIO=plugin-materials-reload
AETHER_UI_SCENARIO=material-slots
AETHER_UI_SCENARIO=material-slots-reload
AETHER_UI_SCENARIO=appearance-color-editor
AETHER_UI_SCENARIO=wallpaper-panel
```

UI 场景必须沿既有 `--ui-smoke` 隔离 profile 工具运行，设置 `AETHER_GPUI_DATA_DIR`，重启场景复用第一轮 profile；可用 `AETHER_UI_POLISH_CAPTURE_DIR` 保存实际 Window 截图。旧 `liquid-glass-port`、`appearance-transparency` 与 `settings-controls` 场景会显式安装材质 fixture，普通场景不被注入材质包。

内部 decision、真实 GPUI 画面与 OS 窗口合成是不同证据。native 不支持时应验证回退原因，不能把测试输入中的 `native_supported` 代替系统支持或外部 AX 权限。
