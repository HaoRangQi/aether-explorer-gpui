# Agent Note: 永久删除的确认范围与可追溯历史

Status: implemented

<spec-entry category="arch" keywords="permanent-delete,confirmed-inventory,schema-v3,history,Store" date="2026-12-03" source="crates/aether-core/src/operations/delete.rs;crates/aether-core/src/storage/migrations.rs;crates/aether-core/src/history.rs;crates/aether-gpui/src/views/permanent_delete.rs">

## 问题

永久删除需要单独确认完整对象范围，并保留不可撤销的实际结果。旧历史类型约束不接受 delete，原 INSERT OR IGNORE 又会吞掉该约束错误。

## 决定

### 删除范围由预检计划持有

永久删除默认关闭；启用后显示在移到废纸篓下方，每次单独确认对象、项目数、容量及不可恢复性。准备过程可取消。普通 Enter 不触发永久删除，必须选择明确的删除动作。

`prepare_permanent_delete` 冻结全部对象树和身份，通用 `prepare_operation(Delete)` 拒绝执行。确认后先整批核对，根目录、父子重叠、跨挂载和未确认的新子项被拒绝。符号链接只删除链接本身；执行通过已打开的父目录与 no-follow 操作处理冻结对象。自身 rename/unlink 引起的身份变化由执行器跟踪，仍拒绝外部变化。硬链接通过仍待删除别名的父目录 fd 读取自身操作后的身份，不要求可读文件内容。

删除失败恢复剩余对象且不覆盖新占位者，嵌套恢复路径随父目录恢复重新映射。部分删除显示真实已删与保留状态，结果没有撤销能力。共享任务和 Store 继续拥有生命周期与历史，窗口不另建执行器。

## 历史与数据库升级

历史使用独立 `delete` 类型。schema v3 在事务内重建 `operation_sessions` 的类型约束，原历史、effects、索引、设置、收藏、标签和暂存区全部保留。迁移期间暂时关闭本连接的 FK 级联，重建后在同一事务内检查外键完整性，再提交；Store 启动完成前重新启用 FK。

旧 v1/v2 先以 SQLite 一致性快照保存包含已提交 WAL 的备份，命名 `aether.sqlite3.v<原版本>-backup-<uuid>.sqlite3`，权限 0600。独立迁移锁和 SQLite 写锁沿用原实现；获得写锁后重读版本。备份失败不升级，任一升级步骤失败整批回滚，新库无需备份。高于 v3 的数据库拒绝打开。

历史插入仅对重复 operation ID 幂等，使用 `ON CONFLICT(id) DO NOTHING`；其他约束错误必须返回失败。原 `INSERT OR IGNORE` 会吞掉不支持的新操作类型，并使日志被清除却没有历史，本轮已移除该行为。

## 备选方案

- 通用 Delete 预检不能表达专用确认的对象树，采用冻结全部对象和身份的 `prepare_permanent_delete`。
- 保留 `INSERT OR IGNORE` 会吞掉新操作类型的约束错误，改为只对重复 operation ID 幂等，其他约束错误返回失败。

## 后果与边界

### 恢复与验证入口

旧二进制不能打开 v3。需要恢复时退出该 profile 的所有进程，保留完整当前 profile，在新目录复制选定的对应旧版本备份为 `aether.sqlite3`，检查版本和 `integrity_check`，再用旧二进制打开恢复目录。备份只包含迁移前状态；不降写版本、不覆盖运行中的数据库。

核心验证位于 `permanent_delete.rs`、`permanent_delete_review.rs` 和 `delete_history_migration.rs`；原生交互由 `permanent-delete` 场景检查默认关闭、独立确认、取消、任务、刷新、历史和不可撤销状态。最终候选证据由本轮 UI 验收记录维护。

</spec-entry>
