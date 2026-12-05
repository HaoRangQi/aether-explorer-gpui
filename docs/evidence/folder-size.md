# 文件夹快速估算与详情精确统计验收

<spec-entry category="quality" keywords="folder-size,preview,verification,windows" date="2026-12-05" source="HaoRangQi/Windows 基线 0737122；当前代码与本轮实际测试">

## 列表先给下界，详情完整统计

目录交付后后台串行粗算，沿用每目录 16 ms、600 文件等软预算，每 8 个目录或约 80 ms 交付快照。列表与网格显示已知大小，未扫完标记 `≥`，结果参与大小排序。独立单并发槽不占目录枚举槽；更新通过已有串行投影队列配对提交。

打开文件信息面板后，对本地目录选区后台完整统计逻辑字节、占用空间、文件与子目录数，包含隐藏文件，不跟随符号链接。多选包含目录内容，父目录已覆盖的子项不重复累计。等待时显示 24 px 花瓣动画及“正在精确计算…”，大小显示 `—` 且不能复制；完成可复制完整字节。不可读项显示部分统计和跳过数量。

选择、目录代数或面板生命周期改变时取消旧请求；独立请求代数拒绝迟到结果。Windows 占用空间改用 FileCompressionInfo.CompressedFileSize，失败保留未知或部分状态，退役原 metadata.len() 假精确分支。

## 自动检查结果

| 检查与命令 | 实际结果 |
| --- | --- |
| `cargo test -p aether-core --test directory_sizes --locked` | pending 队列预算先出现真实行为 RED；新增 API 合同先编译 RED，修复后通过。最终 workspace 中此套件 7 passed，覆盖预算、精确、嵌套/隐藏文件、空目录、预取消、重叠多选、缺失项、链接与无权限子目录 |
| `cargo test --workspace --features ui-profiler --locked --quiet` | exit 0；60 个 suites，519 passed，0 failed，4 ignored；[完整输出](folder-size/workspace-tests.log) |
| `cargo clippy --workspace --all-targets --features ui-profiler --locked --quiet -- -D warnings` | 最终候选 exit 0；包含 macOS visual-test 接线 |
| `cargo xwin clippy --workspace --exclude aether-platform-macos --all-targets --features ui-profiler --target x86_64-pc-windows-msvc --locked --quiet -- -D warnings` | exit 0；含 Windows 实际分配对照测试编译 |
| `cargo xwin build -p aether-gpui --target x86_64-pc-windows-msvc --locked --quiet` | exit 0；PE32+ x86-64 debug exe |
| `cargo build -p aether-gpui --features ui-profiler --locked --quiet` | exit 0；Mach-O arm64 debug 宿主候选 |
| `cargo fmt --all -- --check` 与 `git diff --check` | exit 0 |
| `python3 -B scripts/check-docs.py` | exit 0；本轮新增附件先精确暂存，链接、evidence manifest 与索引均通过 |
| Aegis workspace helper 的 `bundle` 与 `check` | exit 0；补齐本任务方法记录，并仅为既有 Windows 审查报告补索引，未恢复审查工作 |

新增回归还覆盖选区 A → B → A 请求淘汰、clear/drop 取消、块级 COW、Enrichment 队列合并与 Replacement 优先，以及目录大小格式和排序。首次 Clippy 的权限 literal 问题已改为 `0o0`，随后最终检查通过。

## 窗口场景与实际截图

使用全新隔离 `AETHER_GPUI_DATA_DIR`，设置 `GPUI_A11Y_ACTIVE=1 AETHER_UI_SCENARIO=folder-size`，执行 `target/debug/aether-gpui --ui-smoke /tmp/aether-folder-size-ui.json`。

[最终 JSON](folder-size/report.json)：passed=true、9,022 ms、8 个完成 marker、error=null。窗口鼠标和快捷键经 GPUI 事件派发，图像来自实际 Window scene；使用现有测试帧推进器，不据此推断原生 VSync 或 Windows GPU 行为。仅 macOS visual-test 构建存在临时扫描屏障，用于稳定观察动画；RAII 放行后执行生产扫描，取消检查仍生效。

| 场景 | 证据与结果 |
| --- | --- |
| 列表粗算 | [下界截图](folder-size/list-estimate.png)，超过 600 文件时显示 `≥` |
| 详情等待动画 | [首帧](folder-size/loading-first.png)与[后帧](folder-size/loading-second.png)；实际 logo 区域像素不同，可访问标签存在，大小及占用空间暂为 `—` |
| 换选区 | 旧 CancelToken 取消；空目录精确为 0 |
| 完整明细与复制 | [完成截图](folder-size/exact-complete.png)：720913 bytes、702 文件、1 子目录；复制文本包含完整字节 |
| 多选包含目录 | [多选截图](folder-size/multi-selection.png)：加 alpha.txt 后 720927 bytes、703 文件 |
| 刷新与关闭重开 | 改 nested/payload 后重算为 725009 bytes；关闭取消挂起 worker，工具栏重开再次精算；[最终截图](folder-size/final.png) |

已实际查看本轮 loading-first 与 final 截图，文字、字节、占用空间、内容数量及动画位置可读。面板使用原有滚动容器。

保留实际失败供定位：[系统帧等待](folder-size/frame-wait-failed.json)、[刷新等待未绘制](folder-size/refresh-wait-failed.json)、[关闭后键盘焦点](folder-size/reopen-key-failed.json)。前两项改用现有测试帧推进；最后一项改走工具栏可见入口，未放宽生产快捷键边界。最初预算和 API RED 见 [core 行为失败](folder-size/core-budget-red.log)与[合同失败](folder-size/core-contract-red.log)。

## 架构、复杂度与退役

架构对齐为 aligned：core 唯一遍历器 → Pane 派生快照 / 当前选区请求 → 现有投影和详情组件。无新数据库、依赖或持久化服务。合同写回 DESIGN 和[实施计划](../aegis/plans/2026-12-05-folder-size.md)，无需重复 ADR。

复杂度为有依据的小幅增加：新增独立接线、状态和详情模块，避免继续将实现堆进 app.rs。已有 app.rs 为 1391 行，本轮仅增加 4 行声明/调用；没有生产文件新跨越 800 行。新增最长生产方法为约 93 行的粗算接线，保留队列/worker 的单一职责；后续若扩展调度，优先提取 worker，而非扩展 Explorer 主文件。治理建议 monitor。

已替换多选忽略目录的汇总路径，以及 Windows 磁盘占用伪装逻辑长度的分支。保留纯文件选区既有元数据汇总；远程目录不启动本地扫描。未增加第二套统计执行器。

## 产物与验证边界

按仅保留最新产物策略，Cargo clean 删除 22,523 个文件、13.5 GiB 缓存；恢复最新 `target/debug/aether-gpui` 与 `target/x86_64-pc-windows-msvc/debug/aether-gpui.exe`，另保留 Cargo 缓存标记。debug 验证二进制不是 release 分发包。

统计是一次可读遍历结果，活动写入期间不是原子快照。预算与取消在检查点生效，不能打断 OS 自身阻塞的一次 I/O。Windows 目标已完成全目标 Clippy、测试编译和链接，FileCompressionInfo runtime 对照、原生桌面动画与 GPU 尚待 Windows 环境；宿主截图不代替这些结果。置信度 B。

</spec-entry>
