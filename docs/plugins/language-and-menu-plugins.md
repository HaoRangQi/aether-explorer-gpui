# 语言与系统菜单插件

中文和英文随应用内置。社区 build 5 提供法语、俄语、日语和韩语插件，开发分支另有[德语](../../plugins/languages/de.json)。安装方法相同：在“设置 → 插件 → 官方提供”勾选对应语言，点击“启用所选”，再到“外观 → 文字与语言”选择它。安装只增加可选语言，不改变当前语言；禁用或卸载正在使用的语言会回到英文。未翻译的界面文案回退到英文，文件名和用户输入保持原样。

已安装的官方语言包在同一页面显示当前版本。与应用随附版本不同时，条目提供“安装随附版本”；点击后才替换已安装的翻译。应用升级和“启用所选”保留原翻译，不会自动更新语言包。安装随附版本后，当前界面语言仍由“外观 → 文字与语言”的选择决定。

“系统右键菜单”使用同一安装入口。默认使用 MD 菜单；安装或启用插件只让系统菜单可用，不改变当前样式。到“设置 → 外观 → 右键菜单”明确选择 MD 或系统菜单；选择系统菜单可同时准备提供方，切回 MD 保留插件启用状态。禁用或卸载正在使用的系统提供方会回到 MD，再次启用仍需明确选择。菜单命令与文件操作仍由宿主执行。

## 编写语言包

开发分支的设置搜索也能匹配已启用语言包里的设置名称和操作指南标题。用 `⌘K` 输入 `s::` 加上译名，例如德语的 `s::Gelöschte Dateien`，按回车核对展开的指南。只翻译显示文字，不翻译 `s::`、`set:` 等输入前缀。

保存以下内容为 UTF-8 JSON，使用“我的插件 → 安装插件…”导入。完整示例见[法语](../../plugins/languages/fr.json)、[俄语](../../plugins/languages/ru.json)、[日语](../../plugins/languages/ja.json)、[韩语](../../plugins/languages/ko.json)和[德语](../../plugins/languages/de.json)。

```json
{
  "schemaVersion": 1,
  "id": "example.language.it",
  "name": "Italiano",
  "version": "0.1.0",
  "contributes": {
    "language": {
      "code": "it",
      "nativeLabel": "Italiano",
      "messages": { "设置": "Impostazioni", "取消": "Annulla" }
    }
  }
}
```

消息键使用宿主的中文源文案，可从[英文目录](../../crates/aether-gpui/src/i18n/en.tsv)查找。翻译必须保留源文案中的所有格式占位符，例如 `{name}`、`{0}` 或 `{}`；可以调整命名占位符的顺序。同一个语言代码只能有一个提供包；更新时保持包 ID 和语言代码，增加版本后重新安装。

<spec-entry category="arch" keywords="plugins,language,i18n,settings,compatibility" date="2026-12-07" source="crates/aether-core/src/language_plugins.rs；crates/aether-core/src/settings/languages.rs；crates/aether-gpui/src/i18n/mod.rs">

`LanguagePackage` schema 1 使用 `contributes.language`，只提供翻译数据，不执行代码。包上限 2 MiB，消息数为 1–10000，单条键和值各不超过 16 KiB；值不能为空或包含 NUL。语言代码最长 32 个 ASCII 字母、数字或横线，不能覆盖内置 `zh`、`en`。包 ID 最长 100 字符，名称和本地名称最长 120 UTF-8 字节，版本为三段数字。未知结构字段被拒绝。

安装、启停和翻译数据复用 `Settings.languageOptions`，不建立第二份语言库。插件项记录 `source: plugin`、`pluginId`、`version`、`enabled` 和宿主来源 `bundled`；旧 `source: imported` 语言继续可用。来源由安装入口确认，导入备份不能自封官方。语言选择和插件启用分开；当前语言不可用时，统一设置归一化回到英文。旧语言导入器不能覆盖已经安装的同代码插件。

</spec-entry>

## 编写系统菜单包

```json
{
  "schemaVersion": 1,
  "id": "example.system-menu",
  "name": "系统菜单",
  "version": "0.1.0",
  "contributes": { "contextMenu": { "source": "system" } }
}
```

<spec-entry category="arch" keywords="plugins,menu,settings,legacy,conflict" date="2026-12-07" source="crates/aether-core/src/menu_plugins.rs；crates/aether-core/tests/menu_plugins.rs">

`MenuPackage` schema 1 当前仅接受 `source: system`，包上限 16 KiB。`Settings.menuPlugins` 至多保存 16 个包、序列化后至多 256 KiB，一次只能启用一个提供方；同源冲突整次拒绝，需先禁用原提供方。JSON 不提供自定义命令、脚本或文件权限；新增网页、命令和终端入口使用原扩展动作功能。

旧设置 `useSystemContextMenu: true` 在首次读取时映射为已启用的官方包，并保留原显式选择。布尔字段继续是菜单样式的唯一来源：写入 true 时确保提供方启用，写入 false 不停用或卸载提供方；提供方不可用时归一化为 false。消费者读取有效菜单选择，保留已有设置备份和调用合同。菜单包与其他声明式包沿同一 Settings CAS 保存，底层系统菜单构造与动作分发仍由原宿主持有。

</spec-entry>

## 批量操作和验证

默认没有勾选。“全选”只选择当前分类的包，“启用所选／禁用所选”统一审阅后提交；已安装第三方语言和菜单也参与。取消、冲突或过期保存不改变任何所选或未选状态。官方已安装包可禁用，第三方还可卸载。

```sh
cargo test -p aether-core --locked --test language_plugins --test menu_plugins --test official_plugins
cargo test -p aether-gpui --locked --lib i18n
```

开发分支的 `localization` 在中、英、法、俄、日、韩、德七种语言下触发同名复制冲突，并验证安装、选择和禁用回退。`localization-reload` 检查重启后的选择，`language-update` 检查手动更新不会切换语言。原生菜单和批量操作分别用 `native-menus`、`plugin-bulk` 验证。
