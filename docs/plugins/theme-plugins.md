# 声明式主题包

一个 UTF-8 JSON 文件即可提供一组主题主色。安装主题包、启用后选择其中一种颜色，应用会由这个 seed 生成当前明暗模式的主题。主题包无需 Rust 工具链、Wasm 组件或文件读取权限。

官方[中国色](../../plugins/themes/chinese-colors.json)提供 32 种颜色。前 8 种为胭脂、黛蓝、竹青、缃叶、霁青、紫棠、藕荷和秋香，保留现有名称与色值；其他颜色也在同一 JSON 中维护。开发目录使用 `plugins/themes/chinese-colors.json`，应用随包资源使用 `Resources/Plugins/Themes/chinese-colors.json`。

## 写一个可以安装的主题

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
      { "id": "teal", "name": "青绿", "seed": "#168A82" },
      { "id": "rose", "name": "玫瑰", "seed": "#B86172" }
    ]
  }
}
```

进入“设置 → 插件 → 我的插件 → 安装插件…”，选择此 JSON 文件，检查名称和颜色后启用。新安装的包默认停用；启用后可在插件页或外观页选择“青绿”“玫瑰”，选择颜色才会成为当前主题。此统一安装入口根据 `contributes.palettes` 识别主题包，再按主题合同严格校验。安装同一个包 ID 会更新包内容，安装不同 ID 会增加一个独立包。

修改颜色后增加 `version`，再次安装该 JSON。保留已有 palette ID，保存过的工作台就可以继续引用它。停用或卸载当前主题会立即退出该主题，恢复基础主色；重新启用不会自动恢复之前的选择。

## JSON 合同和限额

<spec-entry category="arch" keywords="plugins,theme,json,schema,palettes,bounds" date="2026-12-06" source="crates/aether-core/src/theme_plugins.rs；plugins/themes/chinese-colors.json">

主题使用独立 `ThemePackage` 合同。`schemaVersion` 必须为 `1`；`id`、`name`、`version` 和 `contributes.palettes` 必填，`description` 可省略。包、贡献和 palette 都拒绝未知字段与重复 JSON 字段。palette 只包含 `id`、`name`、`seed`；`seed` 必须为 7 字符的 `#RRGGBB`，十六进制字母不区分大小写，不接受 alpha 通道或命名颜色。

- 一个 JSON 包至多 256 KiB，由 `ThemePackage::parse` 在反序列化前检查；直接构造的包也必须通过 `validate`。
- 一个包提供 `1..=128` 个 palette，同包的 palette ID 不得重复。
- 包 ID 和 palette ID 为 `1..=100` 个 ASCII 字母、数字、点、横线或下划线。
- 包名和颜色名为非空、无控制字符的文本，至多 120 个 UTF-8 字节；非空描述至多 2048 字节且无控制字符。
- 版本为至多 32 字符的三段数字 `major.minor.patch`。
- 最多安装 16 个主题包，安装后的 registry 至多 1 MiB；包 ID 不得重复。

此合同只声明主题主色。侧栏 `schemaVersion: 1` 包的 `contributes.sidebar` 和代码插件的 `manifestVersion`、`capabilities`、`commands` 等字段均不属于主题格式，不能混入主题 JSON。主题内容也不能包含 `enabled`、`bundled`、脚本或任意设置覆盖项。

</spec-entry>

## 基础主色、包来源和更新

<spec-entry category="arch" keywords="theme,settings,cas,source,activation,update" date="2026-12-06" source="crates/aether-core/src/theme_plugins.rs；crates/aether-core/src/settings.rs">

`Settings.themePlugins` 保存已安装包、每包的 `enabled` / `bundled` 状态及当前 `{pluginId, paletteId}` 引用，沿用已有 Settings revision 和 CAS 保存路径。主题库没有另一张持久化表。当前有效 seed 来自已安装且已启用的 `active_palette()`；没有当前主题时使用 `Settings.accentColor`。

选择主题不会重写基础 `accentColor`。停用、卸载或手动退出主题清除当前引用，基础颜色自然恢复。用户调用 `Settings::set("accentColor", ...)` 明确选择基础主色时，会在颜色验证成功后清除主题引用；同值选择也会退出主题。设置导入先统一规范化文档，因此可以同时恢复基础颜色和当前主题。

`bundled` 来源由宿主可信安装入口传入，不读取主题文件中的身份声明。本地安装或同 ID 本地替换记录为本地来源；设置导入将所有导入主题的 `bundled` 归零，不能通过 JSON 把主题伪装成随包资源。普通设置保存和重启保留可信安装来源。

同 ID 更新保留该包现有启用状态，并用本次安装入口的来源替换旧来源。当前 palette ID 在新版本中仍存在时继续使用新版色值；如果该 ID 已删除，清除当前主题并恢复基础主色。校验失败的安装和更新不改变已有包库或当前选择。

</spec-entry>

## 工作台如何分享主题选择

<spec-entry category="arch" keywords="workbench,theme,snapshot,missing-plugin,fallback" date="2026-12-06" source="crates/aether-core/src/workbench.rs；crates/aether-core/tests/theme_plugins.rs">

工作台的可选 `theme` 字段保存当前主题引用与当时的回退颜色：

```json
{
  "pluginId": "official.chinese-colors",
  "paletteId": "yanzhi",
  "seed": "#C04851"
}
```

应用工作台时，先恢复工作台的基础偏好。如果对应包已安装、已启用且仍提供该 palette，则选择当前安装版本的颜色；缺包、停用或 palette 已删除时，`missing_plugins` 记录包 ID，并将保存的 seed 用作基础 `accentColor`。这个过程不会安装包、启用包或改写包库。补齐依赖后重新应用工作台，即可恢复主题引用。

内置默认工作台和不含 `theme` 的旧工作台会清除当前主题引用，保留安装库及每包启用状态。工作台导出仅携带主题引用和回退 seed，不携带包内容或随包来源。

</spec-entry>

## 修改后验证

JSON 主题可复制到应用仓库外编辑和分发。先安装一个最小包，再验证改名、切色、同 ID 更新、停用和卸载；遇到错误先检查十六进制色值、重复 ID、未知字段和上面的限额。

维护 Core 合同时运行：

```sh
cargo test -p aether-core --locked --test theme_plugins --test workbench_profiles
cargo clippy -p aether-core --all-targets --locked -- -D warnings
```

测试包含公开 JSON 解析、32 色数据、输入限额、启停卸载、设置 CAS 和导入来源、显式基础色选择，以及有包、缺包、停用、缺 palette 和旧工作台的恢复。
