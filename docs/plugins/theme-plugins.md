# 声明式主题包

主题配色使用 UTF-8 JSON 格式。当前应用只提供国风雅色这一款主题插件；第三方主题包安装、旧主题启用和其他主题 UI 均已关闭。Core 仍保留 JSON parser 和 Registry 兼容，以便读取、导出既有设置数据。

当前应用只开放[国风雅色](../../plugins/themes/chinese-elegance.json) `1.1.0`：在“插件 → 官方插件 → 国风雅色”安装，再到“外观 → 更多配色 → 国风雅色”选择。更多配色默认显示；没有可用主题时提示“开启相关主题插件可展示内容”。安装不会自动切换当前配色。每组第一个色样是浅深模式共同使用的主背景，另外两色只作点缀；完整角色映射只使用这三色及黑白，不派生其它色调。旧中国色设置可随设置文件读写并保留，但不会打包、提供插件导入入口、显示或应用。

| 配色 | 三色色样 |
| --- | --- |
| 花白 · 墨灰 · 石板色 | `#BFC9CE`、`#718391`、`#36434A` |
| 竹青 · 绿灰 · 天球 | `#789262`、`#2F4941`、`#DDDAC4` |
| 亮金 · 棕红 · 碧城 | `#FBDC92`、`#944523`、`#0D4D76` |
| 天球 · 竹青 · 长春花蓝 | `#DDDAC4`、`#789262`、`#53589A` |
| 茶白 · 绿灰 · 青磁 | `#F3F9F1`、`#2F4941`、`#69B0AC` |
| 苹果金 · 石竹紫 · 茶褐 | `#CAB49F`、`#61101C`、`#5A3D21` |
| 蓝山 · 伪装沙 · 草莓红 | `#435F87`、`#E5D4C8`、`#E36D47` |
| 扶光 · 莫兰迪灰 · 草朱红 | `#EABD9D`、`#7E8283`、`#F5E8E3` |
| 褐色 · 肌色 · 蛋壳黄 | `#6A4E23`、`#FCE2C4`、`#EFBC83` |
| 星蓝 · 鱼肚白 · 莫兰迪绿 | `#2B5A6C`、`#F7EAE2`、`#9CA38E` |

三色值按参考图可辨认色号保存；伪装沙、莫兰迪灰和鱼肚白采用 RGB 标注对应的 HEX，分别为 `#E5D4C8`、`#7E8283`、`#F7EAE2`。参考图本身的颜色管理和缩放会改变取样值，包不对截图像素作重复校色。

旧[中国色](../../plugins/themes/chinese-colors.json) `0.4.1` JSON 与 Core parser 仅用于兼容现存设置及迁移验证；当前应用不将它打包，也不提供安装、启用或配色选择入口。新主题仍沿用 `ThemePackage` / `ThemeRegistry` 格式，但产品运行入口只允许国风雅色。下文关于旧主题字段的记录解释兼容格式，不表示那些主题当前可用。

六组按参考图从左到右、从上到下排列：

| 配色 | 五色色样 |
| --- | --- |
| 海盐月石 | `#E0D7C7`、`#BE9F89`、`#98C3C7`、`#5399A0`、`#1B2A31` |
| 银灰麦金 | `#D6D2D0`、`#AFA59B`、`#70715F`、`#E4C04E`、`#CD9409` |
| 藏紫森金 | `#F8C662`、`#595082`、`#2C263F`、`#41644A`、`#213722` |
| 橄榄玫瑰 | `#414C39`、`#9EA98D`、`#EEE8DA`、`#C7A19B`、`#896059` |
| 暮紫兰影 | `#1C172A`、`#654B7B`、`#AC78CB`、`#BF7AB6`、`#AAB1AD` |
| 苔绿鸢尾 | `#658851`、`#1A2E12`、`#D2D5DE`、`#A87CC7`、`#7F89E9` |

参考图存在 HEX 与 RGB 标注不一致：Moonstone、Gunmetal、Dim Gray、Cyber Grape、暮紫组 African Violet 和 Axolotl 采用与色块一致的 RGB 标注，其余采用可辨认的 HEX。浅深界面的文字、留白与悬停色按可读性分配或调节，色样条始终显示以上原始五色。

<spec-entry category="arch" keywords="theme,inspiration,base-tone,roles" date="2026-12-08" source="用户对build35配色的实看反馈与原始六组参考图；plugins/themes/chinese-colors.json；crates/aether-gpui/src/theme/inspiration_tests.rs">

`0.4.1` 按参考图的底色关系分配界面面积；`surfaceSeed` 与主底色保持同一色系，让工具栏、设置卡片和根背景一致。正文使用可读的深浅中性色，强调色集中在操作和选中态。

| 配色 | 主底色（浅色／深色） | 浅色内容区 | 强调与选中 |
| --- | --- | --- | --- |
| 海盐月石 | 青蓝／枪灰蓝 | 骨白 | 月石青与浅蓝，砂褐作小面积辅助 |
| 银灰麦金 | 暖银灰／烟灰 | 浅暖灰 | 麦金与金黄 |
| 藏紫森金 | 浅森绿／深森绿 | 淡绿 | 紫色选中面配金色文字，金色操作强调 |
| 橄榄玫瑰 | 鼠尾草绿／深橄榄 | 暖象牙白 | 灰粉选中，陶土色辅助 |
| 暮紫兰影 | 兰紫／葡萄黑紫 | 浅紫 | 兰紫与淡玫紫，银灰次级文字 |
| 苔绿鸢尾 | 苔绿／丛林深绿 | 冷银灰 | 鸢尾蓝选中，紫罗兰辅助 |

</spec-entry>

## 主题包格式示例

以下 JSON 展示 Core parser 仍接受的基础主题包格式。它用于解释数据格式和兼容既有包；当前应用没有第三方主题安装入口，不能通过“我的插件”导入此示例。

把下面内容保存为 `my-colors.json`，将 `id` 改为自己的稳定命名空间，并为每种颜色指定稳定 `id`：

```json
{
  "schemaVersion": 1,
  "id": "example.my-colors",
  "name": "我的配色",
  "version": "0.1.0",
  "description": "为阅读与整理文件准备的主色。",
  "contributes": {
    "palettes": [
      { "id": "teal", "name": "青绿", "seed": "#168A82", "category": "traditional" },
      { "id": "rose-teal", "name": "玫瑰 · 青绿", "seed": "#B86172", "surfaceSeed": "#168A82", "category": "contrast" }
    ]
  }
}
```

当前应用只显示并允许安装随包的国风雅色。第三方包、旧主题和其配色卡片不会出现在 UI；既有旧主题记录仍保留在设置数据中，但不会应用。产品侧校验还拒绝通过文件安装入口新增不支持的主题包。

<spec-entry category="arch" keywords="theme,palettes,visibility,settings" date="2026-12-08" source="crates/aether-core/src/settings.rs；crates/aether-core/src/workbench.rs；crates/aether-gpui/src/views/settings/appearance.rs">
`showMorePalettes` 默认是 `true`。没有可用配色时，外观页显示“开启相关主题插件可展示内容”；关闭开关只隐藏配色卡片，不影响当前主题或已保存数据。开关位于插件页，也可通过设置搜索定位；沿 Settings CAS、多窗口同步、公开导入导出和工作台快照保存。缺少该字段的旧 profile 也采用默认显示行为。
</spec-entry>

修改颜色后增加 `version`，再次安装该 JSON。保留已有 palette ID，保存过的工作台就可以继续引用它。停用或卸载当前主题会立即退出该主题，恢复基础主色；重新启用不会自动恢复之前的选择。

## JSON 合同和限额

<spec-entry category="arch" keywords="plugins,theme,json,schema,palettes,bounds" date="2026-12-06" source="crates/aether-core/src/theme_plugins.rs；plugins/themes/chinese-colors.json">

主题使用独立 `ThemePackage` 合同。`schemaVersion` 必须为 `1`；`id`、`name`、`version` 和 `contributes.palettes` 必填，`description` 可省略。包、贡献和 palette 都拒绝未知字段与重复 JSON 字段。palette 包含 `id`、`name`、`seed`，以及可选的 `category`、`surfaceSeed` 和按类别要求的 `colors`；两种 seed 都必须为 7 字符的 `#RRGGBB`，十六进制字母不区分大小写，不接受 alpha 通道或命名颜色。

- `category` 接受 `traditional`、`contrast`、`inspiration`，省略时为 `traditional`，兼容旧版 JSON。
- `traditional` 使用单一 seed，不接受 `surfaceSeed`；`contrast` 和 `inspiration` 必须提供与主 seed 不同的 `surfaceSeed`。
- 非精确撞色的阅读表面来自 `surfaceSeed`，强调、选中和图标角色来自 `seed`；明暗预览和实际应用共用同一个合成器。

- 一个 JSON 包至多 256 KiB，由 `ThemePackage::parse` 在反序列化前检查；直接构造的包也必须通过 `validate`。
- 一个包提供 `1..=128` 个 palette，同包的 palette ID 不得重复。
- 包 ID 和 palette ID 为 `1..=100` 个 ASCII 字母、数字、点、横线或下划线。
- 包名和颜色名为非空、无控制字符的文本，至多 120 个 UTF-8 字节；非空描述至多 2048 字节且无控制字符。
- 版本为至多 32 字符的三段数字 `major.minor.patch`。
- Core Registry 格式最多保存 16 个主题包，至多 1 MiB；包 ID 不得重复。当前应用 UI 只开放国风雅色。

此合同只声明主题配色。侧栏 `schemaVersion: 1` 包的 `contributes.sidebar` 和代码插件的 `manifestVersion`、`capabilities`、`commands` 等字段均不属于主题格式，不能混入主题 JSON。主题内容也不能包含 `enabled`、`bundled`、脚本或任意设置覆盖项。

</spec-entry>

<spec-entry category="arch" keywords="theme,inspiration,colors,swatches,compatibility" date="2026-12-08" source="crates/aether-core/src/theme_plugins/colors.rs；crates/aether-gpui/src/theme/plugin.rs；crates/aether-core/tests/inspiration_themes.rs">

`inspiration` 必须携带 `colors`；旧两类不能携带它。`colors.swatches` 是 3—5 个 `#RRGGBB` 字符串，既有五色包保持兼容；`colors.light` 与 `colors.dark` 是非空颜色映射，只能使用原有 15 个颜色角色键，所有值均为 `#RRGGBB`。不接受 alpha、命名颜色或其他偏好键。可用键为 `colorIcon`、`colorSelectedFg`、`colorSelectedBg`、`colorHoverFg`、`colorHoverBg`、`colorPanelBg`、`colorTextPrimary`、`colorTextSecondary`、`colorBorder`、`colorDivider`、`colorShadow`、`colorActiveIconBg`、`colorTagSelected`、`colorSearchBg`、`colorAppBg`。

非精确色板按包内角色作为默认值，用户细节色优先；未提供的角色沿两个 seed 的既有合成规则。`colors.exact: true` 则要求明暗模式都提供全部 15 个角色，所有值只能来自自身色样或黑白，且 `colorAppBg`、`colorPanelBg` 和 `colorSearchBg` 都必须使用第一色。精确色板完整覆盖 Material 角色，覆盖已保存的细节色，但不删除这些用户设置；停用或退出该色板后，旧设置仍在。精确映射不会从色样外派生新色调。

</spec-entry>

## 基础主色、包来源和更新

<spec-entry category="arch" keywords="theme,settings,cas,source,activation,update" date="2026-12-06" source="crates/aether-core/src/theme_plugins.rs；crates/aether-core/src/settings.rs">

`Settings.themePlugins` 保存已安装包、每包的 `enabled` / `bundled` 状态及当前 `{pluginId, paletteId}` 引用，沿用已有 Settings revision 和 CAS 保存路径。主题库没有另一张持久化表。当前有效 seed 和可选背景种子来自已安装且已启用的 `active_palette()`；没有当前主题时使用 `Settings.accentColor` 与可选的 `Settings.surfaceSeed`。活动传统色明确使用单种子，不会回落到基础设置里保存的背景种子。自定义配色列表只保存可选方案，不能决定当前活动状态。

`Settings::select_theme_palette` 选择主题并清除旧的 15 项细节颜色覆盖，不重写基础 `accentColor` 或 `surfaceSeed`。停用或卸载主题清除当前引用，基础颜色自然恢复。用户调用 `Settings::set("accentColor", ...)` 明确选择基础主色时，在颜色验证成功后同时清除主题引用、基础背景种子和旧细节覆盖；同值选择也应用整套基础色。非精确主题后续的细节色覆盖继续优先；精确色板覆盖其显示值，但保留原设置。切换明暗模式、启停插件和恢复工作台不清除细节。基础单色按钮只在有效主色相同且没有有效背景种子时显示选中。设置导入先统一规范化文档，因此可以同时恢复基础颜色、背景种子和当前主题。

`bundled` 来源由宿主可信安装入口传入，不读取主题文件中的身份声明。本地安装或同 ID 本地替换记录为本地来源；设置导入将所有导入主题的 `bundled` 归零，不能通过 JSON 把主题伪装成随包资源。普通设置保存和重启保留可信安装来源。

同 ID 更新默认启用，并用本次安装入口的来源替换旧来源。当前 palette ID 在新版本中仍存在时继续使用新版色值；如果该 ID 已删除，清除当前主题并恢复基础主色。校验失败的安装和更新不改变已有包库或当前选择。插件页“启用所选／禁用所选”只处理勾选包，重新开启不自动恢复已清除的色板选择。

随附版本与已安装版本不同时，官方页明确显示可安装的随附版本，必须由用户点击安装；不会静默更新旧版 `0.1.0`。基础强调色和高级覆盖保留。将撞色保存为自定义配色时，当前模式的 15 项实际颜色存入已有 `colors` 快照，同时保存有效 `accentColor` 和可选 `surfaceSeed`。再次应用时先退出活动主题、清除缺失的颜色覆盖，再写入保存的背景种子。两个种子还原其余全部 Scheme 角色，包括菜单使用的 `SURFACE_CONTAINER_LOW`，因此缺包时也能恢复保存模式下的完整配色。15 项颜色快照仍固定于保存时的明暗外观。

基础设置与 `customColorPalettes` 项的 `surfaceSeed` 都是可选 `#RRGGBB`，允许缺省或 `null`，不接受 alpha、命名颜色或其他类型；公开导入和普通设置保存使用同一验证。旧版自定义配色缺少该字段时继续作为单种子方案，选择它会清除先前背景种子。配色选中状态同时比较有效主色、背景种子和全部 15 项覆盖。

公开备份或旧版设置导入源显式包含 `accentColor`、但缺少 `surfaceSeed` 时，审阅预览会清除当前背景种子，以便恢复单种子配色；显式携带的背景种子按原值恢复。仅导入字体等不含 `accentColor` 的部分设置时，保留当前背景种子。此规范化仍受原导入审阅、排除设置与 Settings CAS 合同约束。

</spec-entry>

## 工作台如何分享主题选择

<spec-entry category="arch" keywords="workbench,theme,snapshot,missing-plugin,fallback" date="2026-12-06" source="crates/aether-core/src/workbench.rs；crates/aether-core/tests/theme_plugins.rs">

工作台的可选 `theme` 字段保存当前主题引用与当时的回退颜色：

```json
{
  "pluginId": "official.chinese-elegance",
  "paletteId": "star-sage",
  "seed": "#9CA38E"
}
```

应用工作台时，先恢复工作台的基础偏好。如果对应包已安装、已启用且仍提供该 palette，则选择当前安装版本的完整配色；缺包、停用或 palette 已删除时，`missing_plugins` 记录包 ID，并仅将旧合同保存的 seed 用作基础 `accentColor`，同时清除基础背景种子。这个过程不会安装包、启用包或改写包库。补齐依赖后重新应用工作台，即可恢复主题引用。

内置默认工作台和不含 `surfaceSeed` 的旧工作台会清除之前的基础背景种子；不含 `theme` 时也清除当前主题引用，保留安装库及每包启用状态。新工作台可在已有 `settings` 快照中保存基础 `surfaceSeed`；可选 `theme` 的旧合同继续只携带主题引用和主色回退 seed，不携带包内容或随包来源。

</spec-entry>

## 修改后验证

JSON 主题数据可在仓库外编辑，但当前应用只开放国风雅色，不提供第三方主题安装、启停或色卡选择 UI。改动随包主题时，先检查 JSON 字段、唯一 ID、色样与明暗角色，再运行 parser/Core 测试和对应的国风雅色 UI 验收。

维护 Core 合同时运行：

```sh
cargo test -p aether-core --locked --test theme_plugins --test inspiration_themes --test theme_surface_settings --test workbench_profiles
cargo test -p aether-gpui --lib --locked
cargo clippy -p aether-core --all-targets --locked -- -D warnings
```

测试包含公开 JSON 解析、原两类各 12 款与冻结快照相等、6 款灵感配色与受限颜色映射、旧包兼容、分类和背景 seed 校验、输入限额、启停卸载、设置 CAS 和导入来源、显式基础色选择，以及有包、缺包、停用、缺 palette 和旧工作台的恢复。GPUI 测试逐项比较 12 款撞色和 6 款灵感配色在浅深两种模式下保存、持久化、缺包恢复前后的全部 `ColorRole::ALL`，并检查活动传统色优先、文字对比与用户细调优先。真实 Window 场景还检查入口显隐、30 张停用卡片、六组色样像素、预览和应用、显式旧版更新、自定义配色完整 Scheme 与独立进程重启。
