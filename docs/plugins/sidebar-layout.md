# 侧栏布局包格式 v1

一个 UTF-8 JSON 文件即可安装。以[侧栏自定义包](../../plugins/sidebar-customizer/aether-plugin.json)为起点，在“设置 → 插件 → 我的插件”安装后默认启用，并切换到该布局。该格式目前只贡献侧栏布局，不加载执行代码。

安装后到“设置 → 外观 → 侧栏布局”调整分组、入口顺序和显示内容。这里可选择所有已安装布局，包括停用的布局；插件页负责安装、启停和本地包卸载。

<spec-entry category="arch" keywords="plugins,sidebar,schema,public-api" date="2026-12-05" source="crates/aether-core/src/plugins.rs；crates/aether-core/src/plugins/sidebar.rs；crates/aether-gpui/src/views/chrome/sidebar/catalog.rs">

## 包字段

| 字段 | 类型与要求 |
| --- | --- |
| `schemaVersion` | 必填整数 `1`，其他版本拒绝 |
| `id` | 必填，1–100 个 ASCII 字母、数字、点、下划线或短横线；建议 `作者.名称`，同 ID 表示更新 |
| `name` | 必填非空文字，最多 120 UTF-8 字节，无控制字符 |
| `version` | 必填字符串，三个十进制数字段，如 `0.1.0`；最多 32 字节，不接受后缀 |
| `description` | 可选字符串，最多 2048 字节 |
| `contributes.sidebar` | 必填布局对象，字段如下；空对象表示默认布局 |

所有对象拒绝未知字段。包文件最大 256 KiB，最多同时安装 16 包。插件及保留配置总量最大 1 MiB。安装失败不修改旧包或当前布局，设置页顶部显示原因。

## 布局字段

| 字段 | 类型与语义 |
| --- | --- |
| `sectionOrder` | 分组 ID 数组；省略的分组按默认顺序追加，不允许重复 |
| `hiddenSections` | 隐藏的分组 ID 数组；默认空，不允许重复 |
| `itemOrder` | 对象，键为分组 ID，值为该组项目 ID 的排序数组；省略的项目按原目录顺序追加 |
| `hiddenItems` | 隐藏的项目 ID 数组；默认空 |
| `items` | 新增文件夹入口数组；默认空，最多 64 项 |

合法分组及默认次序是 `favorites`（个人收藏）、`types`（类型）、`locations`（位置）、`tags`（标签）、`devices`（设备）、`remote`（远程访问）。不能新增第七个分组；设置按钮、底部存储与操作历史不受这个布局影响。

每个项目 ID 数组最多 256 项，ID 非空、最多 1024 UTF-8 字节、无控制字符且不得重复。暂未出现的项目 ID 会保留但不显示；例如连接或自定义标签再次出现时，原排序和显隐继续生效。拼错的项目 ID 也不会匹配，应按下面的目录核对。

类型项目按父组和同级子项分别排序。子项一直跟随父组，不因在数组中写在前面而成为根项目；隐藏父组也隐藏其所有子项。编辑器列出未展开的类型，文件侧栏仍遵循原展开状态。

## 稳定项目 ID

| 分组 | ID（按默认次序） |
| --- | --- |
| `favorites` | `sidebar-home` 首页、`favorites` 收藏、`recent` 最近使用、`home-directory` 个人目录、`desktop` 桌面、`downloads` 下载、`documents` 文稿、`pictures` 图片、`applications` 应用程序（仅 macOS） |
| `locations` | `icloud` iCloud 云盘（仅 macOS）、`trash`（macOS 废纸篓目录，Windows 打开系统回收站） |
| `devices` | macOS 使用 `computer` 表示本机磁盘；Windows 按实际盘符生成 `drive:C:`、`drive:D:` 等项目。两端均有 `volumes` 外置磁盘 |
| `remote` | `remote` 连接服务器、`remote:{连接 ID}` 已保存连接；沿用原侧栏最多 4 条连接 |
| `tags` | `tag-red`、`tag-orange`、`tag-yellow`、`tag-green`、`tag-blue`、`tag-purple`、`tag-gray`、`tag-all`；自定义标签为 `custom-tag:{完整标签名}`，仍在“所有标签”展开后显示 |
| `types` | 下表所列父组与子类 |

| 类型父组 | 子项 |
| --- | --- |
| `family-media` | `kind-images`、`kind-video`、`kind-audio` |
| `family-documents` | `kind-documents`、`kind-spreadsheets`、`kind-presentations`、`kind-pdf`、`kind-ebooks` |
| `family-creative` | `kind-design`、`kind-models`、`kind-code`、`kind-fonts`、`kind-databases` |
| `family-archives` | `kind-archives`、`kind-disk-images`、`kind-applications` |
| `family-other` | `kind-folders`、`kind-other` |

项目 ID 表示导航身份，不改变目录目标、收藏或标签本身。内置目录继续使用主程序原有平台行为；Windows 原生运行范围见[Windows 说明](../windows.md)。

## 添加文件夹入口

将下面的对象放入 `contributes.sidebar.items` 数组：

```json
{
  "id": "inbox",
  "label": "收件箱",
  "section": "favorites",
  "target": { "kind": "home-relative", "path": "Downloads" }
}
```

该入口在排序及显隐数组中的 ID 为 `custom:inbox`。`id` 使用与包 ID 相同的字符与长度限制，同一布局中唯一；`label` 为最多 120 UTF-8 字节的非空文字，不含控制字符；`section` 是六个合法分组之一。

`target` 支持两种形式：

- `{"kind":"home-relative","path":"Downloads"}`：相对于当前用户的 home。空字符串表示 home，子目录用 `/` 或 `\` 分隔；拒绝 `.`、`..`、空路径片段、冒号与 NUL。适合跨用户分享，实际文件夹仍须存在。
- `{"kind":"directory","path":"/Users/me/Projects"}`：当前平台的绝对路径，或合法本地 `file:` URL。Windows JSON 路径示例为 `"C:\\Users\\me\\Projects"`。不接受网络网址、非本地 file URL 或相对路径。分享时绝对路径会随包导出。

路径最大 8192 UTF-8 字节。安装只校验格式，不创建或扫描目标目录。点击入口时由已有导航处理目录读取与错误；文件夹链接也沿用原导航行为。隐藏、删除或卸载入口不会删除磁盘文件。

## 更新与配置优先级

安装后，宿主将包、来源和布局配置一起写入 [`plugin_registry`](../../crates/aether-core/src/storage/settings_io.rs)，通过 `Settings.plugins` 读取。修改外部 JSON 不会自动更新已安装的包。再次安装同 ID 时，没有用户覆盖就使用新默认值，有覆盖则继续使用完整的用户布局快照。配置包含分组与项目排序、显隐和自定义目录，不是字段级合并。

外观页的“恢复布局默认”清除该包的覆盖；“导出布局”将当前有效布局写入新包，保留 ID、名称和版本。要发布另一套布局，改 ID 和名称；发布同包新版时改版本号，再安装。停用只清除活动包；卸载移除包及其激活状态，按 ID 保存的用户配置保留。导出后的包同样受 256 KiB 限制，超限时显示错误而不输出不完整数据。

外观页里的选择只决定正在编辑哪套配置，插件页的启停按钮决定实际启用哪套布局。关闭某个分组的全部项目仍保留分组标题，可在编辑器恢复。

“官方提供”展示应用附带的目录及从该入口安装的包；“我的插件”展示本地导入的包。安装来源不随布局导出。把官方包导出后从本地重新导入，会归入“我的插件”。[单包导入](../../crates/aether-core/src/plugins.rs)会切换到导入的布局；即使同 ID 的旧包已停用，也会替换原包和来源、保留用户布局覆盖并重新启用。来源不改变插件可用能力。

</spec-entry>
