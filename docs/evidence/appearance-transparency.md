# 背景透明度与玻璃选项验收

<spec-entry category="quality" keywords="appearance,rgba,opacity,glass,verification" date="2026-12-05" source="基线 7ebf67b；本轮源码、实际测试与隔离窗口截图">

## 使用入口与效果

在“设置 → 外观 → 高级颜色”展开“文件区与面板背景”，可选择“不透明／透明玻璃／全透明”，也可用不透明度滑块设置 0–100%。透明玻璃预设为 16%，随后可继续调节。全部 15 项颜色支持 alpha，7 项背景提供玻璃预设。恢复按钮同时恢复主题颜色和透明度；保存、配色库、导入导出均保留 alpha。

全局 0% 不再添加最低 8%／12% 的壁纸着色；原生 macOS 使用 Clear 材质。显式颜色覆盖使用自己的 alpha，不被全局 0% 抵消。自动增加底色的文字对比度策略改为显式开关，默认关闭；关闭时不执行逐像素对比度扫描。系统降低透明度、高对比度和材质失败仍使用实体背景。

## 自动检查

| 命令或检查 | 结果 |
| --- | --- |
| `cargo test --workspace --features ui-profiler --locked --quiet` | exit 0；61 个 suites，528 passed，0 failed，4 ignored；[完整输出](appearance-transparency/workspace-tests.log) |
| `cargo clippy --workspace --all-targets --features ui-profiler --locked --quiet -- -D warnings` | exit 0 |
| `cargo xwin clippy --workspace --exclude aether-platform-macos --all-targets --features ui-profiler --target x86_64-pc-windows-msvc --locked --quiet -- -D warnings` | exit 0 |
| `cargo build -p aether-gpui --features ui-profiler --locked --quiet` | exit 0；Mach-O arm64 |
| `cargo xwin build -p aether-gpui --target x86_64-pc-windows-msvc --locked --quiet` | exit 0；PE32+ x86-64 |
| `cargo fmt --all -- --check`、`git diff --check` | exit 0 |
| `python3 -B scripts/check-docs.py`、Aegis workspace helper `check` | exit 0；链接、证据清单与索引通过 |

新增回归覆盖全部颜色的 RGBA、无效值的原子拒绝、强调色六位兼容、Store/导入导出/配色库、主题 alpha、全局零底色及显式颜色优先级。实际先失败的证据为 [core RED](appearance-transparency/core-red.log) 和 [theme RED](appearance-transparency/theme-red.log)。首次 Clippy 发现测试 literal 大小写混用，改正后通过。

## 实际窗口

在隔离配置中运行：

```sh
env AETHER_GPUI_DATA_DIR=/tmp/aether-transparency-profile-r2 \
    GPUI_A11Y_ACTIVE=1 AETHER_UI_SCENARIO=appearance-transparency \
    AETHER_UI_POLISH_CAPTURE_DIR=/tmp/aether-transparency-ui-r2 \
    target/debug/aether-gpui --ui-smoke /tmp/aether-transparency-ui-r2/report.json
```

[最终结果](appearance-transparency/report.json)：passed=true、16,136 ms、4 个 marker、error=null。通过实际设置入口选择玻璃，将滑块调至 30%，再调色相并回读数据库；切到全透明后返回文件页，确认当前页、面板 alpha 与实际图像；最后恢复主题。

- [原不透明面板](appearance-transparency/opaque-panel.png)与[全透明面板](appearance-transparency/clear-panel.png)：已目视确认壁纸条纹贯穿文件列表和空白区，普通行不再重复绘制底色。
- [颜色控件](appearance-transparency/color-controls.png)：棋盘格色样、三种快捷选择、30% 不透明度及 HSL 控件可见且可操作。
- [macOS 原生设置页](appearance-transparency/native-settings.png)：实际窗口显示“原生 Liquid Glass 已启用”。[原生文件页](appearance-transparency/native-files.png)捕获于独立预览配置的后续调色状态，文件面板颜色为 `#EEFCFD87`、应用背景为 `#E3F1EB00`；原生效果截图不作为壁纸像素对照。

首轮 [UI 失败](appearance-transparency/initial-ui-failed.json)停在恢复主题：重新进入设置后折叠状态已重置，旧 probe 点空。场景修正为先展开高级颜色；截图前实际绘制，并确认文件页。首轮还暴露全透明大面板仍做对比度扫描而触及 250 ms 截止，修正为关闭自动增强时跳过扫描，未放宽预算。最终 [运行日志](appearance-transparency/ui-run.log)含 12 个 CPU 样本，最大 149 ms，无玻璃失败。

窗口场景使用 GPUI 事件派发和既有测试帧推进器。macOS 原生窗口另由 cua-driver 观察；Windows 原生桌面、GPU 与混合 DPI 尚待目标机器验收。交叉编译产物为 debug 验证程序。

用户要求保留当前新版预览窗口及其配色，继续运行独立配置 `/tmp/aether-transparency-native-profile`。清理 Cargo 缓存共 21,761 个文件、11.6 GiB；恢复最新宿主与 Windows 验证二进制，`target` 从 12,331,876 KiB 降至 388,976 KiB。正在使用的预览配置、测试目录与壁纸资源保留。

## 架构与维护

架构对齐：Settings → 主题颜色 → 现有界面／玻璃流水线，保持单一设置与材质 owner。继续使用三个光学槽，透明文件面板仅扩大原中部槽；无新增渲染器、数据库或依赖。合同同步至 DESIGN、[原玻璃 ADR](../aegis/adr/implemented/architecture/2026-12-05-wallpaper-glass-port.md)及[实施计划](../aegis/plans/2026-12-05-appearance-transparency.md)。

已删除高级颜色 RGB-only 提交路径、原生 Regular 样式、强制最低着色及文件面板重复底色。保留强调色不透明 seed、已有实体回退和显式开启的对比度增强，分别承担既有兼容、系统辅助功能和用户可选可读性职责。

复杂度小幅增加：解析与预设放入独立模块；`settings.rs` 为 928 行（+6），`pipeline.rs` 为 1497 行（+28，含新增测试）；`integration.rs` 从 781 增至 806 行（含测试），新增内容仍属于既有布局／材质接线。治理建议 monitor：再次扩展 integration 时优先迁出其测试或布局请求构造，避免扩大 owner。宿主行为与回归有直接证据；Windows runtime 保留待验，置信度 B。

</spec-entry>

<spec-entry category="quality" keywords="appearance,color-groups,layout,verification" date="2026-12-05" source="基线 15ad00c；crates/aether-gpui/src/views/settings/appearance.rs；appearance-transparency/color-groups-report.json">

## 高级颜色分组追加验收

高级颜色按用途分成四组，标题直接显示；组内沿用宽窗三列、窄窗两列。原有 15 个设置键、中文标签和控件均保留。

| 分组 | 设置项 |
| --- | --- |
| 文字 | 主要文字、辅助文字、选中文字、悬停文字 |
| 背景 | 应用背景、文件区与面板背景、搜索框背景、选中背景、悬停背景 |
| 图标与标签 | 图标、活动图标背景、标签选中 |
| 边框与效果 | 边框、分隔线、阴影 |

本次布局修改的宿主构建、Windows 交叉构建、`cargo fmt --all -- --check` 和差异空白检查均 exit 0。前文 528 项测试属于基线透明度实现。本次复用 `appearance-transparency` 窗口场景，在隔离配置 `/tmp/aether-color-groups-profile` 中运行，[结果](appearance-transparency/color-groups-report.json)为 passed=true、27,849 ms、4 个 marker、error=null；玻璃预设、alpha/HSL 与持久化、透明文件区及恢复主题路径均通过。

已查看 [1200×820 三列布局](appearance-transparency/color-groups.png)、[900×700 两列布局](appearance-transparency/color-groups-narrow.png)和[展开的背景控件](appearance-transparency/color-groups-controls.png)：四组标题清楚，窄窗可继续滚动，背景控件仍显示玻璃选项和 30% 不透明度。本节截图来自独立测试窗口；用户预览使用原配置重新打开分类版，保留已有配色。

</spec-entry>
