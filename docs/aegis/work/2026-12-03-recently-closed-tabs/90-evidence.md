# 最近关闭的标签：交付证据

- 分支：`feat/remaining-delivery-20261203`
- 基线：`0a4e039`
- 工作区：本worktree（共享target固定为`gpui-build`）

## 范围

每次用户关闭标签记录一条轻量浏览快照，按profile保留最近49条；原生“标签与窗口”菜单提供“重新打开关闭的标签”和“最近关闭的标签”，`Cmd-Shift-T`恢复最新一条。没有设置页、持久化、schema、历史搜索/导出，也没有改目录前进后退或`maxHistorySessions`。转移/拆合、空源窗口关闭、原生窗口X与`Drop`不记录。

## 实现文件

- `crates/aether-gpui/src/state/closed_tabs.rs`（新增）：轻量快照、49条上限、最新在前、稳定ID、profile隔离、fresh恢复。
- `crates/aether-gpui/src/app.rs`：`close_tab`成为唯一记录owner；`ReopenClosedTab`动作与`cmd-shift-t`绑定。
- `crates/aether-gpui/src/views/shortcuts.rs`：多标签关闭汇合到`close_tab`，避免双记/漏记。
- `crates/aether-gpui/src/views/tabs/mod.rs`：恢复入口使用`resume_tab`重载全部pane。
- `crates/aether-gpui/src/views/tabs/transfer.rs`：标签窗口菜单新增命令与稳定ID子菜单；取消不消费。
- `crates/aether-gpui/src/views/native.rs`：安装进程内`ClosedTabs`Global；文件菜单增加命令。
- `crates/aether-gpui/src/views/mod.rs`：动作监听。
- `crates/aether-gpui/src/state/mod.rs`、`i18n/en.tsv`：模块与新文案。
- `crates/aether-gpui/src/views/tabs/strip.rs`：关闭按钮增加测试probe，供真实点击用例使用（生产路径不变）。
- `crates/aether-gpui/src/ui_test/runner/closed_tabs.rs`（新增）与注册：原生场景`closed-tabs`。
- `docs/aegis/adr/implemented/feature/2026-12-03-recently-closed-tabs.md`：决定记录。

## RED

实现前先落入测试与`unimplemented!`桩：

```sh
CARGO_TARGET_DIR=".../gpui-build" \
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 \
cargo +1.99.1 test --manifest-path ".../gpui-delivery/Cargo.toml" \
  --locked --offline -p aether-gpui --lib closed_tabs -- --nocapture
```

真实结果：

```text
running 10 tests
...
test result: FAILED. 0 passed; 10 failed; 0 ignored; 0 measured; 68 filtered out
```

失败原因均为对应的`not implemented: closed-tab ...`，覆盖上限/顺序、重复关闭、稳定ID、fresh身份、完整状态、失效路径、跨profile与菜单区间。

## GREEN

```sh
CARGO_TARGET_DIR=".../gpui-build" \
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 \
cargo +1.99.1 test --manifest-path ".../gpui-delivery/Cargo.toml" \
  --locked --offline -p aether-gpui --lib closed_tabs
```

真实结果：

```text
running 10 tests
test state::closed_tabs::tests::empty_history_consumes_nothing ... ok
test state::closed_tabs::tests::every_close_is_kept_even_for_the_same_location ... ok
test state::closed_tabs::tests::history_keeps_newest_first_and_caps_at_49 ... ok
test state::closed_tabs::tests::native_menu_actions_never_overlap_existing_ranges ... ok
test state::closed_tabs::tests::profiles_have_separate_histories_and_stable_ids ... ok
test state::closed_tabs::tests::restore_clamps_malformed_snapshots_instead_of_guessing_locations ... ok
test state::closed_tabs::tests::restore_preserves_complete_browsing_state_and_missing_location ... ok
test state::closed_tabs::tests::restore_starts_a_fresh_request_scope_and_keeps_no_directory_snapshot ... ok
test state::closed_tabs::tests::take_uses_stable_id_not_menu_position ... ok
test state::closed_tabs::tests::collections_are_recorded_as_single_locations ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out
```

同一feature下全部lib测试：

```text
cargo test ... -p aether-gpui --features ui-profiler --lib
test result: ok. 80 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

集成状态回归：

```text
cargo test ... -p aether-gpui --features ui-profiler --test ui_state
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

编译检查（含runner与所有target）：

```text
cargo check ... -p aether-gpui --features ui-profiler --all-targets
Finished `dev` profile [unoptimized] target(s) in 4.88s
```

## 原生场景：5 项通过

`AETHER_UI_SCENARIO=closed-tabs`新增于隔离visual-test runner，流程：

1. 创建第二标签并`cmd-alt-shift-n`转移，断言关闭历史仍为空；打开菜单断言空态命令/子菜单禁用。
2. 在转移后的窗口建立`cmd-3` Miller链、`cmd-f` query=`t`、选择子文件，用真实关闭按钮probe关闭，断言恰好记录一条。
3. 取消原生菜单，断言记录仍存在；再选择稳定ID菜单项恢复，断言路径、query、Miller列、活动列与选择焦点一致、记录被移除。
4. 再次`cmd-w`重新记录，`cmd-shift-t`恢复最新记录并消费。
5. 关闭另一窗口的最后标签（窗口消失），再新建窗口并用`cmd-shift-t`恢复该最后标签。

首次运行在最后标签阶段报 `window not found`：共享 `key` helper 在窗口销毁后继续绘制。修正测试使其只派发按键、随后检查窗口登记表；产品关闭逻辑未为测试改动。最终 `closed-tabs` 在隔离 macOS profile 中通过以上 5 项，报告位于同级 scratch 的 `closed-tabs-native-final/closed-tabs/report.json`。相邻 `tab-windows`（21 项）、`native-menus`（8 项）通过，报告见 `closed-tabs-neighbor-native/summary.json`。

此前整工作区回归 246 项通过、2 项忽略。WebDAV loopback 夹具在继承代理时返回 502；仅为该次测试进程设置 localhost / loopback `NO_PROXY` 后通过。

## 边界与资源

- 历史只在当前进程和当前profile内；重启为空。
- 原生窗口X批量关闭不记录；跨窗转移/拆合不记录；`Drop`不记录。
- 失效路径按现有读取错误显示，不猜测替代目录。
- target唯一目录`.../gpui-build`，本轮结束占用约4.3GiB；未使用原仓库target，未执行`cargo clean`，未生成release/native产物。
- 工作区另有先前存在的未跟踪`docs/evidence/directory-journal-20261203.md`，不属于本切片，未改动。
