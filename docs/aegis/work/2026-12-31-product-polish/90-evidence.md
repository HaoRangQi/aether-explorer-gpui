# P13–P15：接续证据与复跑手册

[操作步骤](../../plans/2026-12-31-product-polish.md) · [检查点](20-checkpoint.md)

## 从哪里接着做

2026-12-31，`plugin`，最后一次功能提交 `1c262fa`。上次测试宿主编译成功，命令 78559 返回 1。工作区可以读写；失败来自产品断言。当前只做准备，未再构建或启动应用。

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

P15 的目录比较旧图 `target/mid-folder-tools-qsSTxS/shots/sync-review.png` 已将“原片”“交付”放到长路径前，且逐项显示相对路径。下一步先测相同末级名称和窄窗，不预设整个弹窗必须改版。

## 隔离复跑 · 放开实施后使用

在 macOS 的仓库根目录，将下面两个函数载入同一 zsh 会话。本机已有副本，可以直接 `source target/product-polish.0t78IB/prep.kZPyfH/polish.zsh`。按阶段只跑对应的 `polish_ui p13`、`polish_ui p14` 或 `polish_ui p15`。每次取本次 Cargo 报告的宿主，使用新目录，仅重启场景复用同一配置。不使用 `cargo clean` 或会清空构建缓存的脚本。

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
    p13) cases=(multi-pane dual-pane) ;;
    p14) cases=(skin-chrome multi-pane) ;;
    p15) cases=(folder-tools file-trays file-trays-reload) ;;
    *) print -u2 '请选择 p13、p14 或 p15'; return 2 ;;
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

- `polish_ui p15` 覆盖目录比较、去重取消、暂存区同名冲突和重启，**不含全部 P15 用例**。暂存区多来源不能借用当前栏作来源。检查 `file_trays.rs` 里 5 个去重来源与 6 条引用的区别。
- `operation-review`、`quick-transfer`、`paste-undo` 尚未列入 `ui_test/runner.rs` 的隐藏派发报告分支；不能把字段缺失当成 false。先核对各调用路径、隔离剪贴板与窗口日志，只在确实未激活时标记隐藏派发，再纳入上述列表。文件剪贴板隔离由 `services/mod.rs` 中 `visual-test` 加 `--ui-smoke` 的命名剪贴板提供。
- `permanent-delete` 在 `ui_test.rs` 明确排除默认隐藏模式。不要直接启动它。先用核心临时目录测试和隐藏弹窗的取消用例；正式复跑前，单独验证受限的 direct-dispatch 入口与报告。未满足条件则保持待验，不触碰日常窗口或真实用户文件。

### 实施后的定向检查

```sh
cargo test --locked --offline -p aether-core --lib -- settings::worksets
cargo test --locked --offline -p aether-gpui --features visual-test --lib -- \
  state::dual_pane state::transfer_target views::dual_pane views::operations views::native::tests::file_menu
cargo fmt --all -- --check
cargo clippy --locked --offline -p aether-gpui --features visual-test --lib --tests -- -D warnings
python3 -B scripts/check-docs.py
python3 -B docs/migration/tools/check_docs.py
```

新增的摘要单测应按实际模块名加入筛选。检查测试名称和执行数，避免零例通过。若修改共享展示或预检逻辑，再运行 GPUI 库完整回归；需插件包的忽略用例先提供对应夹具。
