# 文件图标插件

在“设置 → 外观 → 图标”选择图标。**默认图标**是始终可用的内置项；在“设置 → 插件 → 文件图标”安装并启用“轻彩”后，外观设置增加 **图标－轻彩** 选项。安装和启用不改变当前选择；禁用或卸载活动插件会恢复默认图标。照片、视频和应用的真实缩略图继续优先显示；七色标签圆点与文件夹标签着色保留。

官方[轻彩包](../../plugins/icons/soft-color.json)随 macOS 应用放在 `Contents/Resources/Plugins/Icons/`。默认图标不在插件目录中，不参与安装、卸载和批量启停。官方包只能禁用，第三方包可以卸载。更新同 ID 包保持选择和启停状态，非法更新不会替换原包。官方行出现“安装随附版本”时，点击才应用随应用分发的版本。

## 安装琥珀 · 黄文件夹

在“设置 → 插件 → 我的插件 → 安装插件…”选择 [amber.json](../../examples/icons/amber.json)，然后在“设置 → 外观 → 图标”选“琥珀 · 黄文件夹”。它提供 19 种图标：文件夹用暖黄色，文件用折角白纸和彩色扩展名。可与[视窗 · Win 11](../../examples/skins/win11.json) 搭配，也可以单独使用。只想改文件夹颜色时不必换皮肤，修改 `icons.folder.svg` 后同步更新 `folderTints` 中的原色。

## 安装岚彩

[岚彩 1.0.0](../../plugins/icons/lan-color.json)是独立 JSON 图标包：紫色层叠文件夹，彩色圆角字签，白色扩展名居中。DMG、PDF、MD、XLSX、ZIP、DOCX、JSON、MOV 等使用实际文件扩展名；覆盖全部 19 个角色，文件夹有颜色标签时仍会换色。可搭配原版或暮岚皮肤，不改变结构或主题配色。

1. 在“设置 → 插件 → 我的插件 → 安装插件…”中选择 `lan-color.json`。
2. 在“设置 → 外观 → 图标”中选择“岚彩”。

岚彩需要支持 `badgePosition` 的新版宿主（2026-12-29 开发分支起）；公开社区 build 5 和此前启动的旧预览不支持。它不加入官方随附目录，按本地插件安装，可禁用、卸载；两种操作都会在活动时恢复默认图标。

照片、视频的真实缩略图继续优先；没有真实预览时使用所选图标，而不是用系统通用文件图标覆盖。应用仍可显示自己的原生图标。

## 从完整包开始修改

复制 `soft-color.json`，修改 `id` 为自己的名字空间、名称和版本，编辑 `contributes.fileIcons.icons` 的 SVG，再通过“我的插件 → 安装插件…”导入 JSON。无需编译 Component，也不执行包内代码。下面是单个角色的数据结构，完整包必须保留 19 个角色：

```json
{
  "svg": "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 64 64\"><rect x=\"12\" y=\"7\" width=\"40\" height=\"50\" rx=\"5\" fill=\"#edf3fc\" stroke=\"#4479bc\" stroke-width=\"2\"/></svg>",
  "extensionBadge": false
}
```

固定角色为 `folder`、`document`、`presentation`、`spreadsheet`、`apk`、`installer`、`disk-image`、`ebook`、`design`、`pdf`、`archive`、`json`、`image`、`video`、`audio`、`application`、`code`、`text`、`generic`。扩展名到角色的映射由宿主统一负责；`.app` 目录使用应用角色，其余目录使用文件夹角色。

`extensionBadge: true` 由宿主叠加白色实际扩展名，最多 5 个字符；无扩展名使用类型回退名称或 `FILE`。图标可声明 `badgePosition`：

- 缺省或 `bottom`：沿用顶部 61%、高度 25% 的底部区域，原版和轻彩不变。
- `center`：使用顶部 28%、高度 44% 的居中区域；字体随 3／4／5 个字符分档缩小，适合岚彩这样的整块字签。

需要在 SVG 对应位置绘制有足够对比度的底色。推荐 `viewBox="0 0 64 64"`，并检查 16、24、40、80 px 的清晰度。`badgePosition` 不改变没有启用 `extensionBadge` 的图标；未知值和错误类型会拒绝整个包。缺省 `bottom` 在序列化时省略，旧包不会因保存设置而增加新字段。使用 `center` 的新包不能导入尚不支持该字段的旧宿主。

`folderTints` 把文件夹 SVG 的原色映射到“与白色混合的比例”，例如 `{"#c8a25c":0,"#e6c781":0.28,"#f5e7bd":0.68}`。当目录有内置颜色标签时，0 使用标签原色，1 为白色；无标签保持 SVG 本色。宿主同时替换颜色，最多 8 个原色。多个标签按固定七色顺序确定文件夹主色；各标签圆点仍完整显示。

## 静态 SVG 合同

包使用 `schemaVersion: 1` 和 `major.minor.patch` 版本。仅支持静态 `svg`、`g`、`path`、`rect`、`circle`、`ellipse`、`line`、`polyline`、`polygon`，使用十六进制六位颜色或 `none`、几何参数、描边和透明度。根节点必须有正尺寸 `viewBox`。不支持 CSS、脚本、字体文本、渐变、外部图片／资源引用、实体或动画。导出时请将文字转为路径并展开变换。

每张 SVG 最大 32 KiB、512 个节点、16 层嵌套；单包最大 512 KiB；最多安装 16 个包，注册表最大 2 MiB。JSON 必须使用对象，拒绝未知字段、缺失角色与重复注册 ID。

图标偏好由 `Settings.iconPlugins` 通过原有 Store CAS 保存和广播，`active: null` 表示默认图标。外部设置导入不能保留 `bundled` 来源。工作台只记录 `icons` 包 ID；恢复工作台不会安装或启用缺失依赖，不可用时恢复默认并报告包 ID。旧工作台不含该字段时使用默认。build 38 的 `official.icons-original` 注册项读取时被移除，其选择与工作台引用映射为默认；读取不改写原设置，保留其他包及状态。该 ID 保留给内置资源，不能作为插件重新安装。

## 维护官方资源

[构建脚本](../../scripts/build-icon-packages.py)从原 SVG 生成 [Core 内置资源](../../crates/aether-core/src/icon_plugins/default.json)，从原创几何生成轻彩和岚彩插件。执行 `python3 scripts/build-icon-packages.py` 更新 JSON，再执行 `python3 scripts/build-icon-packages.py --check` 核对。原版源文件保留在 `crates/aether-gpui/src/views/appearance/assets/`；回归测试核对每个角色的原始字节和徽标语义。岚彩的原生离线验收入口为 `python3 -B scripts/check_plugin_ui.py --icon-package plugins/icons/lan-color.json --output target/lan-icons-final`，输出目录必须尚不存在。
