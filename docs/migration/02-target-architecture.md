# 02 · 独立新项目的架构和依赖

## 1. 工程位置与身份

旧项目路径和 GPUI 项目路径由实施任务分别通过 `AETHER_LEGACY_ROOT` 与 `AETHER_GPUI_ROOT` 指定。两者必须是任务专用变量，不覆盖 HOME。当前只是文档，实施任务才创建新目录。

| 项 | 新值 |
|---|---|
| Cargo binary/package | `aether-gpui` |
| Display name | `Aether Explorer GPUI` |
| Bundle identifier | `com.aether.explorer.gpui` |
| App support | `~/Library/Application Support/com.aether.explorer.gpui/` |
| DB | 上述目录下 `aether.sqlite3` |
| Cache | `~/Library/Caches/com.aether.explorer.gpui/` |
| Logs | `~/Library/Logs/Aether Explorer GPUI/` |
| Keychain service | `com.aether.explorer.gpui`，账户再按provider/connection区分 |
| Feed | 由新项目发行配置 `AETHER_GPUI_FEED_URL` 指定；不复用旧latest.json |

开发/测试允许通过明确的 `AETHER_GPUI_DATA_DIR` 指向临时profile。该变量只改变新项目路径，不将旧profile作为可写测试目录。两个应用可以同时安装；对于同一用户文件的并发写入，文件操作仍需重新核对状态。

## 2. 目标目录

```text
aether-explorer-gpui/
  Cargo.toml                 # workspace和共享依赖
  Cargo.lock                 # 应用必须跟踪
  rust-toolchain.toml
  README.md
  LICENSE
  THIRD_PARTY_NOTICES.md
  crates/
    aether-core/
      src/
        lib.rs
        domain/              # location, entry, identity, error, task
        fs/                  # scan, metadata, create, names, hash
        transfer/            # plan, execute, conflicts, registry
        archive/             # zip plan, extraction, limits
        remote/              # config, session, sftp, ftp, webdav
        ai/                  # providers, plan, validate, execute
        history/             # actual effects, query, undo
        settings/            # typed defaults and import validation
        storage/             # sole SQLite/schema/transaction owner
        platform.rs          # narrow ports and platform-neutral DTOs
        secrets.rs
      tests/
    aether-platform-macos/
      src/
        lib.rs
        atomic_fs.rs
        clipboard.rs
        drag.rs
        preview.rs
        thumbnails.rs
        permissions.rs
        keychain.rs
        terminal.rs
        menus.rs
        appearance.rs
        volumes.rs
        watcher.rs
        diagnostics.rs
        updater.rs
      tests/
    aether-gpui/
      src/
        main.rs
        app.rs               # composition，禁止堆业务实现
        services/            # runtime, directory_controller等UI任务桥
        state/               # app/window/tab/selection/column reducers
        actions/             # one typed action registry
        theme/               # Scheme、Kit桥、font、density
        views/               # 各功能view；细分以U卡为准
        i18n/
      assets/
      tests/
  tests/fixtures/            # 合成文件、旧数据、mock响应
  scripts/                   # check、package、验证脚本
  packaging/macos/
  docs/migration/            # 本文档包副本
  docs/evidence/
  .github/workflows/
```

领域内部可以按任务卡细分文件，不新增一个与已有owner竞争的service。UI具体文件以U卡为准，平台以P卡为准；跨模块类型以03为准。

## 3. 运行关系

```mermaid
flowchart TB
  User[用户输入 / 原生菜单] --> UI[GPUI + Material Views]
  UI --> State[Window / Tab / Selection 状态]
  State --> Bridge[AppServices / 有界任务桥]
  Bridge --> Core[Core 文件 / 传输 / 远程 / AI]
  Core --> Store[唯一 SQLite Store]
  Core --> Port[窄平台接口]
  Port --> Mac[macOS 原子文件 / Trash / Keychain]
  UI --> Native[主线程 NativeView / Clipboard / Menus]
  Core --> Result[实际 OperationEffect / 批次结果]
  Result --> State
```

Core负责事实和业务结果；UI不推测任务是否成功，不通过看到源文件消失来构造历史。数据库不承担文件系统事务，磁盘提交成功后写实际effect；记录失败要可见并保留待落盘结果，不能为“日志成功”重新执行文件动作。

## 4. 固定依赖与更新纪律

核心UI组合：

```toml
[workspace]
members = [
  "crates/aether-core",
  "crates/aether-platform-macos",
  "crates/aether-gpui",
]
resolver = "2"

[workspace.package]
edition = "2024"
rust-version = "1.98"
license = "MIT"

[workspace.dependencies]
gpui-kit = "=0.11.0"
gpui-kit-material = "=0.3.0"
```

这是workspace公共声明片段，成员manifest仍要按S卡建立。保留Material默认feature，统一使用其 `gpui-fast =0.1.19` 路径。应用从 `gpui_kit` facade 导入GPUI类型，不能额外写 `gpui = "0.2"` 或引入Zed main导致两套Entity/Window类型。锁定后用cargo tree核对实际backend和许可证。

参考工具链候选：

```toml
[toolchain]
channel = "1.98.1"
profile = "minimal"
components = ["rustfmt", "clippy"]
```

`references/registry-snapshot.json`只记录调研时registry稳定版元数据，不能当整组编译通过。非UI依赖在负责卡加入：tokio(runtime)、rusqlite(bundled)、serde/json、notify、reqwest、ssh2、FTP库、zip、image、keyring或直接Security.framework绑定、tracing、tempfile。避免一开始安装全部最新版本；一次加入一个领域所需依赖，记录实际version/MSRV/features，测试后提交Cargo.lock。旧项目的 `*.lock` 忽略规则不复制。

已知旧suppaftp6.2.0和zip旧依赖问题不能随源码原封不动带入；C07/C10必须选择修复后的实现并覆盖已确认用例。不要仅凭一个新版号宣称所有漏洞消失，检查具体公告、影响版本和可达路径。

## 5. 允许的一项依赖补丁

Material字体覆写能力由U02核实。若发布API无法保持原有自定义字体，允许在新项目 `vendor/gpui-kit-material/` 保存最小补丁（仅实际必要的crate，不复制整库gallery），并以 `[patch.crates-io]` 连接。补丁必须有：原release/commit、上游许可、diff、原因、font覆盖回归和去除条件。应用其它页面不得各自重绘Material输入框来绕开它。

这是明确的能力缺口处理；不预先fork Kit/Fast，不把fork变成默认解决一切的办法。补丁改变控件行为则新增对应测试，依赖图仍只有一种GPUI backend。

## 6. 线程、通道和资源

UI线程不能做磁盘、数据库或网络阻塞工作。应用创建一个runtime，异步reqwest和有界blocking jobs由它执行，GPUI只await返回；Tokio handle不能在任意view重新创建。

分类预算与generation规则见03。长任务取消是合作式的，远程套接字必须同时有读写/整体截止时间；只drop Future不能证明blocking worker结束。TaskRegistry属于共享AppServices，多窗口观察同一任务。关闭一个窗口不取消其它窗口的任务；关闭最后窗口时按P/U卡的退出确认/后台任务策略处理。

缩略图分磁盘缓存和内存/GPU纹理缓存。缓存key含文件identity或路径+mtime+length、尺寸、生成器版本；推荐初始GPU/解码预算128MiB、磁盘512MiB，均为可调整预算。尺寸先限到实际显示需求，不能原图全量解码后只在GPU上缩小。没有任务和动画时停止安排frame；系统reduced-motion下使用静态状态反馈。

## 7. 最小足够的抽象

保留必要的SecretStore、TrashService、AtomicFs等接口以隔离系统和测试。文件读取、排序、选择、分页使用具体实现，不建设泛型插件市场。SQLite只有一个schema owner；新领域需要数据时扩同一个Store，不另写JSON真源。

一次迁移一个真实用户路径：读取目录→选中文件→动作→真实结果→历史→刷新。禁止先建几十个空模块，再把它们写成“完成80%”。不因为源文件超过某行数机械拆分：拆分点必须是一项独立责任和可测试契约。

## 8. 并行写入规则

- root/integrator：workspace、Cargo.lock、03契约、AppServices composition、任务索引。
- core owner：领域服务和schema；平台owner：macOS实现；UI owner：GPUI状态与视图。
- 新依赖先提交所需name/version/features给依赖owner，由一个人编辑root manifest和lock。
- 卡片需要别人的类型但尚未提供时，将需求挂到依赖卡；不本地复制同名struct临时接线。
- 任务卡结束给消费者类型、来源、证据和已知限制；不要求消费者重复上游已经有效的同一检查。
