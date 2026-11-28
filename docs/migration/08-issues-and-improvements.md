# 08 · 已发现的问题、明确改进与范围边界

本表区分源码事实、设计取舍和待运行验证。旧项目本轮不修改；改进在新项目对应owner内实现。安全条目以 `security-audit/05-REVIEW.md` 的批判性复审为依据，不能把原始审计的每个标题直接转成新工程限制。

## 1. 首版要解决的具体问题

| ID | 来源/证据 | 问题或不足 | 新项目决定 | owner/验收 |
|---|---|---|---|---|
| R01 | models.rs::FileEntry；useExplorerState解析size/date | 领域值先格式化再排序 | raw bytes和timestamp，显示层格式化 | C01/U06 |
| R02 | aether://虚拟路径混入普通string | 调用者需反复猜路径种类 | Location enum，Collection不能传fs | C01/U04 |
| R03 | GridView、grouped FileListView、ColumnView | 全量渲染会随目录增大 | 行/组头/网格/Miller全部虚拟化 | U06–U08/V02 |
| R04 | filesystem.ts→原文件URL→img/video | URL缓存不是图像缓存 | 有尺寸/identity key的缩略图服务与内存预算 | P04/U07/U09 |
| R05 | 2.5s signature、6s卷轮询 | 每次重复扫描与排序 | watcher事件合并、active恢复重扫、显式刷新 | P08/C02 |
| R06 | 多tabs mounted、多个监听owner | 内存与事件处理范围难以控制 | 一个共享服务，tab保留模型，inactive停止高频任务 | S05/U03 |
| R07 | Explorer/Settings/AI仍有大owner | 迁移时容易复制巨型文件 | 按domain/state/view分职责，app.rs只装配 | 02/U/C各卡 |
| R08 | store JSON索引+分文件历史 | 多次保存不天然原子 | SQLite唯一Store、短事务、索引化查询 | C11/C15 |
| R09 | AI请求/执行/undo分散于TS | 计划与实际路径、真实产物可能失配 | backend计划绑定选择，效果由执行器返回 | C13–C16 |
| R10 | 原创建后缀耗尽返回原目标 | 确定性覆盖路径 | 独占创建/no-replace，耗尽报Conflict | C04/P01 |
| R11 | ZIP预检与写入路径、父symlink | 预检不能证明实际写入安全 | 一个规范计划、锚定目录句柄、预算 | C07/P01 |
| R12 | transfer创建文件权限 | mode/ACL可能与源不同 | 定义并测试权限/元数据复制策略，不无声扩大访问 | C05/P01 |
| R13 | SSH握手直接认证 | 缺少服务器身份确认 | 未知key先确认，变化阻断，认证前验证 | C09/U15 |
| R14 | 旧FTP6.2.0特定EOF路径 | UI超时不等于worker停止 | 升级/修复可证EOF路径、socket期限、permit回收 | C10 |
| R15 | endpoint字符串与credential引用 | host编辑后可能重绑旧secret | 结构化origin与凭据状态，变更明确处理 | C08/P07/U15 |
| R16 | AI key存在settings持久化路径 | secret生命周期混在UI偏好 | 统一SecretStore/Keychain，导出脱敏 | C11/C13/P07 |
| R17 | 命令模板双层quote | 字符转义放到错误上下文会失效 | 命令/参数结构化，限定placeholder语法 | P06 |
| R18 | 备份保留自动命令配置 | 导入后的普通操作可能执行外来命令 | 导入仅保存待信任配置，明确启用后执行 | C12/U13/P06 |
| R19 | 旧history canUndo与路径存在判定 | 新对象可能占据旧路径 | 新effect保存identity，执行时重验；旧导入只读 | C15/C16 |
| R20 | duplicate_as_alias实际复制 | 产品名称承诺不准确 | 改为“制作副本”，保留复制行为 | C04/U10 |
| R21 | EXDEV复制保留源 | UI若显示“移动”会误导 | CopiedCrossDevice/source_retained清晰呈现 | C05/U11 |
| R22 | 分栏preview历史缺陷 | 根目录lookup无法代表后代选中 | pane独立请求与选择，来源明确 | U05/U08/U09 |
| R23 | Fast ExternalPaths写入空分支 | 系统文件复制缺口 | NSURL/NSPasteboard独立实现 | P02/V03 |
| R24 | Fast拖放源mask与目的推断 | 无完整修饰键/跨窗事务语义 | 一次request_id、明确copy/move、外部Copy | P03/U03 |
| R25 | Material0.3字体/主题bridge | 部分控件不会跟应用font/token | 统一theme投射+最小字体hook补丁 | U02 |
| R26 | 原默认blur32 | 重效果与性能目标冲突 | 新默认flat/0，用户可显式开材质 | U02/P09 |
| R27 | .gitignore忽略*.lock | Rust发布依赖不可复现 | 新工程跟踪Cargo.lock与toolchain | S02/S06 |
| R28 | README/FEATURES/TODO与源码漂移 | 后续模型可能按旧计划反复改错 | 170行功能清单/78命令/source baseline，以源码核对 | I01/I06 |

这些项目的具体行为测试位于C/U/P任务卡和07。表中的“决定”是新项目目标；不能把它当旧项目已修复结果。

## 2. 必须保持、不能以优化为由删除

- 用户可以管理其有权限访问的本地路径、外卷和挂载网络盘；不把current directory当全局授权沙盒。
- 明确调用终端、自定义扩展、合法HTTP/HTTPS/mailto、Ollama回环、用户主动选择的FTP/HTTP兼容端点保留相应入口与反馈。
- 删除只移至废纸篓；不因外卷不支持就永久删除。
- 复制保留symlink本身；用户显式浏览symlink目录仍可用。安全输出链的no-follow不能扩大成禁止全部symlink。
- 手动文件操作与AI共用真正的执行器，但AI只获得已确认对象和目的地的操作权限。
- 完整的中文/英文、布局调整、15色覆盖、font、壁纸、收藏/最近/标签、分页历史和取消能力有明确去向。

## 3. 不扩大本轮的能力

| 能力 | 原状 | 处理 |
|---|---|---|
| Finder真实alias | 名称存在但实际是副本 | 新版诚实命名，不承诺真正alias |
| 远程上传/下载/删除/重命名 | 连接与只读浏览为当前边界 | 不实现；远程写作为未来独立规格 |
| AirDrop / 智能文件夹 / 双窗格 / Stack | 待办或想法 | 保留在清单，首版不挂空按钮 |
| 系统颜色标签xattr | 现为本地应用标签 | 保持本地语义；不把导入视为写Finder标签授权 |
| 自动壁纸取色 | Material种子色可用，图像提取不完整 | 支持手选seed；图像量化另立增强 |
| Windows/Linux同等交付 | GPUI生态有平台支持，但原产品macOS依赖很深 | 只保持模块边界，另做系统实现和验收 |
| App Store / 默认文件管理器 / 云同步 | 明确不做 | 不因技术迁移自动加入 |

## 4. 真正待验证的条件

依赖组合编译、Material所有控件的字体覆写、真实IME/VoiceOver、native view层叠与释放、Finder多来源拖放、新app FDA、Intel/最低macOS、Sparkle新feed和性能对照都留有对应卡。每项都有owner与完成证据，不用一句“后面再优化”掩盖。

遇到新的库限制，先找最小可重现示例和固定版本源码。修复应用调用方式、补一个明确缺口、升级单一依赖或调整能力声明，是不同决策；记录影响后选择，不堆无边界fallback。
