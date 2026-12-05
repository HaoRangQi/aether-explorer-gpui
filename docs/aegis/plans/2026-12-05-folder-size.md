# 文件夹快速估算与详情精确统计

Goal：列表后台快速给出文件夹大小；文件信息面板完整统计逻辑大小、占用空间和内容数量，等待时显示现有花瓣动画。
Architecture：core `fs::directory_size` 唯一负责递归统计；Pane 的条目快照保存粗算结果，详情仅保存当前选区的可取消精确请求。
Tech Stack：Rust、Tokio blocking worker、GPUI、Material LoadingIndicator。
Baseline/Authority Refs：用户本轮 bug 修复要求；`DESIGN.md`；目录分片交付 ADR；`fs/mod.rs`；`app/directory.rs`；`views/preview.rs`。
Compatibility Boundary：保留目录分片和 entries/projection 配对提交、RequestKey 隔离、双栏和标签生命周期；不扫描远程目录，不跟随符号链接，不更改数据库。Windows 审查与 CI fixture 修复继续暂停。
Verification：core 预算/精确/取消/链接/失败回归，UI 请求淘汰与投影队列测试，真实窗口加载动画及完成状态，宿主测试/Clippy、Windows 交叉构建/Clippy。

<spec-entry category="arch" keywords="folder-size,preview,async,cancellation" date="2026-12-05" source="用户追加 bug 修复；crates/aether-core/src/fs/mod.rs；crates/aether-gpui/src/app/directory.rs；crates/aether-gpui/src/views/preview.rs">

## 根因与边界

现有 `directory_size` 有 16 ms / 600 文件等预算，但没有 UI 消费者；`FileEntry::from_path` 对目录留下未知大小。详情直接读该未知值，多选只累加已知文件字节，因此遗漏目录。预算的 pending 检查发生在出栈之后，不能真正限制待扫描目录。

PatchShape：接通生产者和消费者。CanonicalOwner：core 扫描器、Pane 快照、当前详情请求。Decision：修复各自 owner，不在 render 中执行 I/O。ArchitectureReviewRequired：yes。TDD Route：strict。

Pre-Edit Complexity Check：`app.rs` 和 `state/mod.rs` 已较大，只加字段与调用；异步接线放 `app/directory_sizes.rs`，纯状态放 `state/directory_sizes.rs`，详情行放 `views/preview/sizes.rs`。统计保留现有公开 API，可按责任移到 `fs/size.rs`。不增加另一套扫描器。

## 实施顺序

1. 先补 `aether-core/tests/directory_sizes.rs`：预算限制后标记下界、完整统计嵌套/隐藏文件、空目录、符号链接、取消、缺失路径和多选总量；运行 `cargo test -p aether-core --test directory_sizes --locked` 取得 RED。修复扫描合同与可组合结果，再取得 GREEN。
2. 在 FileEntry 显式携带近似标记；DirectoryEntries 只对受影响的 64 项块写时复制。在目录最终提交后串行后台粗算，每 8 个目录交付一份快照。预算仍用现有默认值；近似值显示 `≥`，完整小目录可显示普通大小。独立 Enrichment 投影来源不得释放目录读取或覆盖更新的 Replacement。补队列/快照/大小排序测试并验证。
3. 详情请求绑定 RequestKey、无损 EntryKey 选区及请求代数。完整递归在后台执行，切换选区、Pane、标签、目录、关闭面板/离开文件页和销毁窗口均取消；旧回调不能落入新选区。多选包含目录，重叠选择去重。无权限或消失的子项显示部分统计与跳过数量，根路径失败显示失败。
4. 详情用现有 LoadingIndicator 花瓣、文字“正在精确计算…”与禁用的未完成复制按钮；完成显示大小、占用空间、文件/子文件夹数。Reduce Motion 沿用组件静帧，不额外发明 spinner。补状态回归与真实窗口 `folder-size` 场景，检查动画帧变化、完成后静止、切换隔离、刷新失效、列表大小与多选。
5. 运行 `cargo test --workspace --features ui-profiler --locked --quiet`、宿主和 Windows 全目标 Clippy、Windows xwin build、fmt 和文档 gate；检查截图。精确提交本任务文件，不 push。仅保留最新必要宿主/Windows 二进制，清理本轮旧构建缓存。

## 风险与退役

预算是检查点间的软限制，无法中断 OS 自身阻塞的单次网络挂载 I/O；取消同样在检查点生效。精确结果代表一次遍历时的可读快照，活动写入期间不是文件系统原子快照。详情结果不永久缓存，刷新换代会重算。删除“多选忽略目录”的旧汇总路径；扫描与动画不新增持久化 owner。Windows GUI 仍需目标桌面实测。

</spec-entry>
