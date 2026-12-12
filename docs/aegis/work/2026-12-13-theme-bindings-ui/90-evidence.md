# 主题绑定与列表缩放验收

## 当前结果

- 配色由 `Settings.themeBindings` 记住完整浅／深快照；自动、固定浅／深和定时模式沿同一应用入口切换。旧 profile 缺绑定时保留当前配色并迁移到实际槽，另槽使用白／黑默认值。
- 基础、雅色和自定义快照切槽保持真实色值；时间边界、跨午夜、非法输入、Workbench 和存储往返有 Core 回归。正文与选中／悬停文字按实际背景做对比，精确主题保持自己的三色色样合同。
- 列表缩放下限从 70% 改为 50%；网格保持 50%，分栏保持 70%。几何、键盘边界、滑块、保存与行交互有 GPUI 验收。
- README、DESIGN、迁移合同与本次架构决策已同步。旧单份配色路径改为兼容迁移，不增加第二持久 owner 或数据库表。

## 回归证据

- `cargo fmt --all -- --check`、`git diff --check`：通过。
- `cargo test -p aether-core --locked --offline`：全包测试通过，含绑定默认、校验、快照、兼容、存储与跨午夜边界测试。
- `cargo test -p aether-gpui --locked --offline`：GPUI 单测与集成目标通过；主测试目标 322 passed，单个合成性能基准按设计忽略。
- `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=4 cargo clippy -p aether-core -p aether-gpui --all-targets --all-features --locked --offline -- -D warnings`：通过。
- `python3 -B -m unittest discover -s scripts -p 'test_check_docs.py'`：12 项通过。
- release `visual-test` runner（全套源编译后）在新隔离 profile 的 `theme-bindings` 通过 6 项：白／黑默认与切换、两槽配色一致、雅色切槽不重染、自定义完整快照、定时无效时间／跨午夜保存、50% 列表交互。独立进程 `theme-bindings-reload` 通过，绑定、时间、列表缩放及插件主题引用均从同一 profile 读回。`zoom` 通过 7 项：三种视图快捷键／滚轮／几何、焦点与对话框拦截、列表 50% 与分栏 70% 滑块边界、复位／持久化／新窗口恢复。最终报告分别为 `/tmp/aether-ui-bindings/acceptance-report.json`、`acceptance-reload-report.json`、`zoom-report2.json`。
- 首轮完整 `zoom` 场景曾在对话框输入断言失败。失败截图显示文本字段实际为“新建文件夹 +-”：被测输入正常追加，测试因没有先全选预填的默认目录名而断言错误。只在 `ui_test/runner/zoom.rs` 中补 `cmd-a`，按真实覆盖输入意图修正夹具；重编译后完整 7 项通过。没有修改产品输入或键盘路由。
- 最新截图目录 `/tmp/aether-ui-bindings/acceptance-captures/` 包含浅／深默认绑定、时间设置、雅色和浅／深 50% 列表；`/tmp/aether-ui-bindings/zoom-captures2/` 有列表端点、200% 与缩放设置截图。关键画面已逐张查看，配色维持同一色板，列表下限文字、勾选框与行间距清楚可辨。

## 尚待完成

主题和缩放回归已完成，普通 release build 60 App／ZIP 重打包与归档校验正在进行。build 59 进程仍在运行；真实 profile 未被本轮修改。正式 Developer ID 签名与公证不在本任务范围。
