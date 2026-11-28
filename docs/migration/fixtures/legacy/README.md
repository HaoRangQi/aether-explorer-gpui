# 旧数据导入的固定参考输入

这里的四份 JSON 是**合成数据**，用于后续 C12 创建导入测试。它们按旧项目 `f59b1b5b836b52f37a72159c68c31f4481e65c93` 的键和字段构造，没有从真实用户配置、Keychain 或 WebKit 数据库抽取内容。所有 `/Users/fixture/...` 路径只代表不存在也可导入的收藏/历史目标；`*.example.invalid` 不应进行网络连接。文件内的 shell 文本只是导入数据，测试不得执行。

这轮只检查样例结构和 SQLite 参考 schema；新应用导入器尚未实现，下面列的是实现后必须验证的预期。

## 来源和旧格式

| 文件 | 对应旧源码 | 关键结构 |
|---|---|---|
| [settings-backup-v1.json](settings-backup-v1.json) | `src/lib/settings.ts:312/322/527/565`，`src/types.ts:106/190` | 备份 `schemaVersion:1/exportedAt/appVersion/theme/favorites/fileTags/recentItems`；theme含旧必需字段及合法扩展字段 |
| [operation-history.json](operation-history.json) | `src/lib/operation-history.ts:16/21/39/219/329`，`src/types.ts:233/261` | `sessions:index:v1={version:1,items:[...]}` 加 `session:<id>`；每session含effects/sourceMeta |
| [ai-ops.json](ai-ops.json) | `src/lib/ai-ops-log.ts:7/18/49/118/129`，`src/types.ts:276` | `sessions:index:v2={version:2,items:[...]}` 加 `session:<id>`；旧session含instruction/summary/ops/canRollback |
| [remote-connections.json](remote-connections.json) | `src-tauri/src/remote.rs:21/327/390/405/421` | 顶层 `connections` 为数组，字段使用serde camelCase，包括basePath/createdAt/authMethod/hasPassword |

设置样例不含 `apiKey` / `aiApiKey`；远程样例不含 `password` / `privateKeyPassphrase`。`authMethod:"password"` 是认证方式，`hasPassword:true` 是旧配置的存在标志，都不是凭据。新项目导入后不能据此认为新 Keychain 已有秘密。

`operation-history.json` 与 `ai-ops.json` 都包含 `fixture-ai-shared`，且正文不同，用于确认统一历史优先去重。每条旧记录故意保留 `canUndo:true` 或 `canRollback:true`，并带旧 `reverseOp`；这些值只描述旧格式，**导入后全部只读、不可执行撤销**，因为没有可靠对象身份与实际执行结果。

## 实施者如何使用

1. 把四个JSON复制到新repo `tests/fixtures/legacy/`，保留这里的只读参考输入。测试通过 `CARGO_MANIFEST_DIR/../../tests/fixtures` 找文件，不依赖当前shell目录。
2. 让C12的inspect读这四个文件并生成一个组合ImportPlan；此时新数据库无写入，源文件内容和mtime均不变。
3. 测试显式确认“导入全部公开设置组/收藏/标签/最近/连接/历史”后提交一个事务。不要创建这些虚拟用户路径，也不要连接样例远程主机。
4. 使用固定clock `1795654800000` ms（`2026-11-26T01:00:00Z`）。样例时间基准为 `1795651200000` ms（同日00:00Z）；测试不读取真实当前日期，防止未来运行时被7天保留期自动排除。
5. 使用 [schema-v1.sql](../../references/schema-v1.sql) 初始化临时新数据库；先检查user_version=0。这个SQL只用于新数据库，不在旧数据目录执行。

## 组合导入的预期

| 对象 | 输入与期望 |
|---|---|
| 设置 | 1份公开settings；首页 `Collection(Favorites)`；Light/Dark为Auto；accent为`#789262`；系统字体选择；跨窗默认为Copy；保留期7天 |
| 旧平台偏好 | `enableMica:true` 保留为legacy preference并在报告中注明不应用；不声称macOS实现了Mica |
| 执行类设置 | `fixture-shell` 与`terminalScripts[0]`都保留可查看内容但disabled/pending-review；旧`enabled:true`、`confirmExecution:false`不能静默启用 |
| AI provider | 1个公开Ollama配置`fixture-ollama`，model=`fixture-model`，active ID指向它；无Keychain写入，无测试请求 |
| 收藏 | 原3项去重为2项：`/Users/fixture/Documents`及remote `/docs`；Remote Location必须采用同次ImportPlan生成的connection ID映射 |
| 最近 | 两次相同路径合并为1项；没有可靠旧访问时间，保存导入顺序，opened_at_ms为NULL |
| 标签 | report.txt有`work/review`两个标签；Documents有`work`一个标签；合计3条tag collection关系 |
| collection_items总数 | favorites 2 + recent 1 + tag 3 = 6；不能把展示字符串当location唯一键 |
| 远程连接 | 2条公开配置；SFTP端口22、basePath`/`；WebDAV HTTPS端口443、basePath`/dav/root`；都指向新项目自己的连接记录 |
| 凭据 | SFTP旧hasPassword为true也必须导入为Missing；两条连接都没有可用SecretId；不得调用旧Keychain service，不能自动认证 |
| 统一历史 | 2条：manual rename与AI mkdir |
| 旧AI历史 | 两条中shared与统一历史去重，只新增`fixture-ai-only`；shared保留统一历史标题`Fixture current history wins` |
| 最终历史 | 合计3个session、3个effect，来源manual 1 / ai 2；origin全部LegacyImport，can_undo全部0，effect undo_state为unavailable |
| 新数据文件 | 仅新profile的aether.sqlite3及SQLite自己的WAL/SHM，源四文件不被改写 |
| 再次导入相同选择 | 没有重复collection/remote/history记录；返回“已导入/跳过”的可解释报告，不靠文件hash判断对象身份 |
| 提交中途注入SQL失败 | 上述业务行和成功import_runs均不出现；原有新项目数据不变；源四文件不变 |

`import_runs`记录成功提交的组合计划、来源文件revision及导入ID映射；检索到同来源revision可以提示重复，行级键仍负责幂等。设置组是否覆盖由本次确认决定；不存在“导入后每次启动自动同步旧文件”的后台任务。

## C12继续派生的边界夹具

四份参考输入覆盖真实基本格式，C12还需在测试内由它们派生以下输入：

- `settings.json`：取备份中的theme/favorites/fileTags/recentItems构成旧store四个key，不带schemaVersion/exportedAt/appVersion；对应`App.tsx:105/340`。
- 更旧AI数组：取`ai-ops.json`各`session:<id>`的值组成 `{"sessions":[...]}`，不同时提供v2索引；对应`operation-history.ts:499`。
- 旧远程嵌套形态：将数组包装为 `{"connections":{"connections":[...]}}`，对应`remote.rs:405`的array/object兼容读取。
- 无效类型/未来schema/缺session正文/重复index ID；产生明确预览错误或计数，不报告全部成功。
- 预览后替换某个输入文件，验证SourceChanged导致重新预览而非提交混合revision。

故障注入与派生样例属于待实现的测试；不要修改本目录输入来模拟失败，也不要把“JSON可以解析”当成导入事务、Keychain隔离或旧history安全性已经通过。
