# Agent Note: ZIP 编码插件与显式提供方替代

Status: implemented

<spec-entry category="arch" keywords="plugins,archive,overrides,conflicts" date="2026-12-06" source="237e33b；用户压缩插件与替代要求；docs/aegis/specs/2026-12-06-plugin-archive-overrides-design.md">

## Problem

压缩编码仍由 Core 提供，第三方无法在保留文件事务的同时替换算法。现有包 ID 和贡献命名空间只防身份碰撞，不能表达语义提供点、准确替代或用户批准的互斥影响。仅在 UI 隐藏入口会留下直接调用、AI 和在途提交旁路。

## Decision

采用[完整设计](../../../specs/2026-12-06-plugin-archive-overrides-design.md)：Core 枚举锚定输入并持有唯一暂存输出，独立 Wasm 编码 ZIP，Core 解码校验条目身份、类型和完整内容后沿原事务提交。代码 Registry 持有显式 slot 选择、准确贡献 binding 和包互斥；影响确认绑定 revision／hash，一次 CAS 生效，消费端检查准确贡献与提交权。

保留 0.1 guest，另加 0.2 `archive-plugin` world；清单 v2 声明新能力、准确贡献替代与整包互斥，IPC 版本为 2。schema 7 沿原 Registry 行保存关系并保留 CAS，迁移前备份，旧格式写入由数据库屏障拒绝。旧 Rust 压缩入口保留签名但明确返回 provider-required；其他文件操作维持原合同。原[平台决定](2026-12-06-plugin-platform.md)中身份、任务、历史、Store、监督隔离和 profile 权限边界继续成立。

`archive.create.zip.v1` 只有用户明确选择的提供方才可执行。启用不等于选用；目标、替代者或包内容变更使旧绑定失效，不自动转选其他插件。准确替代只匹配 kind／插件 ID／贡献 ID，拒绝活跃环、链和同目标多替代者；包互斥采用任一方声明即双向约束，批准停用集合后才与新启用原子提交。

Runtime 将受限输入、唯一追加输出和取消监督适配到 Wasm，不交出路径、文件树枚举或提交权。每次 I/O 与最终提交重新检查冻结的贡献身份；会话注册的清理由实际持有者负责，失败重入不能释放在途任务。手工名称窗与 AI 审阅冻结同一个 encoder，任务仍归文件 TransferManager，来源 manual／ai 保持，历史另存可选 provider provenance。

GPUI 安装保留已审阅的 `PreparedPluginInstall`，其他变更保留原 `PluginChangePlan`；取消零写入，陈旧计划提示重新审阅。命令、预览和既有 SHA-256 入口统一解析准确贡献，原入口展示真实提供方。独立第三方使用公共 SDK 开发 Stored ZIP 与 FNV 替代插件，未依赖应用内部 crate。

## Alternatives considered

按钮调用 Core 编码最省改动，但不能替换真实行为。授予目录／临时路径可直接使用现成库，但扩大 guest 文件权限并破坏提交与清理边界。受限流允许直接复用顺序 ZipWriter，代价是新的 broker 和完整性扫描；它同时满足可替换与保留事务两个约束。

## Verification and baseline sync

公开关系、迁移、原子确认、归档流、撤销／提交竞态及旧入口失败由 workspace 回归覆盖。真实官方和仓库外组件经 Host／Runtime／Core 事务执行；GPUI 9 组完整窗口场景与第二个独立进程的实际 ZIP／替代命令调用通过。独立审查发现 Deflate 成员压缩区尾部可藏额外字节、失败重入错误释放活动会话，均先以反例 RED 后在原 owner 修复并复审。交付包、签名 helper、旧组件兼容、日志和剩余平台依赖统一记录在[插件验收入口](../../../../evidence/plugin-platform.md)。

`DESIGN.md`、公开[压缩与替代指南](../../../../plugins/archive-and-overrides.md)、平台 ADR 和实施计划同步本决定。原生产 Core ZIP 编码已移除，测试编码器仅存在于测试源码；没有保留 native fallback 或第二份 Registry、任务和历史 owner。API 0.1 的兼容 world 继续保留，删除需另行定义兼容窗口并验证已有包迁移。

## Consequences

双 WIT 需要维护兼容测试；输出无损验证增加一次解码 I/O；最终授权与提交串行化不能发生嵌套数据库锁。旧 Rust API 的压缩调用方需显式迁移。拒绝传递替代链限制组合，但避免 A 未获同意便继承 B 对 C 的替代；需要链式执行时重新评审合同。

</spec-entry>
