# 设置控件：直接调节数值、颜色与路径

2026-12-03，设计分支 `design/ui-demo-review-20261202`，基线 `ae795a0`。本轮将常驻手填项改为直接控件，并整理设置页的底布、连续分组与当前值层次。

## 使用变化

13 项数值设置全部改为 MaterialSlider，当前值、单位、范围和恢复默认放在同一行组。三种视图缩放保持 10% 步进；布局尺寸、间距、不透明度、模糊和历史保留天数保持原整数范围。拖动只更新控件草稿，松手提交一次；键盘每步提交。历史清理在保留天数提交后触发，拖动途中不删除历史。

强调色及 15 项覆盖通过色块展开色相、饱和度和明度滑块，Hex 只作结果显示；单项覆盖可以恢复“跟随主题”。字体列表覆盖本机已安装字体，并提供系统字体复位。首页提供目录选择、当前目录和收藏；本地壁纸通过文件选择器设置，并显示当前来源和移除操作。

普通设置页面不常驻文本输入框。命令、启动脚本和远程壁纸来源进入明确的编辑弹窗，取消丢弃草稿，保存验证后写入原设置链。保存配色提供可直接确认的默认名称；同名更新保留原 ID。编辑禁用脚本保留禁用状态，待审核脚本在保存确认后启用。

设置底布与分类导航使用 `surface-container`，连续行和分组使用 `surface-container-lowest`，当前值与主操作使用主题强调色。外观首屏、真实文件预览、分类动效和 Reduce Motion 继续有效。

## 保存与状态归属

`settings/numeric.rs` 持有滑块展示约定和窗口局部控件；`settings/colors.rs` 复用 ColorPickerState；`settings/text_edit.rs` 复用既有 Dialog 与 form。持久数据仍由 Settings 和原 `set_setting` 管理。非拖动控件同步配色应用、导入、重载和其他入口变化，删除旧 `setting_inputs`／`setting_subscriptions` 后没有两套常驻输入缓存。

两个数值单元检查覆盖全部 13 项范围、默认值、越界拒绝和单位；两个文字编辑单元检查配色身份与覆盖、脚本禁用／审核状态和无效输入。原生专项补充拖动、保存次数、跨页、重载与可见控件验证。

## 实际画面

已逐张查看控件专项的浅色／深色 × 900×600／1200×800 × 尺寸／材质／历史／颜色，共 16 张原生截图。轨道、手柄、端点、数值与恢复入口完整；窄窗口按正文滚动，没有横向裁切或重叠。壁纸空来源摘要由“使用默认设置”修正为“未设置来源”，避免暗示已有默认壁纸。

| 查看内容 | 保留截图 |
| --- | --- |
| 布局尺寸与滑块 | [浅色 1200×800](settings-controls-captures/settings-controls-dimensions-light-1200.png)、[深色 900×600](settings-controls-captures/settings-controls-dimensions-dark-900.png) |
| 色相、饱和度与明度 | [浅色 900×600](settings-controls-captures/settings-controls-colors-light-900.png)、[深色 900×600](settings-controls-captures/settings-controls-colors-dark-900.png) |
| 历史保留天数 | [浅色 900×600](settings-controls-captures/settings-controls-history-light-900.png) |
| 用户现有配色的新版预览 | [樱粉外观首页](settings-controls-captures/pink-preview-restarted.png) |

控件专项画面来自隔离验收 profile，数值与配色是交互样本；专项截图为 Retina 2× 像素，窗口尺寸按 dp 表示。樱粉图直接采自沿用用户配置的预览窗口。外观首页、文件行为、深层配色和动效也通过本轮 MD3 回归。

## 验证结果

| 检查 | 结果 |
| --- | --- |
| 应用单元 | 94 通过、0 失败；包含新增 4 项控件／编辑合同检查。 |
| 控件专项 | [8 项通过](settings-controls-native.json)：13 项范围／步进／单位／复位、拖动松手单次保存、隔离历史清理、颜色覆盖、跨页重载、普通页面无输入、脚本编辑和 16 张实际截图。 |
| MD3 设置回归 | [9 项通过](settings-controls-md3.json)：主题预览、快速切色、拾色器、配色保存应用删除、覆盖恢复、空态、分类动效／Reduce Motion、开关键盘与返回文件。 |
| 缩放回归 | [7 项通过](settings-controls-zoom.json)：三视图几何、键盘／滚轮、Miller、输入范围、独立设置和新窗口恢复。 |
| 原生选择器 | [6 项通过](settings-controls-pickers.json)：终端名称、打开取消和重开、首页、壁纸、目录／多文件／保存取消。 |
| 主题与重启 | [主题 5 项](settings-controls-theme.json)及[同 profile 进程重启 1 项](settings-controls-reload.json)通过。 |
| 编译与静态检查 | 最终 visual-test build、应用 all-targets／all-features Clippy（`-D warnings`）、默认 feature 的 all-targets check、格式与差异检查通过。 |
| 文档与证据 | 文档检查器 12 项单元及正式相对链接、证据清单和 Aegis 索引检查通过。 |

六组原生报告共 36 项通过，均为 `passed: true`、`error: null`，进程退出 0。主要输入经实际 GPUI 窗口的事件派发；键盘点击含完整 KeyDown／KeyUp，系统选择器使用原生面板。报告中的通用 `input` 文案不把这些结果扩展为硬件鼠标或性能测量。

应用消费者已经完成验证；vendor 独立 lib 测试仍受前轮记录的既有缺失素材和类型错误阻断，本轮未修改 vendor，也未重跑该失败套件。工作台工具栏、文件网格、预览面板及玻璃探索保持后续范围。

最终预览沿用原独立 profile，在 2026-12-03 启动 PID `84924`、窗口 `131486`，打开 `Downloads/GKD-XA` 后进入设置外观页。实际画面和 DB 读取均确认樱粉 `#E8B2CD`、`mode=auto`、中文和 revision `8` 保留。预览继续运行供体验，正常安装包尚未替换。

## 本机复验

原始日志、AX、完整截图和隔离 profile 位于 `/Users/macos/Library/Application Support/orca/chat-scratch/7bc691934c8e355e8b92badf024b177c/settings-controls-20261203/`；唯一 Cargo target 为同级 `gpui-build/`。

设置 `CARGO_TARGET_DIR=<scratch>/gpui-build`、`CARGO_PROFILE_DEV_DEBUG=0`、`CARGO_PROFILE_TEST_DEBUG=0`、`CARGO_INCREMENTAL=0`、`CARGO_BUILD_JOBS=2` 后运行：

```sh
cargo +1.99.1 test --locked --offline -p aether-gpui --lib --features visual-test
cargo +1.99.1 build --locked --offline -p aether-gpui --features visual-test
cargo +1.99.1 clippy --locked --offline -p aether-gpui --all-targets --all-features -- -D warnings
cargo +1.99.1 check --locked --offline -p aether-gpui --all-targets
cargo +1.99.1 fmt --all -- --check
python3 -B -m unittest discover -s scripts -p 'test_check_docs.py'
python3 scripts/check-docs.py
git diff --check
```

原生运行设置 `GPUI_A11Y_ACTIVE=1`、隔离 `AETHER_GPUI_DATA_DIR`、`AETHER_UI_POLISH_CAPTURE_DIR` 和 `AETHER_UI_SCENARIO`，执行 `<scratch>/gpui-build/debug/aether-gpui --ui-smoke <report.json>`。场景依次为 `settings-controls`、`md3-settings`、`zoom`、`native-pickers`、`theme-sidebar`；最后用主题场景的同一 profile 运行 `theme-sidebar-reload`。每个场景独占原生窗口，构建与原生执行串行。

当前合同见 [DESIGN](../../DESIGN.md)与[设置 ADR](../aegis/adr/implemented/feature/2026-11-29-category-settings.md)。[首轮设置记录](md3-settings.md)保留其当时的输入方式与验证数据，当前控件以本记录为准。
