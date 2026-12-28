# 开发压缩插件与明确替代现有贡献

更新日期：2026-12-28。本指南对应清单 v2、experimental API 0.2 `archive-plugin` world，以及同版本公共 SDK。旧清单 v1 与 API 0.1 的命令、预览接口继续可用；API 0.1 插件可使用清单 v2 声明替代和互斥关系。

## 从官方 ZIP 改写自己的编码算法

[ZIP 压缩示例](../../examples/plugin-zip-archive/README.md)是完整独立工程，只依赖公共 SDK 和 ZIP 库。将示例与 `sdk/aether-plugin-sdk` 复制到应用仓库外，保持相对目录，运行：

```sh
cargo test --locked
cargo component build --release --locked
```

SDK 依赖需启用 `features = ["archive"]`。使用 `aether_plugin_sdk::v02::{Guest, ArchiveWriter, EntryReader}` 与 `export_archive_plugin!`，组件导出 `aether:plugin@0.2.0` 的 `archive-plugin` world。旧 `export_plugin!` 保持 API 0.1；一个组件只选择一个 world。

将 release 组件命名为 `plugin.wasm`，连同清单交给公开 CLI 的 `validate → pack → inspect`。命令与[快速开始](README.md)相同；官方示例组件名为 `aether_plugin_zip_archive.wasm`。`inspect` 输出完整清单，包含贡献 ID、handler、slot、替代目标与互斥包 ID。

```json
{
  "manifestVersion": 2,
  "id": "my-team.stored-zip",
  "name": "Stored ZIP",
  "description": "使用 Stored 编码生成 ZIP。",
  "version": "0.1.0",
  "apiVersion": "0.2.0",
  "capabilities": ["archive-input.read", "archive-output.write"],
  "contributes": {
    "commands": [],
    "previews": [],
    "archiveEncoders": [{
      "id": "stored",
      "name": "ZIP / Stored",
      "handler": "encode",
      "slot": "archive.create.zip.v1"
    }]
  }
}
```

清单最多允许 4 个归档贡献，当前 slot 仅接受 `archive.create.zip.v1`。贡献 ID 与命令、预览共用包内命名空间。用户安装时在同一个审阅窗口确认准确权限及互斥影响，成功后默认启用；仍须明确选为 ZIP 提供方。多个 ZIP 插件可同时启用，只有选定提供方处理压缩。停用、更新或卸载后不会自动换用另一编码器。

## 顺序消费输入，向唯一输出追加字节

`Guest::invoke_archive(handler, request_id, ArchiveContext)` 接收本次调用的 output token。宿主不向组件提供源路径、暂存路径或最终路径。

1. 调用 `host::next_entry(request_id)` 获取下一个 `ArchiveEntry`，直到返回 `None`。
2. 普通文件通过 `EntryReader` 读到 EOF，再调用 `reader.finish()`。目录和链接按条目元数据编码后，调用 `host::finish_entry`；链接提供的是文本，不跟随目标。
3. 使用 `ArchiveWriter` 的 `Write` 接口向本次 output token 顺序写入。ZIP 库使用 `ZipWriter::new_stream`，无需 Seek。
4. 显式 finish 编码器以写出完整 ZIP 尾部；传播所有读取、写入和取消错误。

输入 token、offset 与 finish 状态均受检查。每次传输至多 64 KiB，输出只允许顺序追加。吞掉 broker 错误后继续输出，也不能让失败任务变成成功。组件不能 rename、提交文件、修改其他插件或写入历史。

Core 锚定已确认输入、检查文件身份、分配暂存文件，并解码输出逐项验证名称、类型、大小和内容。验证完成且最终授权仍有效时才提交；失败或取消清理暂存并保留源。手工压缩与 AI 计划都使用审阅时冻结的实际贡献与包 hash，排队期间提供方变化会要求重新审阅。

默认执行预算：100000 项、128 层目录、每个名称 4096 UTF-8 字节、单文件 8 GiB、总输入 20 GiB、输出 24 GiB。组件还受 256 MiB 线性内存、fuel 和运行监督限制；这些数值是上限，不保证任意算法或输入都能在额度内完成。应使用 release 组件与实际数据测量。

## 替代准确贡献，保留其他入口

需要把现有入口路由到自己的实现时，在同 kind 贡献上声明 `replaces`：

```json
{
  "id": "fast-checksum",
  "title": "我的校验算法",
  "handler": "calculate",
  "replaces": [{
    "kind": "command",
    "pluginId": "example.checksum",
    "contributionId": "calculate"
  }]
}
```

声明只产生可审阅候选。用户明确确认后，宿主绑定目标与替代贡献的准确 ID 和双方实际包 hash。匹配不使用显示标题、handler、文件后缀或安装顺序。原包的其他贡献不受影响；目标包仍需启用且获授权。解除替代后，原贡献在其权限仍有效时恢复。

每个贡献最多声明 16 个目标。目标和替代者必须同 kind；预览需覆盖目标全部扩展名，归档需同 slot。当前拒绝自环、环、传递替代链和同目标多个活跃替代者。目标未安装时只显示诊断，不自动安装。更新、回退或重新安装不会复活旧 hash 的替代同意。

仅想让用户选用另一 ZIP 编码器时，无需声明 `replaces`；同 slot 的手动选择已满足需求。

### 分开替代命令和预览

官方 `example.data-preview` 的命令 `preview-data` 和预览 `data-table` 共用 `preview` handler。[外部示例清单](../../crates/aether-plugin-host/tests/fixtures/metadata-probe/overrides.json)也用同一个 `metadata` handler 提供两个入口：

| 确认的替代 | 执行原命令 | 打开原预览 |
| --- | --- | --- |
| 仅审阅，未确认 | CSV 内容 | CSV 内容 |
| 仅确认命令 `describe` | 文件名与字节数 | CSV 内容 |
| 再确认预览 `card` | 文件名与字节数 | 文件名与字节数 |
| 解除命令，保留预览 | CSV 内容 | 文件名与字节数 |

替代者只使用自己获得的权限。示例声明 `capabilities: []`，从官方入口调用时也只能读取选区元数据。若改用示例的 `probe-read` 命令替代原命令，尝试读取文件内容会得到 `PermissionDenied`。

停用替代包会挂起绑定，原入口恢复。重新启用同一个包时，审阅计划会列出将恢复的绑定；确认后，新请求才会再次使用替代者。停用前排队的请求仍然失效。要永久撤回某一条替代，请解除该绑定。重新安装即使包内容完全相同，也须重新确认替代。

## 互斥包需用户批准停用集合

清单 v2 根级可声明 `"conflicts": ["other-team.incompatible-plugin"]`，至多 16 个准确插件 ID，拒绝自身、重复项和通配符。任一方声明就形成双向约束，与安装或启用顺序无关。

宿主在启用前列出需停用的包、丢失的贡献、ZIP 提供方变化与失效关系。取消不改变状态；确认才将批准的停用集合与新启用一次提交。停用不等于撤销权限，也不自动重新启用以前因冲突而停用的包。另一个窗口改变注册表后，旧确认失败，需要重新审阅。

同标题命令和同扩展名预览允许共存。互斥只用于确实不能同时启用的包；插件声明不会自行禁用其他包。

## 用实际开发路径检验合同

至少完成安装、取消审阅、授权拒绝、启用、选择、执行、取消、停用、重新安装、回退与卸载。替代插件还应验证准确目标与同 handler 的其他贡献；互斥应验证两种启用顺序。归档应覆盖空文件、Unicode、目录、链接、输出位于源目录内及源变化。

构建成功后仍需通过真实 Host 和应用验证。仓库的 `aether-plugin-host/tests/archive.rs` 与 `archive_external.rs` 提供显式组件门控的真实集成测试；未提供组件而忽略的测试不算通过。独立开发不应依赖 GPUI、Core 或直接修改数据库完成正常操作。

从仓库根目录运行下面的命令。参数指向已构建的官方 `checksum.aether-plugin`，也可以使用完整版应用中 `Contents/Resources/Plugins/` 下的同名文件。

```sh
python3 crates/aether-plugin-host/tests/fixtures/archive-external/run.py plugins/code/checksum.aether-plugin
```

[复验脚本](../../crates/aether-plugin-host/tests/fixtures/archive-external/run.py)将公开 SDK 和两个独立工程复制到仓库外，以锁定依赖构建 Stored ZIP 0.1.0、含异常输入场景的 0.1.1 和 FNV-1a 命令。它使用公开 CLI 校验、打包和检查三个组件，再运行原有的 5 项 `archive_external` 测试。夹具不随应用分发。复验包括真实文件输出、更新与回滚、异常输入不提交、单方声明的双向互斥，以及绑定和解除精确命令替代。

要复验上面的命令与预览，用[快速开始](README.md)的工具链，传入含官方 `data-preview.aether-plugin` 的**目录**。脚本使用 `--locked --offline`，需已缓存仓库和 `metadata-probe` 的 Cargo 依赖。

```sh
python3 crates/aether-plugin-host/tests/fixtures/metadata-probe/run_overrides.py plugins/code
```

[脚本](../../crates/aether-plugin-host/tests/fixtures/metadata-probe/run_overrides.py)在仓库外仅用公开 SDK 构建组件，使用 CLI 校验、打包和检查，再运行 [2 项真实 Host 测试](../../crates/aether-plugin-host/tests/overrides_external.rs)。预期 `2 passed; 0 failed; 0 ignored`。测试使用独立临时配置和真实 CSV 文件，不需要启动 GPUI。
