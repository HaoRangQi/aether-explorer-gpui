# 用一个 JSON 文件制作界面皮肤

开发分支支持安装声明式皮肤包。皮肤改变原生组件的配色、形态和左侧导航组织；目录、标签、勾选、拖放、快捷键与文件操作仍由 Aether 管理。公开的 `1.0.1-beta` 安装包尚不包含这项能力。

## 安装暮岚或简约

1. 下载或复制[暮岚](../../plugins/skins/mulan.json)或[简约](../../plugins/skins/simple.json) JSON 文件。JSON 本身就是插件包，不必压缩，也不需要 Wasm。
2. 在“设置 → 插件 → 安装插件…”选择文件，也可使用“外观 → 界面皮肤 → 安装插件…”。安装成功只加入候选，不切换当前界面。
3. 在“外观 → 界面皮肤”点击对应预览应用。浅深色仍由外观模式控制。
4. 在“插件 → 我的插件”禁用或卸载活动皮肤后，立即回到 Aether 默认皮肤。重新启用只恢复候选，需要再次选择。

自带配色的皮肤临时覆盖原有主题颜色。切回 Aether 后恢复原来的主题、手动颜色和水平/垂直标签偏好；这些值不会被皮肤重写。活动皮肤内切换标签方向，记录在该皮肤自己的偏好中。

## 从默认包开始，不必修改 Rust

<spec-entry category="arch" keywords="skins,plugins,json,third-party" date="2026-12-29" source="crates/aether-core/src/skin_plugins.rs:12；crates/aether-gpui/src/views/skin.rs:39">

[默认 UI 的定义](../../plugins/skins/default.json)也使用同一协议，随应用编译为始终可用的回退包。将它复制到仓库外，修改 `id` 和 `name`，即可作为独立皮肤导入。`aether.default` 是保留 ID，不能覆盖或卸载。宿主不根据 `new.mulan`、`new.simple` 等 ID 选择渲染函数。

例如保存以下内容为 `new-skin.json`：

```json
{
  "schemaVersion": 1,
  "id": "new.my-skin",
  "name": "我的皮肤",
  "version": "1.0.0",
  "contributes": {
    "skin": {
      "layout": { "navigation": ["tabs", "sidebar"], "stack": true },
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

同 ID 再次安装会替换包内容，保留启停、当前选择和该皮肤的标签方向偏好；非法更新被整体拒绝，不替换旧包。包最多 `64 KiB`，最多安装 `16` 个外部皮肤。版本使用三段数字。未知字段会被拒绝。

### 选择宿主提供的布局槽位

`navigation` 必须恰好包含 `tabs` 和 `sidebar` 各一次，数组顺序就是导航顺序。`stack: true` 将两者放入同一左栏，并在没有该皮肤专属方向偏好时使用垂直标签。标签区随可见标签/分组行数增长，到上限后内部滚动，为目录导航留下空间。`stack: false` 使用分开的导航区；水平标签继续位于顶栏。

`banner` 可选，是包内的 SVG 字符串，显示在导航上方；矮于 `640 dp` 的窗口省略装饰，为操作留出空间。只接受带 `viewBox` 的静态几何，不能引用外部资源、CSS、脚本或实体；SVG 自身最多 `32 KiB`。示例见暮岚包。

目前可重排的槽位是左侧的标签和侧栏；文件区、顶栏、任务与状态栏仍由宿主组织。协议不支持任意 GPUI 渲染器、CSS、脚本或自由布局树。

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

每种模式可独立提供 `navigation`、`inspector` 表面角色，字段均为 `background`、`ink`、`muted`。前者用于标签和侧栏，后者用于详情背景、正文和辅助信息。省略某角色时使用该模式的宿主主题。暮岚的紫色导航、纸张式详情都来自这些字段。

所有颜色只接受 `#RRGGBB`。选区文字与背景、表面正文及辅助文字与对应背景的对比度均须达到 `4.5:1`，不满足时不能安装。

皮肤不申请文件、网络或执行权限。静态 SVG 与包结构在导入和持久化校验时检查；切换仅更新外观投影，不创建文件操作任务。

</spec-entry>

## 在仓库外修改后，用同一个宿主验收

在仓库根目录执行：

```sh
mkdir -p /tmp/new-aether-skins
cp plugins/skins/mulan.json plugins/skins/simple.json /tmp/new-aether-skins/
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

输出目录必须尚不存在，以免复用旧报告或覆盖已有数据。脚本先构建一次宿主，再从外部复制这三个包，并在测试目录内生成第四个独立 ID 的改稿：改变导航顺序、颜色、尺寸和 SVG，不再重编译宿主。所有包均通过实际插件安装消费路径。

验收包括安装不抢占、预览选择、目录/标签/勾选保持、三套浅深色截图、窄窗、皮肤专属标签方向、后台任务连续性、独立进程重启及禁用/卸载回退。任务连续性使用同一 Services 提交并暂时阻塞后台任务，切换后释放并确认成功；不执行额外文件写入。报告为 `skins.json`、`skins-reload.json`，原生截图位于 `captures/skins/`。需 macOS 活跃且独立的内屏；隐藏窗口直接派发事件，不激活桌面，也不代替系统文件选择器或 Windows 实机验收。
