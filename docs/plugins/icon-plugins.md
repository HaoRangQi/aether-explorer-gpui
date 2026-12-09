# 文件图标插件

在“设置 → 外观 → 图标”选择图标。**默认图标**是始终可用的内置项；在“设置 → 插件 → 文件图标”安装并启用“轻彩”后，外观设置增加 **图标－轻彩** 选项。安装和启用不改变当前选择；禁用或卸载活动插件会恢复默认图标。照片、视频和应用的真实缩略图继续优先显示；七色标签圆点与文件夹标签着色保留。

官方[轻彩包](../../plugins/icons/soft-color.json)随 macOS 应用放在 `Contents/Resources/Plugins/Icons/`。默认图标不在插件目录中，不参与安装、卸载和批量启停。官方包只能禁用，第三方包可以卸载。更新同 ID 包保持选择和启停状态，非法更新不会替换原包。官方行出现“安装随附版本”时，点击才应用随应用分发的版本。

## 从完整包开始修改

复制 `soft-color.json`，修改 `id` 为自己的名字空间、名称和版本，编辑 `contributes.fileIcons.icons` 的 SVG，再通过“我的插件 → 安装插件…”导入 JSON。无需编译 Component，也不执行包内代码。下面是单个角色的数据结构，完整包必须保留 19 个角色：

```json
{
  "svg": "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 64 64\"><rect x=\"12\" y=\"7\" width=\"40\" height=\"50\" rx=\"5\" fill=\"#edf3fc\" stroke=\"#4479bc\" stroke-width=\"2\"/></svg>",
  "extensionBadge": false
}
```

固定角色为 `folder`、`document`、`presentation`、`spreadsheet`、`apk`、`installer`、`disk-image`、`ebook`、`design`、`pdf`、`archive`、`json`、`image`、`video`、`audio`、`application`、`code`、`text`、`generic`。扩展名到角色的映射由宿主统一负责；`.app` 目录使用应用角色，其余目录使用文件夹角色。

`extensionBadge: true` 会在图标宽度居中、顶部 61%、高度 25% 的区域叠加白色扩展名，最多 5 个字符。需要自行在 SVG 的对应位置绘制有足够对比度的色带。推荐 `viewBox="0 0 64 64"`，并检查 16、24、40、80 px 的清晰度。

`folderTints` 把文件夹 SVG 的原色映射到“与白色混合的比例”，例如 `{"#c8a25c":0,"#e6c781":0.28,"#f5e7bd":0.68}`。当目录有内置颜色标签时，0 使用标签原色，1 为白色；无标签保持 SVG 本色。宿主同时替换颜色，最多 8 个原色。多个标签按固定七色顺序确定文件夹主色；各标签圆点仍完整显示。

## 静态 SVG 合同

包使用 `schemaVersion: 1` 和 `major.minor.patch` 版本。仅支持静态 `svg`、`g`、`path`、`rect`、`circle`、`ellipse`、`line`、`polyline`、`polygon`，使用十六进制六位颜色或 `none`、几何参数、描边和透明度。根节点必须有正尺寸 `viewBox`。不支持 CSS、脚本、字体文本、渐变、外部图片／资源引用、实体或动画。导出时请将文字转为路径并展开变换。

每张 SVG 最大 32 KiB、512 个节点、16 层嵌套；单包最大 512 KiB；最多安装 16 个包，注册表最大 2 MiB。JSON 必须使用对象，拒绝未知字段、缺失角色与重复注册 ID。

图标偏好由 `Settings.iconPlugins` 通过原有 Store CAS 保存和广播，`active: null` 表示默认图标。外部设置导入不能保留 `bundled` 来源。工作台只记录 `icons` 包 ID；恢复工作台不会安装或启用缺失依赖，不可用时恢复默认并报告包 ID。旧工作台不含该字段时使用默认。build 38 的 `official.icons-original` 注册项读取时被移除，其选择与工作台引用映射为默认；读取不改写原设置，保留其他包及状态。该 ID 保留给内置资源，不能作为插件重新安装。

## 维护官方资源

[构建脚本](../../scripts/build-icon-packages.py)从原 SVG 生成 [Core 内置资源](../../crates/aether-core/src/icon_plugins/default.json)，从原创几何生成轻彩插件。执行 `python3 scripts/build-icon-packages.py` 更新 JSON，再执行 `python3 scripts/build-icon-packages.py --check` 核对。原版源文件保留在 `crates/aether-gpui/src/views/appearance/assets/`；回归测试核对每个角色的原始字节和徽标语义。
