# 用一个 JSON 文件制作界面皮肤

开发分支支持安装声明式皮肤包。皮肤改变完整界面骨架、区域组织和组件形态；主题只改变颜色。目录、标签、勾选、拖放、快捷键与文件操作仍由 Aether 管理。公开的 `1.0.1-beta` 安装包尚不包含这项能力。

## 从空文件做出第一扇窗

想先试工作室？在文件窗口按 `⌘K`，输入 `s::界面皮肤` 后回车。用 `s::皮肤工作室` 查看操作指南。皮肤复用宿主的搜索输入框即可获得[设置直达](../usage.md#从文件窗口直达设置开发分支)，无需在 JSON 中解析前缀或维护设置清单。

<spec-entry category="coding" keywords="skins,canvas,studio,switch,third-party" date="2026-12-31" source="examples/skins/start.json:1；examples/skins/win11.json:135；examples/skins/win11.json:187；examples/icons/amber.json:1">

只需支持画布的 Aether 和一个文本编辑器。**新建窗口结构用 JSON；微调已有结构用工作室的“编辑副本”。** 两条路线都不用编译应用或登记插件 ID。

1. 在自己的目录新建 `my-window.json`。按[起步画布](../../examples/skins/start.json)填写包头和 `contributes.skin`，先换成自己的 `id` 和 `name`。保留 `layout`、`geometry`、`light` 和 `dark`；即使已经写了 `ui`，也不能省掉 `geometry`。
2. 先打开一个有文件的目录，再到“设置 → 外观 → 界面皮肤 → 实时预览…”选中这份 JSON。应该看到标签行、路径和搜索行，文件列表占满余下区域。试着将 `path` 的 `style.height` 从 `50` 改为 `64`，保存后不用重新选文件。
3. 在 `ui.wide.body.children` 中，紧接文件槽插入下面这个节点。记得在前一个节点后加逗号。勾选文件，底部出现勾选数；全部取消后，这一行消失。

```json
{
  "type": "switch", "when": "selection",
  "yes": {
    "type": "row", "gap": 6,
    "children": [
      {"type":"label","text":"已选择"},
      {"type":"label","bind":"selected"},
      {"type":"label","text":"项"}
    ]
  }
}
```

如果提示 `Invalid canvas element or reference`，先检查条件写在哪里。`element.when` 读取 `ui.state` 中的局部状态。要读宿主的勾选状态，使用上面的 `switch`。

如果切到设置页后仍有空工具栏，像起步画布的路径行一样，用 `switch` 的 `files` 条件控制**整行容器**，包括背景、留白和分隔线，别只隐藏按钮。保留承载页面的 `files` 槽。

### 完整例子：视窗 · Win 11

[视窗 1.1.0](../../examples/skins/win11.json) 把标签、路径与搜索、文件命令分成三行。宽窗左栏用 `repeat` 读取真实收藏、设备和目录树；低于 `960 dp` 时切到 `compact`，收起左栏并缩短命令行。标题和路径用 `glass`，文件区用 `surface`，操作组用 `controlGlass`。实际效果取决于用户的[壁纸与材质设置](#让自绘区域使用宿主材质)。

- **试用和更新**：实时预览 `win11.json`，点“安装并应用”。改自己的包时保持 ID，递增版本，再预览并安装。到“设置 → 插件 → 我的插件”核对版本和“使用中”。想保留两个版本，请在开始新预览前换 ID。
- **搭配图标**：黄色文件夹来自独立的[琥珀图标包](../../examples/icons/amber.json)。按[图标指南](icon-plugins.md)安装并选择。卸载当前皮肤只恢复原版布局，不会切走琥珀。
- **操作边界**：窗口控制和文件操作仍由宿主处理。当前画布没有 `up`、`copy` 动作；点路径中的父目录返回上级，复制用应用原有命令。自绘按钮也只能调用已开放的动作。

</spec-entry>

## 不写代码，先编辑副本

在“设置 → 外观 → 界面皮肤”选中要借用的结构，点“编辑副本”。为副本起名，直接在文件窗口看效果。

- **结构**：用左右箭头切换原版和已启用皮肤的窗口结构。侧栏和文件区在同一行时可以换边，竹序可以切换主栏方向。不会交换目录。
- **尺寸**：选侧栏宽、行高、圆角、栏间距或网格宽，再按 − / +。切到对应的列表、分栏或网格检查效果。自定义画布写死的尺寸仍由画布决定。
- **配色**：选一个色点，复制它的明暗两套颜色；“跟随主题”改用应用主题。箭头可撤销和重做最近 32 次设计调整。
- **组件**：用左右箭头定位容器。预览中的描边标出它在当前窗口里的位置；共享组件的多个实例会一起标出。可切换普通、壁纸、玻璃、控件玻璃，调整圆角和底色。与当前文字对比度不足的色点变淡，悬停可看原因。“清除覆盖”只移除这三项内联设置，恢复样式类或布局默认值。
- **导出 JSON**：选一个新文件名，导出不安装、不覆盖。可再用下方的 CLI 校验。“安装并应用”保存为独立 ID，原包和原版都不变。取消预览则丢弃本次草稿。

## 试一试：只改 JSON，移动和调整工具抽屉

1. 复制[自由画布样包](../../examples/skins/canvas.json)，或从[完整原版](../../plugins/skins/default.json)开始。先进入一个文件夹，再从“设置 → 外观 → 界面皮肤 → 实时预览…”打开副本。
2. 用 canvas 样包时，点击右上方九点图标打开工具抽屉；其中的按钮切换真实文件视图。拖动抽屉左边缘调整宽度，按 Esc 关闭。
3. 把 `contributes.skin.ui.wide.body.children[1].style.right` 从 `16` 改为 `200`，保存后重新打开抽屉，它就向左移动。交换抽屉内 `quick-tools.children` 的前两个对象，可对调列表和网格按钮。
4. 应用每半秒检查一次文件。修改出错时会保留上次有效的界面；修正后可继续预览。点“安装并应用”才会保存这套皮肤。分享时只需提供 JSON 文件。

示例不在预装列表中。要做自己的皮肤，在预览前先换掉样包的 `id` 和 `name`。想比较不同骨架，可分别打开[弧线（Arc 式）](../../examples/skins/arc.json)、[镜湾（访达式）](../../examples/skins/finder.json)、[序窗（资源管理器式）](../../examples/skins/explorer.json)。它们是普通外部 JSON，不需要专用二进制。

## 只需调整五个区域的位置？用停靠布局

1. 将[潮汐样包](../../examples/skins/tide.json)复制到自己的目录，先换成自己的 `id` 和 `name`。它是外部示例，不在预装列表里。
2. 在“设置 → 外观 → 界面皮肤”点“实时预览…”，选择这份 JSON。宽窗下，导航在右，详情在左，标签在底部。要看详情，先打开预览面板。
3. 保持窗口宽度至少为 `1120 dp`，把 `composition.regions` 第一项的 `{"tabs":"bottom"}` 改为 `{"tabs":"left"}`，保存。应用每半秒检查一次选中的文件。缩窄窗口即可切到另一套布局。
4. 点“取消预览”回到原来的皮肤，或点“安装并应用”保存当前版本。试用期间不改已安装的包；如果文件不完整、配置无效或中途换了 ID，会显示错误并保留上次有效的布局。修正后保存即可继续。想换 ID，请重新开始预览。

制作和分享皮肤只需这一个文件。用户可以直接导入，无需改 Rust、登记 ID 或重编译宿主。

## 第一次打开就能切换皮肤

首次使用本分支的桌面安装包，默认显示**原版**。在“设置 → 外观 → 界面皮肤”点预览，即可切到[暮岚](../../plugins/skins/mulan.json)、[晴屿](../../plugins/skins/qingyu.json)、[夜航](../../plugins/skins/yehang.json)或[竹序](../../plugins/skins/zhuxu.json)。想回到原版，直接点“原版”，或在插件页点“恢复原版”。

想用[访达 · 经典](../../examples/skins/finder-classic.json)，点击“发现皮肤与图标 → 安装并使用”。它作为独立样包分发，不预装。新建文件夹、终端和刷新在视图切换左侧，选中数和总数在底部路径栏。图标可以单独选择。

访达 1.3.0 使用通用材质样式。旧版用户请先更新到支持 `style.material` 的应用，再到“我的插件”点“更新…”选择新版 JSON。在外观设置中选择壁纸即可看到连续的文件区背景；要让侧栏和顶栏折射壁纸，另需启用[壁纸折射材质](material-plugins.md)。系统原生玻璃与壁纸折射二选一，工具栏玻璃可以独立开关。

### 安装、更新和找回皮肤

- **管理随包皮肤**：打开“设置 → 插件 → 官方提供 → 界面皮肤”。每行显示预览、ID 和版本。禁用或卸载当前皮肤会立即回到原版。重新启用或点“重新安装”后，还需点“应用”才会切换。
- **添加自己的皮肤**：在“设置 → 外观 → 界面皮肤”或插件页点“安装插件…”，直接选择 JSON 文件，无需压缩或 Wasm。安装不切换界面。导入的包在“我的插件”中管理。
- **只更新指定皮肤**：点该行的“更新…”，选择同 ID 的 JSON。ID 不符或校验失败时保留旧包。手动替换随包皮肤后，它会移到“我的插件”，以后升级应用不会覆盖它。要重新跟随应用升级，先备份自改文件，再卸载该包，到“官方提供”点“重新安装”。

macOS 从应用内的 `Contents/Resources/Plugins/Skins/` 读取随包文件，Windows 从可执行文件旁的 `plugins/Skins/` 读取。单独运行没有这些资源的开发二进制文件时，可手动导入上面的 JSON。

升级应用时，只有随包管理的旧版本会自动更新。已有的同 ID 手动包、当前选择和禁用状态保留。新版会记住卸载，重启不会补装。较早的版本没有卸载记录，首次升级时可能补齐当时缺少的随包皮肤。

### 保存一套外观

例如先选竹序、喜欢的图标和深色模式，再到“设置 → 外观 → 外观方案”，输入名称并点“保存当前外观”。最多保存 16 套，名称为 1 至 60 个字符，不能重名。

点“应用”可一起恢复皮肤、图标、浅色与深色配色、主题模式和窗口材质。若依赖的插件缺失或被禁用，先按提示安装或启用，再重新应用；失败时整套外观保持不变。删除方案不改变当前外观。方案不包含工作台布局、目录、壁纸路径、命令或快捷键。要记住常用目录和标签，请在窗格布局菜单另存工作集。

切换到另一套皮肤时，先显示它自带的浅色或深色配色；原版等不带配色的皮肤使用应用主题。想改色，在“外观”中选主题或调整颜色。切换明暗模式、更新当前皮肤或重启都会保留这次选择。点“恢复皮肤默认配色”可以立即切回，已保存的主题不受影响。

### 按任务选布局

- **晴屿**：适合浏览图片与文件。默认用全宽网格，勾选单个文件时底部显示名称、类型、大小和修改时间。勾选多项后，底部按文件夹和文件分开计数；文件大小都已知时显示文件合计，不累加文件夹估算值。点底部的 × 清空勾选。点击顶部“目录／设备／标签”打开或收起导航。
- **夜航**：适合在两个目录间整理文件。点击任一栏的 `+` 可在该栏新建标签，各自保留目录、搜索、勾选和前进／后退历史。双栏时各栏的箭头只控制自己的历史，总地址栏旁的 A／B 标明当前操作栏。双击栏标题可编辑路径。初次打开时两栏指向同一位置，先点另一栏的标题，进入目标目录。回到源栏勾选文件，按中轴箭头、目标目录和项数确认方向，再选择复制或移动。若要指定其他目的地，使用文件的上下文菜单。两侧同目录时操作不可用；互换只交换显示顺序，不移动文件。
- **竹序**：每个竖标签是一个工作集，左侧是主目录，右侧是参考和交付目录。标签内的三格图标标出当前栏。点击栏标题或按 `Tab` 切换当前栏，地址栏、搜索和操作跟随当前栏。点击三栏按钮可暂时只看当前目录，再点恢复。

夜航顶部的窗口标签对应竹序的工作集。切到竹序时，每栏显示该栏最近选用的标签；回到夜航可继续切换栏内标签。鼠标侧键只在当前栏前后导航。单栏收起再展开、在皮肤间切换不会丢弃其他栏；未保存的工作集只随窗口标签保留。

### 保存与恢复竹序工作集

1. 为主目录、参考和交付各打开一个本地文件夹，点击希望下次激活的栏。
2. 点左侧“工作集”旁的保存图标，填写名称，选择主栏宽度（50%、60% 或 70%）后保存。保留原名会更新当前快照，改名会另存一份。最多保存 16 份。
3. 再次打开管理窗口，点已有记录的打开图标，在新标签恢复。移除需要再次确认，不关闭已打开的标签，也不删除文件。
4. 使用工作集皮肤正常重启时，恢复**最近保存**的一份；显式打开路径、新建窗口或使用其他结构时不会自动恢复。手动切换目录后想更新快照，请重新保存。

所有皮肤都能从窗格布局菜单保存或打开工作集。快照保存在本机设置中，包含名称、排列、分隔比例、各栏的本地标签与视图和活动位置。旧版三目录工作集可直接打开。不会写入皮肤 JSON，也不保存勾选、查询、历史、远程连接或传送任务。禁用或卸载皮肤不删除快照。

### 暮岚导航与搜索快捷键

暮岚使用固定竖向标签，标签药丸左右各留 `12 dp`。左栏的“目录／设备／标签”可切换导航面板；“更多导航”提供个人收藏、类型、位置与远程访问，沿用侧栏插件的排序和隐藏设置。设备面板内还可打开存储空间和操作历史。原版仍支持横向／竖向与宽度调整，切换不会重写原版偏好。

四套随包皮肤的搜索默认只显示放大镜。点击或按 `⌘F`／`Ctrl+F` 展开并聚焦；窄窗下暮岚临时增加一行，其他三套临时借用地址栏空间。清空按钮保留输入框以便继续搜索；关闭或按 `Esc` 会清除筛选、收起输入框并返回文件区。输入为空时，移走焦点也会自动收起。

已安装旧称“岚”的包，可重新导入同 ID 的暮岚包更新名称和版本。旧版安装的简约等第三方包仍可使用，但不再作为产品的第三套皮肤交付。

## 从默认包开始，不必修改 Rust

在仓库根目录创建一个新文件，编辑后再检查。下面用 macOS 的临时路径举例：

```sh
cargo run --locked -p aether-plugin-cli -- skin init /tmp/tide.json --id studio.tide --name 潮汐
cargo run --locked -p aether-plugin-cli -- skin check /tmp/tide.json
cargo run --locked -p aether-plugin-cli -- skin check /tmp/tide.json --expected-id studio.tide
```

`init` 从原版生成独立模板，拒绝覆盖已有文件或使用原版、随包皮肤的 ID。`check` 使用应用的解析器检查兼容性，不安装文件。准备更新时加上 `--expected-id`，可在导入前发现拿错包的问题。

<spec-entry category="arch" keywords="skins,plugins,json,third-party,ui-tree,item-templates" date="2026-12-30" source="crates/aether-skin/src/ui.rs:1；crates/aether-gpui/src/views/skin_tree.rs:1；examples/skins/inkstone.json:1；crates/aether-skin/src/registry.rs:66；crates/aether-skin/src/composition.rs:1；crates/aether-gpui/src/views/composition.rs:1；examples/skins/tide.json:1；crates/aether-skin/src/templates.rs:1；crates/aether-gpui/src/views/skin_templates.rs:1；examples/skins/items.json:1">

[默认 UI 的定义](../../plugins/skins/default.json)显式声明完整窗口画布和文件视图，随应用编译为始终可用的回退包。将它复制到仓库外，只修改 `id` 和 `name`，即可作为独立皮肤导入；顶栏、导航、工具栏、文件、详情和状态仍由相同解释器消费。`aether.default` 是保留 ID，不能覆盖或卸载。旧 `shell/composition` 只投影成同一种树，不再选择另一套窗口绘制器。

例如保存以下内容为 `new-skin.json`：

```json
{
  "schemaVersion": 1,
  "id": "new.my-skin",
  "name": "我的皮肤",
  "version": "1.0.0",
  "contributes": {
    "skin": {
      "layout": { "shell": "sidebar", "navigation": ["tabs", "sidebar"], "stack": true },
      "geometry": {
        "panelRadius": 20,
        "rowRadius": 12,
        "toolbarRadius": 16,
        "previewRadius": 16,
        "sidebarWidth": 236,
        "gap": 10,
        "selectionMark": 0,
        "previewInset": 8
      },
      "light": {
        "seed": "#92DCCD",
        "selected": "#D6ECE5",
        "ink": "#165448",
        "navigation": {
          "background": "#D6EBE5",
          "ink": "#174F43",
          "muted": "#355F53"
        }
      },
      "dark": {
        "seed": "#235649",
        "selected": "#204A41",
        "ink": "#BDF6E7"
      }
    }
  }
}
```

同 ID 再次安装会替换包内容，保留启停、当前选择、原版结构的标签方向偏好及颜色优先级；非法更新被整体拒绝，不替换旧包。包最多 `64 KiB`，最多安装 `16` 个外部皮肤。版本使用三段数字。未知字段及未知 Shell 被拒绝。

### 改变每个标签和文件项的排版

复制[数据项模板示例](../../examples/skins/items.json)，换掉 `id` 和 `name`，从“实时预览…”打开。它把关闭按钮移到标签左端，把文件类型放到名称下方，并把网格文件名放在图标上方。文字、图标和大小都来自当前真实目录。

模板位于 `contributes.skin.templates`。以下完整值只替换列表名称单元格，不影响其他列：

```json
{
  "listName": {
    "type": "row", "gap": 12, "grow": true,
    "children": [
      {"type": "field", "bind": "name"},
      {"type": "field", "bind": "icon", "size": 20},
      {"type": "field", "bind": "tags"}
    ]
  }
}
```

交换 `children` 中名称与图标的位置，保存即可看到变化。集合来源由挂载点确定：`tab` 对应窗口标签，`listName` 对应虚拟列表当前行，`grid` 对应当前网格卡片。宿主只为可见文件项绘制模板。

- `tab` 可绑定 `title`、`icon`、`close`、`group`。横排、竖排使用同一模板；折叠时仍按紧凑模式隐藏关闭按钮和横排标题。
- `listName`、`grid` 可绑定 `name`、`icon`、`size`、`kind`、`modified`、`created`、`detail`、`tags`。`detail` 是类型与大小摘要。网格的摘要和日期按卡片高度自适应；日期也会在媒体卡片和只读快照卡片中省略。
- `row`、`column` 可嵌套；每组 1–8 个节点，每个模板最多 32 个节点、6 层。`gap`、`padding` 各为 0–16，`radius` 为 0–32。`grow: true` 占剩余空间；`align` 可取 `auto`、`start`、`center`、`end`、`stretch`；`justify` 可取 `start`、`center`、`end`、`between`。`tone` 使用当前区域的语义表面色。
- 文字和图标字段的 `size` 为 10–48 dp；图标跟随文件缩放比例。关闭按钮、分组圆点和标签标记保留宿主尺寸。`label.text` 为 1–80 个单行字符，`size` 为 10–20（默认 11）；`spacer` 是弹性留白。
- 组和字段的 `when` 可取 `always`、`selected`、`unselected`、`focused`；文件模板还可用 `directory`、`file`、`media`。`selected` 指当前数据项，不是窗口总选区。

每个字段最多出现一次；`title`／`name` 必须各出现一次且不能放在条件组中。关闭按钮调用原有关闭流程；整项的点击、双击、拖放、勾选和无障碍仍由宿主容器处理。模板不能重写文件操作或绕过确认。未声明 `views.metrics` 时，行高和网格外框沿用密度与缩放设置；启用勾选框时，网格模板从固定勾选区下方开始排版。

`templates` 可以和 `ui` 或 `layout.composition` 一起使用。省略某一种模板时使用原版对应模板；声明空对象会报错。列表和网格旧绘制已退出，不再为省略模板的包保留第二套实现。旧版宿主不认识 `templates`，制作旧版兼容包时须省略它。

### 遍历真实导航集合

复制[导航集合示例](../../examples/skins/collections.json)，从“实时预览…”打开。收藏在左、设备在文件区上方、标签在下方；每项不再是预绘侧栏行，而由包内模板排版。下面的节点可放进 `ui` 工作区的 `row.children`：

```json
{
  "type": "repeat", "source": "favorites", "axis": "column", "width": 208, "gap": 6,
  "template": {"type": "row", "gap": 8, "grow": true, "children": [
    {"type": "field", "bind": "title"},
    {"type": "field", "bind": "icon", "size": 18}
  ]}
}
```

`source` 可取 `favorites`（侧栏“个人收藏”分组，不是收藏文件内容）、`devices`、`tags`。三者使用现有侧栏设置的顺序、隐藏和自定义项目；不复制目录或标签数据。点项目沿用原导航、路径历史、目录点击和键盘入口。“所有标签…”继续异步读取自定义标签，并显示读取中、失败重试或空状态。

- `axis` 默认 `column`；纵向集合必须直接放在工作区 `row` 内。`row` 可放在横/竖容器或标题行，横向溢出可滚动。`width` 是每项宽度，范围 120–360，默认 208；`gap` 为 0–16，默认 4。
- `template` 共用数据项的行列、静态 `label`、留白和表面色；只绑定 `title`、`icon` 各最多一次，`title` 必须无条件出现。文字大小 10–20，图标 10–24；可按 `selected`／`unselected` 显示次要内容，不提供文件或焦点条件。
- 每棵 UI 中每个来源最多一次，且不能同时挂载 `sidebar` 槽位；替换旧侧栏时一并移除 `sidebar` 按钮。集合不能依赖文件选区显示，不能嵌套，也不接受路径、脚本、`onClick` 或截断条目的 `limit`。
- 每项最多 6 层、32 节点，并计入整棵 UI 的 64 节点预算。模板定义展示，原按钮保留身份、无障碍、焦点和激活；集合为空时仍有反馈，不隐藏文件区。

交换模板的 `children` 可把图标放到名称另一侧；移动整个 `repeat` 可换停靠位置。要把竖集合改成横条，将 `axis` 改为 `row` 并移入相应行或列，无需重编译。旧版宿主不认识 `repeat`，现有不含此节点的皮肤照常使用。

### 从空白画布排版完整窗口

复制 [canvas.json](../../examples/skins/canvas.json)。`ui.canvas: true` 关闭旧组件树的隐式标题行，`wide.body` 就是完整窗口。试用条、确认和权限流程仍由宿主管理。

- `element.layout` 为 `row/column/grid/stack`，网格用 `columns` 指定列数。`style` 支持尺寸、伸缩、间距、四边内边距、圆角、边框、语义色、渐变、透明度、阴影、字体及绝对定位。`width/height` 接受 dp、`fill` 或 `auto`；`overflow` 为 `hidden/scrollX/scrollY`，滚动元素必须有稳定 `id`。
- `graphic` 二选一使用 `symbol` 或安全的内联 `svg`；不读取外部资源。文字使用 `label.text` 或只读 `bind`。颜色接受 `#RRGGBB` 或 `$panel/$workspace/$block/$navigation/$navigationText/$inspector/$text/$muted/$border/$accent/$selected/$selectedText`。
- `ui.styles` 定义可复用样式，元素用 `class` 引用；`hover/pressed/focused` 声明状态样式。`ui.components` 定义节点，`{"type":"use","name":"heading"}` 引用；递归引用被拒绝。`transition: true` 提供尊重系统减少动态效果的入场过渡。
- `ui.state` 最多 16 个布尔局部状态。元素的 `when` 可依局部状态显示内容；`switch` 按宿主只读条件选择分支。`onClick/onDoubleClick/onEscape` 接受 `toggle`、`set` 或白名单 `command`。例如 `{"kind":"set","state":"drawer","value":false}` 关闭抽屉。点击与键盘共用命令桥，不能传路径或脚本。换包或换定义会重置局部状态。
- 可调整元素声明 `resize: {"axis":"horizontal","edge":"leading","initial":360,"min":260,"max":480}`，支持拖动和方向键。必须有 `id`，且不能再声明同轴尺寸。限制为 `24 ≤ min ≤ initial ≤ max ≤ 2400`；尺寸仅存于当前皮肤运行时。
- 在标题行的 `element` 上设置稳定的 `id` 和 `"dragWindow": true`，可从标题或留白拖动窗口。顶部横排只标记品牌或目录名时，宿主也会补齐这一行的空白。额外工具行可独立声明拖动区。按钮、输入框和标签仍处理自己的操作。
- `address` 放在底部时，目录建议会自动向上展开。上下空间都不足时，列表可以滚动，方向键会让选中项保持可见。

画布最多 16 层、256 个展开节点，最多 32 个样式和 32 个组件；模板节点也计入预算。旧非画布树仍是 8 层、64 节点。宽窄两版分别校验，组件展开后同样检查唯一身份、来源和文件容器。

真实集合见 [workspace.json](../../examples/skins/workspace.json)：`tabs` 使用真实标签模板并保留激活、关闭和拖动；`history` 绑定 `title/path/icon` 并调用原路径历史；`tasks` 绑定 `title/status/progress/path/icon` 并订阅现有任务中心；`tree` 使用原目录树；`files` 使用原虚拟文件容器和文件模板。其余导航来源还包括 `types/locations/remote`。同一来源不得重复挂载，`tabs/files` 也不能与同名槽位并存。窗口标签、选区、当前路径、搜索和任务数均读取原 owner，不写入局部状态。

原生语义叶子还包括 `logo/windowControls/tabMenu/toolbar/sidebarNavigation/sidebarFooter/navigationShortcuts/artwork/glass`。它们由皮肤定位，执行仍归宿主。`tabLayout` 动作显式允许用户切换标签方向；原版外部副本具有相同能力。没有该动作时，标签方向由当前宽窄版中实际显示的 `tabs/verticalTabs` 槽位或标签集合的 `axis` 决定，不继承其他皮肤的方向，也不改写用户偏好。画布可自行用图形、文字、容器和命令构造工具控件，不必使用这些预制叶子。

### 让自绘区域使用宿主材质

给现有 `element` 添加 `style.material`，不需要新增子节点或登记区域名。例如用一个圆角面板承载文件区：

```json
{
  "type": "element",
  "layout": "row",
  "style": {"material": "surface", "background": "$panel", "radius": 18, "grow": 1},
  "children": [{"type": "slot", "name": "files"}]
}
```

| `material` | 适用位置与效果 |
| --- | --- |
| `solid` | 默认。沿用普通背景样式，可用来覆盖样式类中的材质。 |
| `surface` | 文件区等大面板。按用户面板色与透明度透出同一张壁纸，不做折射。不要再给祖先铺不透明底色。 |
| `glass` | 导航区、标题栏、悬浮面板。用窗口当前来源：壁纸模式按实际位置和圆角折射；原生模式透出整窗原生材质。 |
| `controlGlass` | 按钮组等小控件。macOS 的“玻璃工具栏”启用同帧折射时生效，不依赖窗口玻璃开关；其他情况使用基础色。 |

[浮岛](../../examples/skins/lagoon.json) 的 `ui.styles.island` 给多个容器声明 `glass`，文件容器用内联 `surface` 覆盖它，仍复用同一圆角。宽窗的五块玻璃在窄窗下变为三块。对比[访达](../../examples/skins/finder-classic.json) 的 `rail` 和 `file-tools`，两者均无需专用槽或特定包 ID。

- 内联值优先于 `class`。用 `background` 设定基础色和降级色，省略时面板用 `$panel`、小控件用 `$block`。折射强度和透明度由用户设置控制；需要整体淡化时，显式 `opacity` 小于 100 的元素使用普通底色。非实色材质不能与渐变叠用。
- 材质写在容器上，不写在 `hover/pressed/focused` 或重复项模板中。滚动列表只给外围容器一次材质。宿主按可见布局处理，裁剪不会重新拉伸纹理。材质不占布局空间，不接收点击。
- 每窗最多 8 块可见自绘壁纸透镜，与内置区域共用 100 万采样点。另有最多 4 块自绘控件玻璃，单块最多 262,144、合计最多 524,288 设备像素。超额区域使用基础色。减少透明度、增强对比度等系统策略优先。皮肤不能读取壁纸路径、安装或开启材质插件。

#### 保留自动布局的皮肤怎么改

有 `ui` 时直接改 `element.style` 或 `ui.styles`。没有 `ui` 时，宿主会根据窗口宽度、标签行数等生成元素。把以下字段放在 `contributes.skin` 内，与 `layout` 同级，就可以像[暮岚](../../plugins/skins/mulan.json)和[竹序](../../plugins/skins/zhuxu.json)一样覆盖样式，不必把实时布局转成固定画布：

```json
{
  "layoutStyles": {
    "skin-sidebar": {"material": "glass", "background": "$navigation"},
    "skin-workspace": {"material": "surface", "radius": 12}
  }
}
```

键是当前布局已有的元素 ID。可在工作室“组件”中悬停名称查看 ID，或导出副本参考。[晴屿](../../plugins/skins/qingyu.json)和[夜航](../../plugins/skins/yehang.json)使用 `skin-header`、`scene-drawer`、`skin-tabs` 和 `skin-workspace`。宿主把覆盖值合入相同的 `element.style`，只接受 `material`、`background` 和 `radius`（0–128 dp）。未知 ID、宽高等布局字段或与显式 `ui` 混用均会被拒绝。原版使用显式画布；其文件区保留 `glass` 测量槽，用来定位宿主工具栏的玻璃，面板色只绘制一次。

#### 看不到材质时

先打开文件夹，在工作室选中目标组件，看名称旁的状态。壁纸面板需要启用壁纸，且面板不能完全不透明。玻璃要启用所选窗口材质；壁纸折射还需要折射服务。控件玻璃需要支持折射的工具栏材质。系统减少透明度、增强对比度、资源超出预算或绘制失败时，工作室会提示原因。亮壁纸上看不清浅色导航文字时，可开启自动对比度。使用 `$navigationText` 的玻璃会同时检查导航主文字和次文字；若无法满足要求，该组件回退到底色。共享组件有多个可见实例时，优先提示失败或超额；先缩小容器，或把不需要折射的大面板改为 `surface`。这些调整不改变原包，也不会替用户开启插件。

#### 兼容旧版背景槽

旧包仍可以把背景槽放在相应容器的第一个子节点。迁移时移除这个子节点，在父容器上声明材质：前两种用 `glass`，按钮组用 `controlGlass`，文件区用 `surface`。不要对同一区域同时使用两种写法。

| 背景槽 | 放置位置 | 同一分支不能同时使用 |
| --- | --- | --- |
| `sidebarSurface` | 自绘侧栏，折叠时随侧栏移除 | `sidebar` |
| `toolbarSurface` | 自绘顶栏，按实际高度折射；视图组沿用工具栏材质 | `toolbar` |
| `actionsSurface` | 自绘工具按钮组的胶囊背景 | `toolbar` |
| `panelSurface` | 文件区，保留壁纸和面板色，透明时网格不再铺卡片底色 | `glass` |

旧背景槽在同一分支各限一次；通用材质样式可以重复使用。

### 排版完整文件视图和页面状态

复制 [surfaces.json](../../examples/skins/surfaces.json)。`contributes.skin.views` 可分别覆盖：

| 模板 | 只读字段 |
| --- | --- |
| `row/header` | `columns`、`checkbox`：重排原生列和勾选控件 |
| `heading` | `title`、`sort`：列名和排序状态 |
| `cell` | `value`：非名称单元格 |
| `tree/columns` | 文件模板字段：展开子行和 Miller 多列项 |
| `preview` | `hero`、`metadata`、`actions` |
| `detail` | `title`、`value`、`copy` |
| `empty/loading/error` | `icon`、`title`、`detail` |

这些模板使用相同的行列原语，可在组上用 `style` 声明静态画布样式，但不接管滚动或业务事件。清空搜索、新建文件夹、失败重试仍由宿主提供。列表身份、列排序、列宽调整、虚拟化、焦点、勾选、拖放和预览异步请求不变；文件区只挂载一份。

`views.metrics` 可声明 `rowHeight`（24–160）、`headerHeight`（24–120）、`gridWidth`（100–600）、`gridHeight`（84–600）、`columnHeight`（24–160）。显式值成为对应视图基准尺寸，仍乘用户缩放；未声明时沿用用户密度和网格设置。旧包缺失的模板统一使用原版 JSON，不保留平行绘制路径。

### 用组件树设计工作区

先复制[砚台](../../examples/skins/inkstone.json)。下面是一个可直接替换 `contributes.skin.ui` 的完整值。标题栏放标签和新建标签按钮；路径下方是文件区，只有勾选文件时才显示底部操作条。

```json
{
  "wide": {
    "header": {
      "children": [
        { "type": "slot", "name": "tabs" },
        { "type": "button", "action": "newTab" }
      ]
    },
    "body": {
      "type": "column", "gap": 8, "padding": 8,
      "children": [
        {
          "type": "row", "gap": 6,
          "children": [
            { "type": "button", "action": "back" },
            { "type": "slot", "name": "address" },
            { "type": "slot", "name": "search" }
          ]
        },
        { "type": "slot", "name": "files" },
        {
          "type": "row", "when": "selection", "tone": "panel",
          "padding": 8, "radius": 16, "gap": 6,
          "children": [
            { "type": "label", "text": "已选" },
            { "type": "label", "bind": "selected", "size": 16 },
            { "type": "spacer" },
            { "type": "button", "action": "rename", "style": "tonal" },
            { "type": "button", "action": "deselectAll", "style": "text" }
          ]
        }
      ]
    }
  }
}
```

把最后一组移到 `files` 前面，操作条就移到文件区上方。把 `when` 改为 `always`，则一直显示，无法执行的按钮由宿主禁用。要针对窄窗另做一版，给 `wide` 增加同级字段 `compact`，其中 `below` 是 720–2400 的整数，`layout` 是另一份完整布局。只有窗口宽度小于 `below` 才切换，等于时仍使用宽版。两版均在安装前校验。

| 节点 `type` | 可用字段和行为 |
| --- | --- |
| `row`、`column` | 按 `children` 顺序横排、竖排，可互相嵌套。间距 `gap` 和内边距 `padding` 各 0–24，圆角 `radius` 为 0–32，单位均为 dp。 |
| `slot` | `name` 指定宿主原生组件。文件区占剩余空间。 |
| `button` | `action` 选择宿主动作。默认 `icon`；`accent` 为强调色图标；`text`、`tonal`、`outlined`、`filled` 带文字。用 `style` 选样式，`square: true` 使用方形轮廓。 |
| `label` | 必须二选一：`text` 为 1–64 个字符的单行文字；`bind` 为 `folder`（当前目录名）、`items`（筛选后的项数）、`selected`（勾选数）或 `tabCount`（窗口标签数）。`size` 为 11–28，默认 13。 |
| `spacer`、`divider` | 分别为弹性留白、与父组排列方向垂直的分隔线。 |

组的 `tone` 可取 `clear`（默认透明）、`panel`、`block`、`navigation`、`inspector` 或 `selected`。组的 `when` 可取 `always`（默认）、`selection`（有勾选）或 `noSelection`（无勾选）。每组 1–16 个子节点，每版最多 64 个节点、8 层。可选 `header` 是横排组，不写 `type`，只允许横向嵌套。宿主始终保留窗口拖动区、设置入口和试用条。

**原生组件**：每版必须各有一个 `files`、`address`、`search`，并且在 `tabs` 和 `verticalTabs` 中二选一。可选 `sidebar`、`preview`、`status`、`views`、`sort`、`tasks`、`terminal`、`more`、`plugins`。每种组件最多一次。`files`、`status`、`verticalTabs`、`sidebar`、`preview` 必须在 `body` 中，其中 `status` 直接放在列里，后三个直接放在行里。必需组件、侧栏和预览不能随勾选状态消失；面板实际可见性取决于用户开关和可用宽度。

**单独放置终端按钮**：[访达 · 经典](../../examples/skins/finder-classic.json) 的 `file-tools` 在新建文件夹和刷新之间使用 `{"type":"slot","name":"terminal"}`。点击在所选位置或当前目录打开终端，右键或长按可切换终端。皮肤不能传入命令或路径。整条 `toolbar` 已包含终端入口，同一布局不能同时挂载两者。旧版宿主不识别该槽位，更新皮肤前请先更新应用。

**按钮动作**：导航用 `back`、`forward`、`quickJump`、`newTab`；视图用 `list`、`grid`、`columns`、`dualPane`、`sidebar`、`preview`、`hiddenFiles`；文件与选区用 `refresh`、`newFolder`、`rename`、`info`、`selectAll`、`deselectAll`、`addToTray`。每个动作每版最多声明一次。`sidebar`、`preview` 按钮需要同名组件。宿主提供图标、翻译、可用状态和确认对话框。不能传脚本、路径或命令行。

`ui` 与 `layout.composition` 二选一。`layout.navigation` 和 `stack` 仍需保留，组件顺序以树为准，`layout.shell` 仍决定文件区的浏览模式。旧版宿主不认识 `ui`，为其提供兼容包时需省略这个字段。

### 让组件停靠在不同边缘

`contributes.skin.layout.composition` 决定外围组件的排列。以下片段放到 `layout` 内，保留原有的 `navigation` 和 `stack` 字段。

```json
{
  "composition": {
    "regions": [
      { "tabs": "bottom" },
      { "toolbar": "top" },
      { "sidebar": "right" },
      { "preview": "left" },
      { "status": "bottom" }
    ],
    "compact": {
      "below": 1120,
      "regions": [
        { "toolbar": "top" },
        { "tabs": "top" },
        { "status": "bottom" },
        { "preview": "right" },
        { "sidebar": "left" }
      ]
    }
  }
}
```

按数组顺序**从外向内**放置，剩余空间自动留给文件区。例如上例宽窗的底部标签横跨全窗，而状态栏只占文件区的宽度。每个区域恰好一次：

| 区域 | 允许的边 |
| --- | --- |
| `tabs` 标签 | `top`、`bottom`、`left`、`right`，左右自动使用竖排 |
| `sidebar` 导航、`preview` 详情 | `left`、`right` |
| `toolbar` 工具栏、`status` 状态栏 | `top`、`bottom` |

`compact` 可省略；断点 `below` 为 720 至 2400 的整数，宽度严格小于该值时才切换。空间不够时优先收起详情、再收起导航，不改用户偏好。组件是否显示还取决于当前页面和用户开关。标题栏与试用条由宿主保留。

声明组合后，标签位置和侧栏顺序以 `regions` 为准，`shell` 仍决定文件区是普通、全景、双栏传送或三栏工作集等模式。旧包省略 `composition` 就能沿用原布局。旧宿主不认识新增字段，需要省略整个 `composition` 才能导入。

### 只改 JSON，把主目录放在右侧

复制 [竹序包](../../plugins/skins/zhuxu.json)，改用独立的 `id` 和 `name`，在 `contributes.skin.layout` 中加上 `"mainSide": "right"`。例如：

```json
{ "shell": "workset", "navigation": ["tabs", "sidebar"], "stack": true, "mainSide": "right" }
```

安装并应用后，参考和交付在左侧上下排列，主栏在右侧。选择器和标签的缩略图也随之镜像。`Tab` 仍按主目录、参考、交付循环，路径、选区和栏位身份不变。要验证升级，在同一包里把 `version` 改成 `1.1.0`、`mainSide` 改成 `left`，然后再次导入；不需要重启或重新选择。

`mainSide` 仅适用于 `workset`，省略时为左侧。要兼容还不识别此字段的旧宿主，请省略它。导入失败时先检查 `schemaVersion` 是否为数字 `1`，再核对结构名、字段适用范围与尺寸限制。手动更新按 ID 匹配，不比较版本先后；需要回退时可以重新导入原包。

### 选择五种完整结构

`layout.shell` 可选，省略时为 `classic`。以下是未声明 `ui` 或 `layout.composition` 时的默认排列。

- `classic`：原版的全宽标签顶栏、导航和主面板。`navigation` 必须恰好包含 `tabs` 和 `sidebar` 各一次，数组顺序是左侧导航顺序。`stack: true` 将两者放入同一左栏，默认竖向标签；`false` 使用分开的导航区。
- `sidebar`：左栏贯穿全高，包含窗口品牌区、山景、竖标签、可切换的真实目录树／导航分组与底部显示选项／历史。设备、标签为可见入口，其余分组从更多导航进入。右侧独立目录标题、路径／按需搜索／视图行，下方文件与详情分栏。标签固定竖向，工具收纳到更多菜单；`navigation`、`stack` 为旧协议兼容字段，不控制这套固定结构的顺序。
- `panorama`：横向标签、宽幅顶图与按需导航面板、网格优先和底部详情。
- `transfer`：横向窗口标签、窄导航轨、带独立标签的双栏与传送轴。默认配色用 `inspector` 表面色突出活动标识和复制按钮，预览面板沿用 `navigation` 配色。
- `workset`：左侧竖向工作集和导航，右侧一主两辅三栏，共用活动栏工具行。

后四种结构的标签方向固定，不改写原版偏好。五种结构沿用相同的标签、路径、文件视图、详情、任务、菜单和快捷键。导航树使用 Core 目录扫描，后台读取，支持展开、折叠、导航、刷新与失败重试，不参与文件勾选。目录树不会在渲染线程访问文件系统。

`banner` 可选，是包内的 SVG 字符串，显示在顶栏或侧栏上方；带竖向标签的侧栏在矮于 `640 dp` 的窗口省略装饰，为操作留出空间。sidebar 的品牌字和菜单叠在图上，使用皮肤对应模式的 `navigation.ink`／`muted`，作者需确保它们在 SVG 上可读；未声明时继承主题。装饰隐藏后品牌跟随主题。只接受带 `viewBox` 的静态几何，不能引用外部资源、CSS、脚本或实体；SVG 自身最多 `32 KiB`。示例见暮岚包。

皮肤可以组合画布原语构造控件外观和局部交互，也可以重排宿主组件、设置颜色与尺寸、提供静态图形。新增文件操作或协议之外的原生能力仍需扩展宿主；皮肤不加载脚本、CSS 或自定义 GPUI 代码。

### 设置组件形态

数值均为整数，尺寸单位为 `dp`。

| 字段 | 范围 | 作用 |
| --- | --- | --- |
| `panelRadius` | 0–32 | 主内容面板圆角 |
| `rowRadius` | 0–32 | 文件列表行圆角 |
| `toolbarRadius` | 0–32 | 工具区与标签圆角 |
| `previewRadius` | 0–32 | 预览内容及内缩详情面板圆角 |
| `sidebarWidth` | 196–300 | 侧栏/堆叠导航宽度 |
| `gap` | 4–20 | 工作区间距和外沿留白 |
| `selectionMark` | 0–4 | 列表已勾选行的指示宽度；0 关闭 |
| `previewInset` | 0–16 | 详情面板内缩；可省略，默认为 0 |

`previewInset: 0` 延续分隔式详情，正数使用内缩面板。未显式声明画布字体、模板字号或 `views.metrics` 时，沿用用户设置。列宽和文件图标插件仍由原 owner 管理。

### 为浅色和深色分别配色

`light`、`dark` 必须同时提供或同时省略。省略时继承用户主题，默认包采用此方式。提供时，`seed` 生成宿主的语义色，`selected` 和 `ink` 分别用于文件选区背景与文字。

每种模式可独立提供 `navigation`、`inspector` 表面角色，字段均为 `background`、`ink`、`muted`。前者用于标签和侧栏，后者用于详情背景、正文和辅助信息。省略某角色时使用该模式的宿主主题。暮岚的深紫导航和连续浅紫详情来自这些字段。

`seed` 是色样，宿主按色样自身明度生成明暗表面，不会强制把 `light.seed` 变亮。希望浅色模式显示亮色底布时，选择明亮的色样；深色模式则选择深色样。

`skinPlugins.followTheme` 由宿主保存，默认 `false`。显式选择主题或调色后为 `true`，静态 banner 上的品牌图文仍保留作者配色。选中另一套皮肤或点“恢复皮肤默认配色”时设回 `false`。应用外观方案时按方案保存的值恢复。皮肤包不能自行修改此优先级。

所有颜色只接受 `#RRGGBB`。选区文字与背景、表面正文及辅助文字与对应背景的对比度均须达到 `4.5:1`，不满足时不能安装。

皮肤不申请文件、网络或执行权限。静态 SVG 与包结构在导入和持久化校验时检查；切换仅更新外观投影，不创建文件操作任务。

</spec-entry>

## 在仓库外修改后，用同一个宿主验收

在仓库根目录执行。这组回归以暮岚为基准：可在复制后、运行脚本前修改外部 `mulan.json`，保留其 ID `new.mulan`。

```sh
trial=$(mktemp -d)
mkdir "$trial/input"
cp plugins/skins/mulan.json "$trial/input/"
echo "$trial"
python3 -B scripts/check_plugin_ui.py \
  --skin-directory "$trial/input" \
  --output "$trial/result"
```

输出目录必须尚不存在。脚本先检查皮肤工具和文件引擎的依赖边界，再构建一次宿主。编译结束后为外部结构示例分配随机 ID，并从当前 `default.json` 生成只改 ID 和名称的完整原版副本。原版与副本逐项比较明暗、宽窄和标签方向几何，实际执行标签、搜索、导航、设置与选区操作。三种新结构在同一二进制安装并验证冷启动。画布覆盖 resize、双击、键盘、命令与热改恢复；文件视图覆盖行/表头/树/Miller/网格/详情和空载错，加载和错误使用确定状态快照，重试走真实读取。集合覆盖原 owner 和设置投影；旧五套皮肤继续回归导航、主题、双栏传送和工作集。整个过程不再重编译宿主。

脚本用两份隔离配置，各执行一次启动和重启。它在输出目录内生成 `skins/original.json` 等测试样包，热改草稿只写入 `scene-profile/skin-drafts/`，重启时仍从这里读取。无需在作者目录里准备 `clone.json`，也不要用 `examples/skins` 直接替代生成的测试样包。按报告定位失败场景：

| 报告 | 验收内容 |
| --- | --- |
| `skin-scenes.json` | 首次五套可选；组件树视图、条件操作及工具列重排；数据项模板的真实标签、文件拖放；导航集合的设置投影、目录与标签点击、横竖重排、空状态及宽窄明暗布局；外部包热更新、错误保留、取消与安装；三套皮肤的网格、双栏传送、路径历史及命名工作集；升级、重装与外观方案 |
| `skin-scenes-reload.json` | 确认外部组合包、完整组件树、数据项模板和导航集合改稿持久化；冷启动恢复工作集路径、比例和活动栏，在新标签打开并确认移除；恢复深色、图标及皮肤，删除方案后保留当前外观 |
| `skins.json` | 外部包安装与预览、浅深色和窄窗、目录树、标签、勾选、搜索、主题优先级和任务连续性 |
| `skins-reload.json` | 重启保留选择，禁用或卸载时回退 |

任务连续性使用同一 Services 暂时阻塞后台任务，切换后释放并确认成功，不执行额外文件写入。原生截图位于 `captures/skin-scenes/` 和 `captures/skins/`。需 macOS 活跃且独立的内屏；隐藏窗口直接派发事件，不激活桌面，也不代替系统文件选择器或 Windows 实机验收。
