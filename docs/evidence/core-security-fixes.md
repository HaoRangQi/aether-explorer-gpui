# 文件操作对象竞态修复 — 2026-11-27

本切片已完成 core 实现和定向回归，供 root 集成及独立安全复核。Owner：`core_safety_resume`。安全发现是否关闭由最终独立复核决定；这里记录本 owner 实际实现和验证的边界。

## 实现与确认边界

确认对象是文件系统对象及父目录 inode。`OperationPlan` 保存普通 `PlanItem.source_identity`、压缩源完整 `ObjectIdentity`、源/目标父目录身份以及解压输出根身份。新增 `validate_source_identity` 严格比较已捕获源身份，`validate_parent_identity` 按 `same_object` 比较已捕获目录身份；AI 已有调用直接消费这两个接口。执行先打开目录句柄，再以句柄身份核对确认快照。用户显式选择的 symlink 根目录继续可用，后续子路径 no-follow。

`fs/anchored.rs` 是递归源读取的唯一内部实现。它使用 `fstatat(AT_SYMLINK_NOFOLLOW)`、`openat(O_NOFOLLOW)`、`fdopendir/readdir` 和 `readlinkat`，文件和目录均在打开后核对身份；目录孩子从已打开的目录 fd 取得，复制和 ZIP 不再通过 `entry.path()` 重新解析源祖先。FIFO、socket、device 在打开前拒绝，文件打开同时使用 `O_NONBLOCK`，避免对象被替换成 FIFO 后阻塞。复制与 ZIP 都在读取结束时复核打开对象和原父句柄下的目录项。

`operations/staging.rs` 统一拥有暂存、失败恢复及清理。新建模式为 0700 的私有目录；move、rename、Trash、删除式 undo 先把实际目录项 exclusive rename 进去，再核对同一 inode、种类、长度、mtime、birth time。rename 会改变 ctime，因此这一步不要求 ctime 与移动前相等。校验失败用 no-replace 恢复，原位置已有新对象时保留 staged item，并在错误中记录可定位恢复路径。

复制、新建和压缩在私有目录中产生输出。发布前核对产物身份，exclusive rename 发布后再核对实际对象。Replace 的旧目标也先捕获到独立私有暂存目录；发布失败恢复旧目标，恢复冲突保留恢复路径。KeepBoth 记录实际生成名称。EXDEV 仍降级为复制并保留源，结果是 `CopiedCrossDevice`。

清理从仍持有的 stage/extract root 句柄开始，子目录 no-follow。每个已记录产物先捕获并校验，再在私有命名空间中 unlink；只删除记录对象，不使用 `remove_dir_all`。目录非空时恢复并报告 `CleanupPending`。被替换的产物既不会发布，也不会被清理删除。

历史效果新增 `source_parent_identity`、`destination_parent_identity`，均为 `#[serde(default)] Option<ObjectIdentity>`。旧 Native history 缺字段仍能反序列化和显示，执行 undo 明确返回 `Unsupported`。新历史先验证父目录句柄，move/rename undo 通过私有 capture 边界返回原位置；删除式 undo 预检完整产物清单和 foreign children，执行时再次 capture，并保留逐项 checkpoint、部分撤销重试。

`AtomicFs::clone_dir_file` 默认返回 `Unsupported`，不从 pathname 伪造句柄。生产 `MacAtomicFs`、共享 `TestAtomic` 及 Fault/Swap 测试实现全部显式实现。默认 `identity_at` 现在使用克隆 fd 的 `fstatat`。普通调用入口、冲突策略、无永久删除 fallback、文件权限语义保持原契约。

## 已运行证据

初始恢复后运行：

```sh
cargo +1.99.1 test -p aether-core --test operation_races --no-fail-fast
```

结果：**1 passed / 7 failed**。失败包含 move/undo rename-time swap、Trash swap、目标父 symlink 替换、确认后压缩源替换、copy 递归目录替换和 ZIP header hook 替换。ZIP 测试实际读到了 `private payload`，不是仅推测读取路径。

完成首个完整切片后：

```sh
cargo +1.99.1 test -p aether-core --test operation_races --test operations \
  --test archive --test history_import --test history_concurrency --no-fail-fast
```

结果：**34 passed / 0 failed**（operation_races 11、operations 11、archive 5、history_import 6、history_concurrency 1）。覆盖源 inode 替换、父目录替换、递归读取不外逸、暂存产物替换拒绝发布且清理保留 foreign、旧历史兼容及拒绝不可靠 undo、权限复制、取消后保留已提交项、KeepBoth、Replace 回滚、EXDEV 源保留、ZIP 自身输出排除、解压预算/路径、部分 undo 重试和共享 Store 撤销锁。

其中 `staged_file_replacement_is_neither_published_nor_deleted_by_cleanup` 先独立运行得到 **FAILED**：观察到 foreign staged replacement 被发布。随后在统一 commit 中加入产物身份验证，纳入以上 34 项通过结果。

随后运行：

```sh
cargo +1.99.1 test -p aether-core --test operation_races \
  -p aether-platform-macos --test atomic_fs
```

结果：**16 passed / 0 failed**（operation_races 12、production AtomicFs 4）。增加恢复冲突时同时保留新占位对象、被捕获对象和原批准对象，并断言 stage 0700；生产测试覆盖 exclusive commit、symlink 根/子区别、权限去 setuid/setgid、目录原路径替换后句柄仍锚定。

定向 clippy 实际运行 `cargo +1.99.1 clippy -p aether-core -p aether-platform-macos --lib -- -D warnings`，首次仅报告本切片两处样式错误：`unnecessary_cast`、`collapsible_if`；两处已修正。root 要求 UI crash 验证优先使用 Cargo build lock，因此没有再次启动 Cargo。最终 workspace test/clippy 由 root 统一运行。

在最后一次绿色运行之后，另新增 `rename_rejects_leaf_swapped_at_capture`，抽出 `operations/copy.rs`，移除“提交后按路径重新认领身份”的 fallback，并让 `Source::check` 传播 fd metadata 错误。这些最终调整已格式化，等待 root 的统一测试。

## 独立复核要点与实际限制

- `TrashService` 现有 ABI 接受 pathname。core 传入已 capture 并核对的 0700 stage 内路径，macOS 桥接仍调用平台 Trash；本切片的测试证明公开 leaf swap 被拒绝，以及 capture/restore/cleanup 不覆盖 foreign。它没有运行真实 Finder Trash，也没有证明私有 stage 的可写祖先被并发重命名时平台 pathname 桥接的原子性。这一边界已明确交 root 独立复核，不以核心测试代替平台保证。
- 新增 `clone_dir_file` 的拒绝默认保持安全；未来实现 `AtomicFs` 的平台必须显式提供实际打开的目录 fd。
- 产物身份用于并发变更和撤销前置检查，不声称是内容的密码学真实性；没有新增内容哈希或依赖。
- 本切片不运行总 workspace、UI、发布包验收。root 已获得源码、接口和定向证据。

## 结构与取舍

基线为 `docs/migration/03-contracts.md` 的对象身份、no-follow、no-replace、EXDEV 源保留、产物清单撤销语义。保留域类型和入口；新增父目录 Option 字段向后兼容。源递归读取集中到 `fs/anchored.rs`，事务暂存集中到 `operations/staging.rs`；copy 读写循环独立到 `operations/copy.rs`，execute 不再同时维护路径递归与事务策略。

未采用“再做一次 canonicalize/exists/identity 检查”方案：检查后的路径依旧可以替换。未采用公共目录随机临时叶方案：随机名不能建立私有命名空间。未采用 recursive remove：它无法证明全部孩子为本次产物。恢复使用 no-replace，宁可留下明确待处理对象，也不覆盖后来出现的文件。

退役的执行路径：copy/ZIP pathname 递归、move/undo 直接发布未核对对象、Trash 直接传原选中路径、公开临时 leaf、verify-then-path-delete，以及执行后按 pathname 重新认领 destination identity。留下的 pathname 主要用于用户展示、源状态报告、既有平台 Trash 桥接和已验证 root 的初次选择。
