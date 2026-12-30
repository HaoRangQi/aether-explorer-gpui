# P5.2 通用导航集合 - Evidence

## 最终候选：2026-12-30

P5.2 首个导航集合切片已实现：外部 JSON 通过 `repeat/source/template` 遍历收藏、设备和标签投影，并横竖排版 `title/icon`。原导航按钮继续拥有身份、无障碍、焦点和点击，sidebar 继续拥有设置投影与标签异步读取。P5 总目标仍在进行。

### 行为与回归

| 检查 | 结果 | 证据 |
| --- | --- | --- |
| `aether-skin` 全测 | 18 通过 | `target/p5-collections-unit-final.log`；含 5 项集合安装、原子更新、作用域、预算和指南解析测试 |
| `aether-plugin-cli` 全测 | 8 通过 | 同上；CLI 使用相同解析器 |
| Core `--lib skin_plugins` | 5 通过 | `target/p5-collections-core.log` |
| Core `--test skin_surfaces` | 10 通过 | 同上；旧包及设置投影兼容 |
| GPUI `--lib` | 434 通过、4 忽略 | `target/p5-collections-gpui-tests.log`；已包含三个独立滚动句柄及 RevealFocus |
| Python 门禁单测 | 18 通过 | `python3 -m unittest scripts/test_check_plugin_ui.py` |
| 原生 `skin-scenes` | 23 通过 | `target/p5-collections-final/skin-scenes.json` |
| 原生 `skin-scenes-reload` | 7 通过 | `target/p5-collections-final/skin-scenes-reload.json` |
| 原生 `skins` | 16 通过 | `target/p5-collections-final/skins.json` |
| 原生 `skins-reload` | 1 通过 | `target/p5-collections-final/skins-reload.json` |

最终原生合计 47 项，执行命令：

```sh
python3 scripts/check_plugin_ui.py --skin-directory target/p5-templates-final/skins --output target/p5-collections-final
```

命令 exit 0，完整日志为 `target/p5-collections-final.log`。编译后才为集合样包分配随机 ID，同一宿主完成改稿、取消、恢复、安装与冷启动，无按包 ID 分派。原生输入为独立内屏隐藏窗口中的 GPUI pointer/key dispatch，未验收操作系统窗口激活。

集合场景覆盖：收藏文字/图标顺序；收藏和设备/标签相对文件区的位置；排序、隐藏及自定义真实目录；点击目录和后退；仅改 JSON 后收藏移右、标签从底部横条移为右侧竖列；自定义标签真实读取和结果；整组隐藏后的空反馈；非法来源保留最后有效稿、取消、恢复、安装和重启保留。测试恢复侧栏设置、Store 标签、窗口尺寸和原选区。

已实际查看最终 `captures/skin-scenes/` 下五张截图：`collections-wide.png`、`collections-revised.png`、`collections-dark.png`、`collections-compact.png`、`collections-empty.png`。900×720 窄窗中，文件区不少于 340 dp，右侧集合未越出窗口；列表其余列沿用原横向滚动。

### 反例与实现修正

- 协议反例先确认 `unknown variant repeat`，再实现受限来源与模板作用域。
- 原生反例 `target/p5-collections-red/skin-scenes.json` 确认协议已有而 `collection-favorites` 无绘制边界，新增运行时后转绿。
- 收藏、设备、标签使用独立滚动句柄，复用 RevealFocus 保持键盘焦点可见；不新增目录或选区状态 owner。
- 补充测试确认两个各自合法的 32 节点模板合并后仍受 UI 总计 64 节点约束；单模板预算不能绕开整体预算。
- 新增预算断言初次误将 DeclarationError 当作字符串，已改为检查 `detail`，最终协议/CLI 全测通过。

### 构建与交付

- `cargo clippy --locked --offline -p aether-skin -p aether-gpui --lib --bins -- -D warnings`：exit 0，见 `target/p5-collections-clippy.log`。全目标的两项既有测试 lint 继续见 P5.1 证据，本轮未扩改或重跑无关目标。
- `env CARGO_NET_OFFLINE=true AETHER_OUTPUT_DIR=target/p5-collections-app scripts/build-app.sh --debug`：exit 0，见 `target/p5-collections-build.log`。普通应用完成打包和 ad-hoc 签名；Finder helper 的既有 `NSFilenamesPboardType` 弃用告警保留。
- `target/Aether-Skins-P5.2-macOS-arm64.zip` 为 89,427,715 字节（约 85.3 MiB），包含应用、可编辑 `collections.json`、隔离启动器、说明及真实示例文件。
- 已使用 ditto 解压，严格递归签名验证通过；主程序为 arm64；启动器通过 `zsh -n` 且有可执行权限；样包与仓库样例一致，CLI 真实解析为 `studio.collections`。解压验证副本已送入废纸篓，保留试用包和验收报告/截图。
- 本机入口：`target/p5-collections-app/隔离试用.command`。设置保存在同目录 `.navigation-trial`，Finder inbox 同步隔离，使用 `--open` 打开随包示例。文件操作仍真实生效。未启动新试用窗口，未操作已有预览。
- 本轮 Rust 文件定向 `rustfmt --edition 2024 --config skip_children=true --check` 和 `git diff --check` 通过；`python3 scripts/check-docs.py`、Aegis `bundle` 与 `check --root .` 通过。
- Windows 实机继续暂缓；未新测覆盖率，不宣称达到 80%；无公证、发布、推送或合并。

### 架构与剩余边界

架构对齐：协议仍由 `aether-skin` 管理；模板仍用共享 Canvas；集合消费 `sidebar_groups()` 原设置投影并调用原 SidebarRow/MaterialButton/activate_sidebar/click_directory。新增协议不接受任意路径、脚本或自定义动作。每棵 UI 的来源唯一并与 sidebar 槽位互斥，防止重复交互身份。DESIGN、STATUS、作者指南及既有架构 ADR 已同步。

兼容路径继续保留：未声明 repeat 的包不受影响；旧槽位、未声明文件项模板的旧绘制和旧 Shell 仍有消费者。文件、窗口标签等其余集合容器、目录树/预览详情及完整画布尚未迁移；P5.4 有完整文件视图与旧包迁移证据后再退休旧文件绘制，P5.5 负责原版全窗口等权迁移与旧 Shell 退休。

## EvidenceBundleDraft

- Artifact key: native-red
- Type: test
- Source: target/p5-collections-red/skin-scenes.json
- Summary: 协议已接受 repeat，但原生反例确认 collection-favorites 无绘制边界；新增运行时后相同场景转绿。
- Verifier: codex

## EvidenceBundleDraft

- Artifact key: native-final
- Type: test
- Source: target/p5-collections-final
- Summary: 同一当前候选 23+7+16+1 共 47 项原生检查全部通过；五张最终集合截图已实际查看，含深色与 900×720 窄窗。
- Verifier: codex

## EvidenceBundleDraft

- Artifact key: regression
- Type: test
- Source: docs/aegis/work/2026-12-30-skin-navigation-collections/90-evidence.md
- Summary: 协议 18、CLI 8、Core 5+10、GPUI 434（4 忽略）、Python 18 通过；生产 Clippy、定向格式及 diff 检查通过。
- Verifier: codex

## EvidenceBundleDraft

- Artifact key: delivery
- Type: artifact
- Source: target/Aether-Skins-P5.2-macOS-arm64.zip
- Summary: 89,427,715 字节 ZIP 解压后严格签名、arm64、启动器语法与权限、样例一致性通过。设置与 Finder inbox 隔离，未打开新试用窗口。
- Verifier: codex

## EvidenceBundleDraft

- Artifact key: docs
- Type: check
- Source: docs/aegis/work/2026-12-30-skin-navigation-collections
- Summary: 文档链接/spec/evidence/索引及 Aegis bundle/check 通过；DESIGN/STATUS/指南/既有 ADR 与当前运行时一致。
- Verifier: codex
