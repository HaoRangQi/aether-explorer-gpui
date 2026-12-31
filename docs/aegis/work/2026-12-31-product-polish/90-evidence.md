# P12–P15：验收与隔离复跑

[操作步骤](../../plans/2026-12-31-product-polish.md) · [检查点](20-checkpoint.md)

## 验收结论 · 2026-12-31

`plugin` 分支从 `145427c` 到 `204e554`。P12 `1c262fa`、P13 `005e5fa`、P14 `11edae2`、P15 `204e554` 均已本地提交。使用方法见[中文](../../../usage.md)和[英文](../../../usage.en.md)，设计取舍见[架构复核](99-reflection.md)。

本机报告根目录为 `target/polish-final.7m0p9S/`。下表每个场景只取一次通过报告，合计 22 份、169 条完成记录。GPUI 在内建屏幕隐藏派发，报告均为 `passed=true`、`error=null`、`nativeWindowActivationExercised=false`。窗口日志核对 `show=false`；只验证窗口内的输入、实绘与无障碍树，不把它计作系统激活、实体鼠标或 VoiceOver 验收。

| 报告位置 | 场景与完成条数 | 通过标准 |
| --- | --- | --- |
| `last/<场景>/report.json` | 双栏 13、多栏 9、侧键 8、终端 5 + 重启 1、列宽 10 + 重启 1 | 方向、切栏、焦点、工作集、新开与切回、列宽及滚动轴隔离 |
| `last/<场景>/report.json` | 快捷传送 10、批次影响 6、粘贴撤销 9、暂存区 9 + 重启 5 | 不凭统计提交；确认前更换对象时不覆盖；跳过、改名、替换、取消后逐项核对磁盘 |
| `supplement/<场景>/report.json` | 目录工具 3、永久删除 4、操作审阅 3、结果定位 6、任务归属 5、皮肤工具栏 6 | 同名目录可区分，默认禁用永久删除，未聚焦 Enter 和 Esc 不删除；跨窗任务和剪贴板独立 |
| `joint/{skin-scenes,skins,skins-reload}.json`、`green/skin-scenes-reload.json` | 结构 31 + 重启 8、基础皮肤 16 + 重启 1 | P14 的结构重启报告沿用；其余三份用 P15 宿主复测。原版、访达 · 经典、夜航、竹序、暮岚、晴屿均检查过实图 |

- **视觉**：夜航图标轮廓从 1.004:1 提高到 7.77:1，竹序与镜像为 6.43:1，活动格均为 4.68:1。暮岚 900 × 600 的日期由越界的 131 px 改为可见的 72 px；底部轨道横滚后恢复完整时间。见 `joint/captures/`、`last/list-columns/shots/`。
- **磁盘**：三项中目标已有一项，跳过时只传两项；保留两者时两份内容都可读；移动替换只移走成功项；取消、目标被换时原内容或新对象保持不变，备注不动。暂存区 6 条引用对应 5 个来源：新增 4、来源重名 1，不能替换。见 `last/{transfer-impact,paste-undo,file-trays}/shots/`。
- **库与构建**：`visual-test` 宿主构建通过。`optimized.log` 中 GPUI 472/472 通过，含 4 个需提供夹具的用例；`core.log` 中 Core 的 8 套文件操作集成测试共 76/76 通过。格式检查与严格 Clippy 通过。覆盖率插桩使用 `opt-level=0`，光学管线的 250 ms 预算曾超时（`gpui.log`）；按项目默认 `opt-level=2` 复测全量通过，未改阈值。
- **覆盖率**：`coverage.py` 合并同版宿主和单测的 22 份 LLVM 数据。按 `git diff -U0 145427c 204e554 -- '*.rs'` 的新增或修改行，与 LCOV 的 `DA` 行号取交集，排除 `ui_test` 与 `#[cfg(test)]` 模块。生产代码命中 **880/911 行（96.60%）**；逐文件未命中行见 `changed-coverage.json`。这是本轮改动行，不是全仓覆盖率。
- **红测定位**：`red/skin-scenes.json` 复现选中轮廓过淡；`red15/` 复现批次计数缺失、同名目录歧义和删除范围缺失。`impact-red.log`、`receipt-red.log` 是摘要与回执单测的初始失败。列宽脚本旧断言误把收起浏览器的窗格当作 Miller 子列；调整定位后，父子列勾选与重启均通过。

## 准备阶段记录（历史断点）

准备时最后一次功能提交为 `1c262fa`。当时测试宿主编译成功，命令 78559 返回 1，失败来自产品断言。

- P12：`p12-4` 的双栏 13、多栏 8，`p12-5` 的皮肤工具栏 6、侧键 8、终端 5 及重启 1 已通过。菜单单测 5、严格 Clippy 通过。新增夜航与竹序栏头右键断言仍要跟随皮肤脚本验证。
- P13：在途文件均在 `crates/aether-gpui/src/`。实现为 `views/dual_pane.rs` 和 `views/dual_pane/{picker,scenes,split}.rs`；测试为 `ui_test/runner/{multi_pane,operation_guide}.rs`。共 6 个文件，新增 126 行、删除 29 行。不要把这部分当成准备文档一起提交。
- 旧失败 `p13-red` 为当前 D 栏未标识；`p13-route-red2` 已越过该断言。后者完成 2 组后报告 `missing transfer direction: A 栏「interaction-1798673041583」 → D 栏「destination」`。截图在候选行显示“窗格 D”，顶部只有“1 个已选项目”，没有完整来源和目标。不能只补 AX 文字。
- 本机证据根目录 `target/product-polish.0t78IB`。错误报告和画面在 `p13-route-red2/multi-pane/report.{json,png}`。准备目录 `prep.kZPyfH/` 内有 `P13-wip.patch` 和 `P14-六套皮肤复审.png`。补丁通过 `git apply --reverse --check` 核对，**现有文件已含这些改动，不要再次应用**。这些本机产物不是运行前提。

## P14 原图定位

中线旧样本位于 `target/midline-native.Be9NMP/x86-immutable/captures/`。原版与暮岚见 `skins/skin-default.png`、`skins/skin-mulan-compact.png`，其他见 `skin-scenes/` 下的 `qingyu-multi`、`yehang-tabs`、`zhuxu-compact`、`workset-mirrored` 及 `style-{arc,finder,explorer}-compact`。真正的访达对照用本轮 `p12-5/skin-chrome/shots/tools-compact.png` 和 `p12-4/multi-pane/shots/finder-rows-900.png`。

| 旧图 | 观测 | 复验要点 |
| --- | --- | --- |
| 夜航 2560 × 1600 | 以 (2317, 266) 为中心，按钮底色 #B9C9D5、图标 #A1CCE9，约 1.004:1 | 暗色已选按钮与活动格不能融在一起 |
| 竹序 1800 × 1300 | 以 (1557, 158) 为中心，按钮底色 #4C6456、图标 #296A4E，约 1.000:1 | 亮色及镜像布局都能看清分割线 |
| 暮岚 1800 × 1200 | 预览打开时右侧可见日期止于“2026-12-31 05” | 先确认是视口边缘还是单元格截断，不能强改用户列宽 |

坐标为原图物理像素。取中心 46 × 46 区域最常见两种 RGB，按 sRGB 线性化后用相对亮度比 `(L高 + 0.05) / (L低 + 0.05)` 初筛；新布局按实际按钮位置重取样，分开核对图标、活动格和背景。旧皮肤共 31 + 8 + 16 + 1 组，仅作历史基线。

P15 的目录比较旧图 `target/mid-folder-tools-qsSTxS/shots/sync-review.png` 已将“原片”“交付”放到长路径前，且逐项显示相对路径。新用例将两个末级目录都命名为“照片”，检查“原片/照片”和“交付/照片”可区分。

## 隔离复跑

在 macOS 的仓库根目录，将下方两个函数载入同一 zsh 会话，按需运行 `polish_ui p12` 至 `polish_ui p15`。准备阶段的本机副本未包含新增场景，以这里的函数为准。每次取本次 Cargo 报告的宿主，使用新目录，仅重启场景复用同一配置。

```zsh
polish_result() {
  local base=$1 name=$2
  awk '/^AETHER_UI_DISPLAY / {seen++; if ($0 !~ /^AETHER_UI_DISPLAY builtin [0-9]+ show=false$/) bad=1}
       END {exit (!seen || bad)}' "$base/$name.log" || return 1
  jq -e '.passed == true and .error == null and (.completed | type == "array" and length > 0)
         and .nativeWindowActivationExercised == false' "$base/$name/report.json"
}

polish_ui() (
  set -eo pipefail
  local base exe name profile
  local -a cases
  case "$1" in
    p12) cases=(mouse-history terminal-switcher terminal-switcher-reload) ;;
    p13) cases=(multi-pane dual-pane) ;;
    p14) cases=(skin-chrome list-columns list-columns-reload) ;;
    p15) cases=(folder-tools file-trays file-trays-reload transfer-impact operation-review
                quick-transfer quick-transfer-results quick-transfer-ownership paste-undo permanent-delete) ;;
    *) print -u2 '请选择 p12、p13、p14 或 p15'; return 2 ;;
  esac
  [[ $(git branch --show-current) == plugin && -f examples/skins/finder-classic.json ]] || return 1
  unset -m 'AETHER_*' || :
  mkdir -p target || return 1
  base=$(mktemp -d "$PWD/target/polish-$1.XXXXXX") || return 1
  print -r -- "$base"
  exe=$(cargo build --locked --offline -p aether-gpui --features visual-test --bin aether-gpui \
    --config 'profile.dev.package.aether-gpui.opt-level=0' \
    --config 'profile.dev.package.aether-gpui.debug=0' \
    --config 'profile.dev.package.aether-gpui.incremental=true' --message-format=json-render-diagnostics \
    | jq -er 'select(.reason == "compiler-artifact" and .target.name == "aether-gpui" and .executable != null) | .executable') || return 1
  [[ -x "$exe" ]] || return 1
  cp -c "$exe" "$base/aether-gpui" || return 1
  export GPUI_HEADLESS=1 GPUI_A11Y_ACTIVE=1 AETHER_UI_DISPLAY=builtin
  export AETHER_UI_WINDOW_MODE=direct-dispatch AETHER_SKIN_FIXTURES="$PWD/examples/skins"
  for name in "${cases[@]}"; do
    profile="$base/${name%-reload}"
    print -r -- "$name"
    AETHER_GPUI_DATA_DIR="$profile/profile" AETHER_FINDER_INBOX="$profile/inbox" \
      AETHER_UI_SCENARIO="$name" AETHER_UI_POLISH_CAPTURE_DIR="$base/$name/shots" \
      "$base/aether-gpui" --ui-smoke "$base/$name/report.json" > "$base/$name.log" 2>&1 || {
        tail -n 15 "$base/$name.log"; return 1
      }
    polish_result "$base" "$name" || { tail -n 15 "$base/$name.log"; return 1; }
  done
)
```

准备阶段已核对离线 Cargo 元数据、`visual-test`、zsh 语法、空环境及错误参数。用已有日志和 JSON 回放校验器：7 份通过报告接受，2 份失败报告拒绝。未用历史通过记录替代新实现的验证。**即使返回 true，仍要读 completed、查看对应截图和 AX，以及核对夹具磁盘结果。**

### P14 完整皮肤检查

```sh
out=$(mktemp -d "$PWD/target/polish-skins.XXXXXX") &&
  python3 -B scripts/check_plugin_ui.py --skin-directory plugins/skins --output "$out/review"
```

该脚本创建自己的 `original.json`、随机 ID 副本和热改草稿；不能把 `examples/skins` 直接给 `skin-scenes`。检查 `skin-scenes`、`skins` 两组及各自重启报告，再与访达的 `skin-chrome`、`multi-pane` 分开对照。

### P15 隔离样本

已准备 5 张不同的 JPEG 与一份不参与传送的文本。每项试验单独解压一次，只操作新目录。以下命令已用本机副本试解压，核对全部 6 个文件内容；没有启动应用或执行传送、删除。

```sh
sample="$PWD/target/product-polish.0t78IB/prep.kZPyfH/P15-隔离样本.zip"
case_dir=$(mktemp -d "$PWD/target/polish-files.XXXXXX") &&
  python3 -B -m zipfile -e "$sample" "$case_dir" &&
  printf '%s\n' "$case_dir"
```

- **目标同名**：“原片”有绿 A、蓝 B、紫 C；“交付”有红 C 和 `备注.txt`。选择三份原片应得到 2 项新增、1 项同名，备注保持不变。取消、跳过、保留两者、替换分别使用独立副本。
- **来源同名**：“参考”有橙 A。与绿 A 一起传送到初始“交付”时，两份来源同名，但目标没有 A。此时不能把来源冲突计成目标覆盖。
- 如果本机缓存不在，可用相同目录、文件名和互不相同的内容重建。自动化测试在自己的临时目录造数据，不读取这份本机压缩包。

### P15 隔离边界

- 只在新建的测试目录运行，使用独立的配置、收件箱和夹具。`visual-test` 加 `--ui-smoke` 在 `services/mod.rs` 选择按进程命名的文件剪贴板。
- `permanent-delete` 和列宽场景只用固定内屏的 `direct-dispatch` 隐藏入口；永久删除只针对脚本生成的文件。不要传入日常数据目录。窗口显示日志或隐藏派发报告缺失时，判定复跑失败。

### 实施后的定向检查

```sh
cargo test --locked --offline -p aether-core --lib -- settings::worksets
cargo test --locked --offline -p aether-core --test batch_transfer --test file_trays --test history_import --test operation_races --test operations --test permanent_delete --test permanent_delete_review --test quick_transfer
cargo test --locked --offline -p aether-gpui --features visual-test --lib -- \
  state::dual_pane state::transfer_target views::dual_pane views::operations views::native::tests::file_menu
cargo fmt --all -- --check
cargo clippy --locked --offline -p aether-gpui --features visual-test --lib --tests -- -D warnings
python3 -B scripts/check-docs.py
python3 -B docs/migration/tools/check_docs.py
```

全量 GPUI 库回归需指定 `AETHER_OFFICIAL_PLUGIN_DIR`、`AETHER_PLUGIN_HOST`、`AETHER_SURFACE_PACKAGE` 和 `AETHER_RIPPLE_PACKAGE` 对应的本地夹具，再运行 `cargo test --locked --offline -p aether-gpui --features visual-test --lib -- --include-ignored --test-threads=2`。

## EvidenceBundleDraft

- Artifact key: panes
- Type: verification
- Source: target/polish-p13.oq2ajz/multi-pane/report.json
- Summary: 005e5fa：四栏、工作集 9 组，dual-pane 13 组，GPUI 定向 25、Core 工作集 3 通过。复查了移动取消、复制与拖放字节、完整路径、键盘焦点、窄窗 3 条最近记录。
- Verifier: polish_ui p13、Cargo、实绘与 AX

## EvidenceBundleDraft

- Artifact key: visibility
- Type: verification
- Source: target/polish-final.7m0p9S/{green/skin-scenes,time/skins}.json
- Summary: 11edae2：夜航轮廓 7.77:1、竹序与镜像 6.43:1，激活格均为 4.68:1。暮岚 900×600 日期从 131 px 缩为 72 px，在底部轨道横滚后显示完整时间，不写列宽。结构/重启 31+8、皮肤/重启 16+1、访达工具栏 6、多栏 9、双栏 13。
- Verifier: check_plugin_ui.skins / smoke、截图 RGB 与 AX

## EvidenceBundleDraft

- Artifact key: impact
- Type: verification
- Source: target/polish-final.7m0p9S/last/transfer-impact/report.json；target/polish-final.7m0p9S/supplement/permanent-delete/report.json
- Summary: 204e554：取消、两种跳过、保留两者、移动替换、选择前换目标共 6 项通过。暂存区 9+5、快捷传送 10、粘贴 9、结果与归属 6+5、目录工具 3、操作审阅 3、永久删除 4 均通过。
- Verifier: 隐藏窗口 GPUI 输入、AX、截图与隔离文件内容

## EvidenceBundleDraft

- Artifact key: regression
- Type: verification
- Source: target/polish-final.7m0p9S/optimized.log；target/polish-final.7m0p9S/core.log；target/polish-final.7m0p9S/clippy.log；target/polish-final.7m0p9S/changed-coverage.json
- Summary: GPUI 默认优化 472/472，Core 文件操作 76/76。22 份隐藏报告共 169 条完成记录。格式和严格 Clippy 通过。145427c 至 204e554 的改动生产行命中 880/911（96.60%）。
- Verifier: Cargo、LLVM、隐藏窗口报告与日志
