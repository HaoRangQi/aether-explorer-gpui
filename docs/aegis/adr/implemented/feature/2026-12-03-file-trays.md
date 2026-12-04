# Agent Note: 多个持久暂存区与按实际结果清理引用

Status: implemented

<spec-entry category="arch" keywords="file-trays,Store,schema-v2,ObjectIdentity,recorded-effects" date="2026-12-03" source="crates/aether-core/src/file_trays.rs:30;crates/aether-core/src/storage/migrations.rs:12;crates/aether-gpui/src/views/file_tasks.rs:36">

## 问题

用户需要分批收集文件引用，并在跨窗口和重启后继续整理；临时窗口数组无法保留这些引用，移动完成后清空整个区又会误删失败或重新加入的记录。

## 决定

暂存区是命名的本地文件引用集合，不是文件副本。Store 唯一持有区和引用，窗口仅持有快照、勾选、当前区、错误及请求 generation。一个 profile 最多 32 个区、合计 500 条引用；同区同路径同对象重复加入幂等。加入、移出、清空和删区不操作原文件，清空及删区需要确认。跨窗口共享，跨重启保留。

schema v2 追加 `file_trays`、`file_tray_items`，通过 FK cascade 清理引用。旧 v1 在迁移前创建包含已提交 WAL 的一致性备份，再在 SQLite 写事务内追加表。后续永久删除将当前版本升级至 [schema v3](2026-12-03-permanent-delete-history.md)，暂存区表及语义保持。独立持久 `.migration.lock` 串行化迁移，不能改成锁数据库文件，否则会与 macOS SQLite 锁冲突。获得 SQLite 写锁后重读版本，避免等待期间其他进程已升级后重复建表。备份失败不迁移，迁移失败回滚，高版本拒绝打开。

启动复制／移动时冻结所选区的引用和活动栏本地目标。后台校验全部路径和对象；缺失、不可访问或同路径换对象均阻断整个选中批次。确认仍为原对象后取当前内容版本供预检；不把收集时的旧元数据当作本次确认版本。操作计划继续严格绑定预检后的版本。同路径同对象跨区合并执行一次，同名不同源交由现有冲突策略，更换策略重新生成计划。

文件操作继续由 `prepare_transfer`、AppServices 共享任务及已记录操作历史执行。普通传送 wrapper 仍传空暂存来源，不改变剪贴板协议。复制保留引用；移动在共享任务闭包中、清理旧历史前，以本次 operation ID 的已记录 effect 清理。仅 `Move + Moved`、源未保留、无源后态、无错误且未撤销才符合条件；当前引用还必须与提交的 item ID、tray ID、Location 和完整存储 identity 一致。失败、跳过、取消、跨卷保留源及移出后重新加入的记录不误清。发起窗口关闭不影响清理责任。

## 备选方案

- 每窗口临时数组：放弃，不能跨窗口／重启，也容易让关闭窗口丢失状态。
- 剪贴板或收藏兼做暂存区：放弃，会改变已有含义、生命周期及外部应用互操作。
- 新建文件执行器：放弃，会复制安全检查、冲突策略、任务和历史语义。
- 移动成功后清空整个区：放弃，部分失败、Skip、跨卷复制及重新加入记录都会被误删。
- Store 持久引用，复用预检执行并按已记录 effect 精确清理：采用，新增迁移成本换取跨窗口一致性和可恢复性。

## 后果与边界

### 兼容及恢复旧版

设置 JSON 导出范围不变，不包含暂存区；完整数据库备份包含它们。v1 备份命名为 `aether.sqlite3.v1-backup-<uuid>.sqlite3`，权限 0600，只在真实 v1 迁移时创建。旧版不能直接打开 v2。

需要回到旧版时：先退出使用该 profile 的所有进程，保留完整 v2 profile 及其 DB/WAL；在一个新的恢复 profile 中将选定的 v1 备份复制为 `aether.sqlite3`，用只读 SQLite 检查 `user_version=1` 和 `integrity_check=ok`，再以 `AETHER_GPUI_DATA_DIR` 指向该恢复目录启动旧版。恢复内容停在迁移前，原 v2 数据仍可供新版继续使用。不要降写版本号、覆盖运行中的数据库或丢弃未收拢的 WAL。本轮仅隔离 profile 执行迁移和恢复验证。

## 基线及证据

已同步根 DESIGN、README 和 STATUS 的入口、所有权、schema 及源码／安装包边界。现有文件执行器、任务生命周期、剪贴板和历史仍为原 owner，无并行兼容执行路径。实现、RED、回归命令与实盘边界见[验收记录](../../../work/2026-12-03-file-trays/90-evidence.md)。

</spec-entry>
