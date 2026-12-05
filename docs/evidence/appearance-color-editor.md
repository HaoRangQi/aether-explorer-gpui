# 直观调色盘与配色配置验收

<spec-entry category="quality" keywords="appearance,color-editor,palettes,verification" date="2026-12-05" source="053b816；本轮源码、隔离窗口场景及截图">

“设置 → 外观”的高级颜色下方常驻配色配置，包含保存、重置和已保存配置的选择。配置项显示名称、五个色样和单选标记；上方显示当前配置，改动后显示未保存。更多配色只保留内置预设。15 项高级颜色的分类不变。

展开任意颜色即可使用二维色盘、彩虹色相条和棋盘透明度条；强调色保持不透明。色样与 Hex 跟随草稿，松手提交，键盘每步提交。透明玻璃和全透明快捷入口继续保留。

## 实际交互

先在旧布局运行新场景取得 [RED](appearance-color-editor/red.json)：更多配色关闭时找不到保存入口。最终 [窗口报告](appearance-color-editor/report.json) passed=true，覆盖 5 组路径：

- 更多配色关闭时可见保存配置入口，且位于高级颜色之后。
- 二维色盘拖动期间存储不变，松手只增加一次 revision，RGBA 的 alpha 保留。
- 保存“海蓝玻璃”和“玫瑰玻璃”，选择前者恢复全部覆盖、清空快照中缺失项、同步打开的色盘和使用状态。
- 拖出边界夹取到黑色，键盘继续调色保留原色相；丢失 mouse-up 后由无按键移动结束草稿，随后配置选择仍正常同步。
- 浅色、深色、宽窄布局及删除配色。

已检查实际渲染：[浅色](appearance-color-editor/color-editor-light.png)、[窄窗](appearance-color-editor/color-editor-narrow.png)、[深色](appearance-color-editor/color-editor-dark.png)、[两套配置选择](appearance-color-editor/saved-palettes.png)。色盘具有白色、纯色相和黑色三个端点，透明度条的棋盘格直接呈现透明程度。

复现命令：

```sh
env AETHER_GPUI_DATA_DIR=/tmp/aether-color-editor-final-profile \
    GPUI_A11Y_ACTIVE=1 AETHER_UI_SCENARIO=appearance-color-editor \
    AETHER_UI_POLISH_CAPTURE_DIR=/tmp/aether-color-editor-final-ui \
    target/debug/aether-gpui --ui-smoke /tmp/aether-color-editor-final-ui/report.json
```

[settings-controls](appearance-color-editor/settings-controls.json) 全场景 passed=true，包含数值控件、颜色松手保存、覆盖保留、恢复主题等既有合同。[md3-settings](appearance-color-editor/md3-settings.json) 的 6 个前置 marker 通过，包含内置预设、保存取消、建议名称、保存/应用/删除、主题恢复及宽窄布局；随后 Reduce Motion 测试失败，观测偏移仍为 12。该测试直接设置 GPUI 的 reduce_motion，但现有 `views/appearance/native.rs:93` 会按系统偏好覆盖它；本轮未修改系统策略或动效实现。该完整场景不能标记全通过。

[壁纸玻璃场景](appearance-color-editor/glass-window-unavailable.json) 停在初始可见状态等待，尚未到颜色操作。随后 cua-driver 观察现有窗口返回 `screen_locked`，无 AX 树且拒绝窗口输入；需解锁后重跑这项可见窗口验收。原生预览窗口及用户配置 `/tmp/aether-transparency-native-profile` 保留。

## 编译与维护

2026-12-05 追加紧凑列表：[窗口报告](appearance-color-editor/compact-report.json) passed=true，6 markers，41640 ms。配置项最小高度 48 px，宽窗 3 列、窄窗 2 列；列表最多 160 px，超出后内部滚动。验证 3、10、20 套配置、长名称、滚动隔离及末项选择/删除；保留完整无障碍名称和原有色盘同步链。实际截图：[3 套](appearance-color-editor/saved-palettes-3-1200.png)、[20 套](appearance-color-editor/saved-palettes-20-1200.png)、[窄窗选择末项](appearance-color-editor/saved-palettes-20-900-selected.png)。追加修改的宿主 build、all-targets Clippy 和 Windows 交叉 build 均 exit 0。

`cargo test -p aether-gpui --lib --features ui-profiler --locked --quiet`：239 passed、0 failed。新增转换测试覆盖 HSV 角点、RGBA 往返和灰阶；配色测试覆盖全部 15 项、alpha、大小写与缺失覆盖的恢复。

`cargo clippy -p aether-gpui --all-targets --features ui-profiler --locked --quiet -- -D warnings`、宿主 `cargo build -p aether-gpui --features ui-profiler --locked --quiet`、`cargo xwin build -p aether-gpui --target x86_64-pc-windows-msvc --locked --quiet` 均 exit 0。Windows 为交叉编译验证，未做目标系统桌面验收。

架构对齐：Settings 仍是唯一持久状态，沿用既有 palette schema、同名替换、批量校验和保存链。当前配置由颜色快照匹配派生，不增加持久 active ID。局部 HSV 与 base Slider 只承担交互草稿。已删除旧四条 HSL 滑块和更多配色内的保存区；DESIGN 与实施计划同步。

复杂度合理增加：新增状态、二维平面、彩色条与配置列表四个职责明确的小模块，单个模块不超过 250 行；colors.rs 从 278 行降为约 194 行，catalogs.rs 删除 123 行混合的保存 UI。settings.rs 和 runner.rs 只增加模块/路由声明，没有新增跨 800 行文件。维护建议为继续保持这些职责边界；无需新增 ADR。验收置信度 B，原生预览刷新和壁纸玻璃可见验收依赖解锁。

</spec-entry>
