# P5 独立 UI 运行时完整迁移 - Evidence

## 交付入口

- ZIP：`target/Aether-Skins-P5-macOS-arm64.zip`，85.9 MiB。解压后双击 `p5-complete-app/隔离试用.command`，配置与缓存使用该目录的 `.p5-trial`。文件操作仍会真实修改文件，先用随包“示例文件”。
- 源码：原版 `plugins/skins/default.json`；新样包 `examples/skins/{arc,finder,explorer,canvas,workspace,surfaces}.json`；作者指南 `docs/plugins/skin-plugins.md`。
- 完整包同时提供只改 ID／名称的 `original.json`、全部可编辑样包、随包皮肤与独立启动器。不直接启动应用，不使用用户现有配置。

## 最终候选的检查

| 检查 | 命令与结果 | 证据 |
| --- | --- | --- |
| Rust 全量相关回归 | `cargo test --locked --offline -p aether-skin -p aether-gpui -p aether-core -p aether-plugin-cli`，exit 0；87 组、1019 通过、5 忽略，0 失败；含 GPUI 439 通过、4 忽略 | `target/p5-delivery-regression.log` |
| 生产 Clippy | `cargo clippy --locked --offline -p aether-skin -p aether-gpui --lib --bins -- -D warnings`，exit 0 | `target/p5-delivery-clippy.log` |
| 改动文件格式 | `xargs rustfmt --edition 2024 --config skip_children=true --check < target/p5-rust-files.txt`，exit 0 | `target/p5-delivery-format.log` |
| Python 脚本回归 | `python3 -m unittest discover -s scripts -p 'test_*.py'`，exit 0；118 项，109 通过、9 个 Windows 项跳过 | `target/p5-delivery-python.log` |
| 原生场景 | `python3 scripts/check_plugin_ui.py --skin-directory target/p5-collections-final/skins --output target/p5-delivery-native`，exit 0；skin-scenes 31、reload 8、skins 16、reload 1，共 56 项通过 | `target/p5-delivery-native.log` 与同目录 JSON 报告 |
| 普通应用构建 | `CARGO_NET_OFFLINE=true AETHER_OUTPUT_DIR=target/p5-complete-app ./scripts/build-app.sh --debug`，exit 0；非 visual-test arm64 | `target/p5-delivery-app.log` |
| ZIP 解压校验 | `python3 target/p5-finalize-package.py`，exit 0；21 个 JSON 经当前 CLI 解析，保留 ID 的 default 逐字核对；全部样包、指南链接、预装插件、启动器权限／语法、严格签名、arm64 与宿主齐全 | `target/p5-delivery-package.log` |
| 文档 | `python3 scripts/check-docs.py`，exit 0；链接、spec、证据与索引通过 | `target/p5-delivery-docs.log` |
| Aegis 结构 | `aegis-workspace.py bundle --root . --work 2026-12-30-skin-runtime-completion` 与 `check --root .`，exit 0 | `target/p5-delivery-bundle.log`、`target/p5-delivery-aegis.log` |

非定向 rustfmt 递归发现 `contextmenu.rs`、`settings/search_catalog.rs`、`tabs/mod.rs` 的既有格式差异，未改无关文件；本任务所有改动 Rust 文件定向检查通过。覆盖率百分比未测量。

## 原生验收与实际画面

宿主只构建一次，随后分配随机第三方 ID 并生成原版副本；安装、改稿、取消、安装冷启动使用同一二进制。隐藏窗口在内屏运行，真实 GPUI 指针／按键分派，不抢用户窗口或模拟系统激活。

- 原版与只改 ID／名称的副本逐项对比宽／窄、明／暗、横／竖标签几何，并执行标签、设置、选区、路径历史和搜索。
- Arc／访达／资源管理器式样包验证当前活动标签、宽／暗／窄布局、文件真实操作和持久化；有方向切换能力时保留偏好，固定结构从活动节点解析方向。
- 画布验证拖动与键盘 resize、双击、Escape、局部状态、命令、热改／无效改稿／恢复；全部导航、树、标签、历史、任务与文件集合连接原 owner。
- 完整文件模板验证行高缩放、表头与列、树、Miller、网格、预览详情、空／加载／错误／真实重试。加载与错误使用确定状态快照，不把不稳定网络当反例。
- 旧 Composition／非画布树继续热改、安装和恢复；旧五套皮肤继续验证抽屉、宽窄搜索、双栏传送、独立历史和工作集。Transfer 还断言 70 dp 轨道及按钮纵向排列。

实际查看三结构宽／暗／窄、原版／副本、文件模板与旧场景。最终修正后的 `target/p5-delivery-native/captures/skin-scenes/{qingyu,yehang}.png` 确认品牌完整、横顶栏导航和窄竖轨正确；三结构的标签可见，明暗与 seed 合同一致。重要截图保留在同目录的 `style-*`、`original-*`、`canvas-*`、`surfaces-*`、`workspace-*` 和 `workset-*` 中。

## 架构、范围与未覆盖项

修复了自由画布与文件视图仍被旧预绘结构限制的问题，退休旧 Shell／Composition／文件项的平行绘制；只保留旧 JSON 的纯数据兼容投影。架构对齐、ADR 基线闭环与复杂度检查见 `99-reflection.md`。依赖方向检查由原生脚本先执行，生产没有按样包 ID 绘制的分支。

Windows 实机按用户要求暂缓；系统窗口激活、硬件鼠标映射与 Developer ID 公证不在本轮范围。没有推送、发布、合并，也没有操作用户既有预览。当前 macOS 使用本地 ad-hoc 签名。

目标闭环：完整 P5 的功能、兼容迁移、验收与隔离包均已满足；剩余平台项属于明确暂缓范围。置信度 B：当前 macOS 有直接原生与回归证据，Windows／系统激活边界保持显式。

## 历史反例：画布

- `target/p5-canvas-red.log`、`target/p5-canvas-boundaries-red.log`：协议缺失和边界 RED。
- `target/p5-canvas-consumer-check.log`：初次真实消费者编译通过。
- `target/p5-canvas-native.log`、`target/p5-canvas-native2.log`：样包漏 geometry、sidebarWidth 不符合旧合同；直接修正样包，不放宽旧限制。
- `target/p5-canvas-native3.log`：skin-scenes / reload / skins / reload 全部通过，新增布局/局部状态/命令和主题/热改/恢复两项。
- `target/p5-canvas-native3/captures/skin-scenes/canvas-wide.png`、`canvas-drawer.png` 已实际查看；绘制及层级可用。

## 历史反例：剩余集合

- `target/p5-runtime-collections-red.log`：未知 types/history，实际安装失败。
- `target/p5-runtime-protocol.log`：aether-skin 全部通过，canvas 5、collections 5、runtime_collections 2、templates 5、ui 4、shell 3、lib 1，共 25 项。
- `target/p5-runtime-consumer-check.log`：包含 visual-test 的真实消费者通过。
- `target/p5-runtime-native.log`：早期进行中的切片，不作为最终通过证据；以本页最终候选报告为准。

以下 EvidenceBundleDraft 及同名 sidecar 保留各次反例的原始判断；其中“修复中”指当时状态，最终状态以本页检查表为准。

## EvidenceBundleDraft

- Artifact key: full-window-protocol
- Type: test
- Source: target/p5-structures-protocol.log
- Summary: 通用画布、全部集合、文件视图、完整原版 JSON 和三结构样包的安装解析测试通过
- Verifier: cargo test --locked --offline -p aether-skin

## EvidenceBundleDraft

- Artifact key: resize-focus-red
- Type: test
- Source: target/p5-completion-native4.log
- Summary: resize 拖动与键盘已通过；Escape 焦点验收失败，确认浮层需阻断底层文件命中，当前修复中
- Verifier: 隐藏内屏真实事件场景

## EvidenceBundleDraft

- Artifact key: visual-regression-red
- Type: test
- Source: target/p5-completion-native8/skin-scenes.json
- Summary: 实际截图显示新结构横标签缺失与样包明暗反转；旧全景场景 Missing device drawer，定位为 NavigationShortcuts 将父 row 当成竖向 rail 的参数倒置；兼容输入与业务 owner 不需更改
- Verifier: 隐藏内屏真实绘制与点击；views/chrome/sidebar/panels.rs:5 对照 skin_tree/host.rs:29

## EvidenceBundleDraft

- Artifact key: sample-tone-red
- Type: test
- Source: target/p5-sample-tone-red.log
- Summary: 新样包 light.seed 实际生成深色底布，原生截图确认；色样反例 studio.arc light seed is dark。修样包颜色，不改变现有主题按色样自身明度的合同
- Verifier: cargo test --locked --offline -p aether-gpui --lib structural_samples_use_matching_light_and_dark_seed_tones

## EvidenceBundleDraft

- Artifact key: tab-axis-red
- Type: test
- Source: target/p5-tab-axis-red/skin-scenes.json
- Summary: 固定横标签继承无关用户方向的原生 RED；当前以活动树和 TabLayout 能力解析，不按 ID 分派
- Verifier: python3 scripts/check_plugin_ui.py --skin-directory target/p5-collections-final/skins --output target/p5-tab-axis-red

## EvidenceBundleDraft

- Artifact key: legacy-visual-red
- Type: test
- Source: target/p5-completion-final/skins.json
- Summary: 旧宽窗搜索断言及实际 Transfer 截图暴露兼容投影缺陷；保留旧宽窗合同，Transfer 显式 70dp 列与原生几何断言
- Verifier: 原生真实场景和截图检查，未以弱化断言放行

## EvidenceBundleDraft

- Artifact key: final-rust
- Type: test
- Source: target/p5-delivery-regression.log
- Summary: 最终候选 Rust 87 组：1019 通过、5 忽略，0 失败；GPUI 439 通过、4 忽略；生产 Clippy 与改动文件定向格式 exit 0
- Verifier: cargo test --locked --offline -p aether-skin -p aether-gpui -p aether-core -p aether-plugin-cli

## EvidenceBundleDraft

- Artifact key: final-package
- Type: artifact
- Source: target/p5-delivery-package.log
- Summary: 普通非 visual-test arm64 应用已重建；85.9 MiB ZIP 解压后严格签名、启动器、全部样包内容与 21 个可安装 JSON、全部预装插件资源检查通过
- Verifier: CARGO_NET_OFFLINE=true AETHER_OUTPUT_DIR=target/p5-complete-app ./scripts/build-app.sh --debug；python3 target/p5-finalize-package.py

## EvidenceBundleDraft

- Artifact key: final-native
- Type: test
- Source: target/p5-delivery-native.log
- Summary: 最终候选四组原生全绿：skin-scenes 31、reload 8、skins 16、reload 1，共 56 项；实际核对标签、明暗、窄竖轨、品牌和宽窄搜索画面
- Verifier: python3 scripts/check_plugin_ui.py --skin-directory target/p5-collections-final/skins --output target/p5-delivery-native
