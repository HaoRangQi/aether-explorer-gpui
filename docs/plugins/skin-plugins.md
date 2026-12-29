# 用一个 JSON 文件制作界面皮肤

开发分支支持安装声明式皮肤包。皮肤改变完整界面骨架、区域组织和组件形态；主题只改变颜色。目录、标签、勾选、拖放、快捷键与文件操作仍由 Aether 管理。公开的 `1.0.1-beta` 安装包尚不包含这项能力。

## 在原版与暮岚之间切换

1. 下载或复制[暮岚 1.1.1](../../plugins/skins/mulan.json) JSON 文件。JSON 本身就是插件包，不必压缩，也不需要 Wasm。原版内置，始终可选。
2. 在“设置 → 插件 → 安装插件…”选择文件，也可使用“外观 → 界面皮肤 → 安装插件…”。安装成功只加入候选，不切换当前界面。
3. 在“外观 → 界面皮肤”点击对应预览应用。浅深色仍由外观模式控制。
4. 在“插件 → 我的插件”禁用或卸载活动皮肤后，立即回到 Aether 默认皮肤。重新启用只恢复候选，需要再次选择。

首次使用暮岚时可使用其默认配色；显式选择颜色主题或调整颜色后，两套皮肤都沿用该配色，不再被皮肤覆盖。外观页的“恢复皮肤默认配色”可重新使用暮岚的深紫导航与浅紫详情，不删除用户主题。浅深模式切换不改变这个选择。

暮岚使用固定竖向标签，标签药丸左右各留 `12 dp`。左栏的“目录／设备／标签”可切换导航面板；“更多导航”提供个人收藏、类型、位置与远程访问，沿用侧栏插件的排序和隐藏设置。设备面板内还可打开存储空间和操作历史。原版仍支持横向／竖向与宽度调整，切换不会重写原版偏好。

搜索默认只显示放大镜。点击或按 `⌘F`／`Ctrl+F` 展开并聚焦；窄窗仅在展开时增加搜索行。清空按钮保留输入框以便继续搜索；关闭或按 `Esc` 会清除筛选、收起输入框并返回文件区。输入为空时，移走焦点也会自动收起。

已安装旧称“岚”的包，可重新导入同 ID 的暮岚包更新名称和版本。旧版安装的简约等第三方包仍可使用，但不再作为产品的第三套皮肤交付。

## 从默认包开始，不必修改 Rust

<spec-entry category="arch" keywords="skins,plugins,json,third-party" date="2026-12-29" source="crates/aether-core/src/skin_plugins.rs:12；crates/aether-gpui/src/views/skin.rs:39">

[默认 UI 的定义](../../plugins/skins/default.json)也使用同一协议，随应用编译为始终可用的回退包。将它复制到仓库外，修改 `id` 和 `name`，即可作为独立皮肤导入。`aether.default` 是保留 ID，不能覆盖或卸载。宿主只按结构合同选择 Shell，不根据第三方包 ID 选择渲染函数。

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

### 选择两种完整结构

`layout.shell` 可选，旧包省略时为 `classic`。

- `classic`：原版的全宽标签顶栏、导航和主面板。`navigation` 必须恰好包含 `tabs` 和 `sidebar` 各一次，数组顺序是左侧导航顺序。`stack: true` 将两者放入同一左栏，默认竖向标签；`false` 使用分开的导航区。
- `sidebar`：左栏贯穿全高，包含窗口品牌区、山景、竖标签、可切换的真实目录树／导航分组与底部显示选项／历史。设备、标签为可见入口，其余分组从更多导航进入。右侧独立目录标题、路径／按需搜索／视图行，下方文件与详情分栏。标签固定竖向，工具收纳到更多菜单；`navigation`、`stack` 为旧协议兼容字段，不控制这套固定结构的顺序。

两种结构共用原标签、路径、文件视图、详情、任务、菜单和快捷键 owner。导航树使用 Core 目录扫描，后台读取，支持展开、折叠、导航、刷新与失败重试，不参与文件勾选。目录树不会在渲染线程访问文件系统。

`banner` 可选，是包内的 SVG 字符串，显示在导航上方；矮于 `640 dp` 的窗口省略装饰，为操作留出空间。sidebar 的品牌字和菜单叠在图上，使用皮肤对应模式的 `navigation.ink`／`muted`，作者需确保它们在 SVG 上可读；未声明时继承主题。装饰隐藏后品牌跟随主题。只接受带 `viewBox` 的静态几何，不能引用外部资源、CSS、脚本或实体；SVG 自身最多 `32 KiB`。示例见暮岚包。

结构是宿主提供的两个稳定组合合同，不支持任意 GPUI 渲染器、CSS、脚本或自由布局树。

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

`previewInset: 0` 延续分隔式详情，正数使用内缩面板。字体、字号、列表密度、列宽和文件图标仍沿用用户设置或各自的插件，不会被皮肤隐式修改。

### 为浅色和深色分别配色

`light`、`dark` 必须同时提供或同时省略。省略时继承用户主题，默认包采用此方式。提供时，`seed` 生成宿主的语义色，`selected` 和 `ink` 分别用于文件选区背景与文字。

每种模式可独立提供 `navigation`、`inspector` 表面角色，字段均为 `background`、`ink`、`muted`。前者用于标签和侧栏，后者用于详情背景、正文和辅助信息。省略某角色时使用该模式的宿主主题。暮岚的深紫导航和连续浅紫详情来自这些字段。

`skinPlugins.followTheme` 由宿主保存，默认 `false`，显式选择主题或颜色后为 `true`。为 `true` 时工作区使用现有主题 owner；静态 banner 上的品牌图文仍保持作者配色。该值不随皮肤切换、更新、重启或禁用丢失。选择“恢复皮肤默认配色”将其设回 `false`。皮肤包不能自行修改此优先级。

所有颜色只接受 `#RRGGBB`。选区文字与背景、表面正文及辅助文字与对应背景的对比度均须达到 `4.5:1`，不满足时不能安装。

皮肤不申请文件、网络或执行权限。静态 SVG 与包结构在导入和持久化校验时检查；切换仅更新外观投影，不创建文件操作任务。

</spec-entry>

## 在仓库外修改后，用同一个宿主验收

在仓库根目录执行：

```sh
mkdir -p /tmp/new-aether-skins
cp plugins/skins/mulan.json /tmp/new-aether-skins/
python3 - <<'PY'
import json
from pathlib import Path
package = json.loads(Path('plugins/skins/default.json').read_text())
package.update(id='new.clone', name='外部原版')
Path('/tmp/new-aether-skins/clone.json').write_text(json.dumps(package, ensure_ascii=False))
PY
python3 -B scripts/check_plugin_ui.py \
  --skin-directory /tmp/new-aether-skins \
  --output /tmp/aether-skin-check
```

输出目录必须尚不存在，以免复用旧报告或覆盖已有数据。脚本先构建一次宿主，再从外部复制暮岚和原版副本，并生成第三方独立 ID 的改稿：改变颜色、尺寸和 SVG，不再重编译宿主。所有包均通过实际插件安装消费路径。

验收包括安装不抢占、预览选择、目录/标签/勾选保持、原版与暮岚浅深色、整窗骨架几何、窄窗、竖标签留白与原版偏好恢复、真实目录树展开／折叠／导航、搜索展开／快捷键／清空／退出与路径空间恢复、设备／颜色和自定义标签／其余导航入口、主题换色不换结构与恢复默认配色、后台任务连续性、重启及禁用／卸载回退。任务连续性使用同一 Services 暂时阻塞后台任务，切换后释放并确认成功，不执行额外文件写入。报告为 `skins.json`、`skins-reload.json`，原生截图位于 `captures/skins/`。需 macOS 活跃且独立的内屏；隐藏窗口直接派发事件，不激活桌面，也不代替系统文件选择器或 Windows 实机验收。
