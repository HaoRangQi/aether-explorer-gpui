# 表面材质插件

在「设置 → 插件 → 官方提供」分别安装「原生玻璃」或「壁纸折射」，安装后默认启用。随后进入「设置 → 外观 → 表面材质」，打开 `Liquid Glass`，再选择已安装且启用的来源。启用插件会开放材质能力，`Liquid Glass` 总开关仍由用户控制。

原生玻璃使用宿主已有的系统原生材质。系统不支持、减少透明度或高对比度开启时，沿用实体表面的回退。壁纸折射使用现有壁纸渲染管线，需要先在「壁纸与背景」选择图片；折射范围、表面不透明度和文字对比度仍由外观设置控制。

「壁纸与背景」中的「启用壁纸」可单独关闭普通壁纸和壁纸折射，保留已选图片、模糊度及玻璃参数；重新打开即可恢复。关闭期间仍可选择另一张图片，显示状态保持关闭。「移除壁纸」才会清空图片。原生玻璃独立于壁纸开关。

两个来源可以同时启用，`liquidGlassSource` 只选择一个实际材质。同一来源的两个插件不能同时启用：错误会指出当前 provider ID，请先停用该插件，再启用另一个。

选择壁纸后，普通模式的文件区默认显示连续壁纸。模糊为 0 时，原图以 100% 强度显示，没有默认主题底色；模糊越高，图像越柔和，主题底色越明显。开启壁纸折射时，「表面不透明度」控制玻璃底色上限，实际默认强度为上限 × 模糊度：模糊 50% 且上限 100% 时为 50%，上限 50% 时为 25%。单独设置「面板背景」后，该颜色自己的 alpha 优先；清除这项细节颜色即可恢复默认规则。六位颜色完全不透明，八位颜色的后两位控制 alpha。

根背景的壁纸强度从模糊 0 时的 100% 连续降至模糊 100% 时的 18%，保留轮廓，剩余比例由主题底色补足。图片缓存最长边为 2048 像素，折射按 1× 绘制，大窗口或高分辨率屏幕仍会损失细节。自动文字对比度是显式选项，开启后可能增加底色；系统减少透明度或高对比度优先，使用实体表面。

## 不写代码也能制作材质包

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

若要声明壁纸折射，将 `source` 改为 `wallpaper`，并使用自己的 `id`。该包选择宿主已有的材质实现，不上传 shader，也不获得系统、文件或脚本执行权限。

公开官方源文件是 `plugins/materials/native-glass.json` 和 `plugins/materials/wallpaper-refraction.json`，macOS 应用包同时提供 `Contents/Resources/Plugins/Materials/` 中的两份 JSON。宿主以构建时相同的公开 JSON 提供官方安装项；修改包内文件不会注入新的执行代码。

## schema 1 边界

| 字段 | 要求 |
| --- | --- |
| `schemaVersion` | 必须是 `1` |
| `id` | 1–100 字节，ASCII 字母、数字、`.`、`-`、`_` |
| `name` | 非空，最多 120 字节，不含控制字符 |
| `version` | 数字 `major.minor.patch`，最多 32 字节 |
| `description` | 可省略或为空；非空时最多 2,048 字节，不含控制字符 |
| `contributes.material.source` | 只能是 `native` 或 `wallpaper` |

整个包最多 16 KiB；顶层、`contributes` 和 `material` 必须为 JSON object。未知字段、重复字段和其他贡献点均拒绝，包括 `script`、`shader`、`permissions`、`capabilities`、`sidebar`、`palettes`、`enabled` 和 `bundled`。安装状态属于宿主 Registry，不能写进包清单。

最多安装 16 个材质包，材质 Registry 最多 256 KiB。相同 ID 的手动安装会替换该包，包括版本或来源更新，成功后默认启用；若新来源已有其他启用的 provider，整次安装／替换原子拒绝，保留原包与启用状态。请先停用错误中列明的 provider，再安装。没有自动更新或自动停用冲突 provider 的行为。官方页勾选材质包后可批量开启或关闭所选包，第三方材质保持原状态。

## 停用、卸载与迁移

停用或卸载正在使用的 provider 后，宿主撤销实际原生材质或取消壁纸折射工作，并释放折射图像缓存和纹理。窗口自身保留原 GlassState 的固定 64 KiB 状态账本；正常的壁纸背景仍由用户的壁纸设置管理。

`enableLiquidGlass`、`liquidGlassSource`、`liquidGlassRange`、`transparency` 和 `liquidGlassAutoContrast` 的偏好保持原值。之后重新安装并启用来源时可继续使用这些参数。未安装任何材质包时，外观页隐藏表面材质区域；已停用来源的按钮不可选。高级颜色的「透明玻璃」预设仅在当前来源已有启用 provider 时出现，普通不透明、全透明和颜色 alpha 编辑继续可用。

旧设置没有 `materialPlugins` 时读取为空库，即使旧 `enableLiquidGlass` 为 `true` 也不会隐式安装或启用。工作台仅保存已有材质偏好，不携带包或启用状态，恢复旧工作台仍需通过当前安装 gate。

设置导入可以迁移材质库，但所有包都会重新标记为本地来源。官方标记仅来自宿主的官方安装入口，不是材质能力或系统权限。导入同样验证字段、数量、冲突和大小。

## 实现入口与验收

Core `material_plugins` 模块定义 `MaterialPackage`、`MaterialRegistry` 和 `MaterialSource`。`MaterialRegistry::has_installed()` 控制整个材质区域；`is_source_installed(source)` 控制来源是否出现；`is_source_enabled(source)` 控制实际使用。持久化沿用 `Settings.materialPlugins` 和现有 Store CAS，没有新增数据库或插件宿主。

GPUI 的 `glass_decision()`、系统偏好观察和壁纸折射调度消费同一启用 gate。安装、替换、停用、卸载与工作台恢复后，原有渲染 owner 继续处理取消、迟到结果和资源回收。

定向回归入口：

```text
cargo test -p aether-core --test material_plugins --locked
cargo test -p aether-gpui --lib material_provider_must_be_installed_and_enabled_before_real_decision_can_request_glass --locked
AETHER_UI_SCENARIO=plugin-materials
AETHER_UI_SCENARIO=plugin-materials-reload
AETHER_UI_SCENARIO=wallpaper-panel
```

UI 场景必须沿既有 `--ui-smoke` 隔离 profile 工具运行，设置 `AETHER_GPUI_DATA_DIR`，重启场景复用第一轮 profile；可用 `AETHER_UI_POLISH_CAPTURE_DIR` 保存实际 Window 截图。旧 `liquid-glass-port`、`appearance-transparency` 与 `settings-controls` 场景会显式安装材质 fixture，普通场景不被注入材质包。

内部 decision、真实 GPUI 画面与 OS 窗口合成是不同证据。native 不支持时应验证回退原因，不能把测试输入中的 `native_supported` 代替系统支持或外部 AX 权限。
