# Aether 插件 SDK

[`aether-plugin-sdk`](aether-plugin-sdk/Cargo.toml) 提供按 WIT world 分代的 Rust Component SDK。**crate 版本为 `0.1.0`，与插件清单的 `apiVersion` 分开。** 先按能力选择接口，再用同一源码版本的 [CLI、宿主和开发指南](../docs/plugins/README.md)构建、授权及验证。

| 能力 | API 指南 | Cargo feature | WIT 目录 |
| --- | --- | --- | --- |
| 命令、受控文件读取与表格预览 | [0.1](../docs/plugins/code-plugins.md) | 默认 | [wit](aether-plugin-sdk/wit/) |
| ZIP 压缩流 | [0.2](../docs/plugins/archive-and-overrides.md) | `archive` | [wit-v02](aether-plugin-sdk/wit-v02/) |
| 表面几何 | [0.3](../docs/plugins/rendering-algorithms.md) | `surface` | [wit-v03](aether-plugin-sdk/wit-v03/) |
| 行为替代、代理与环绕 | [0.4](../docs/plugins/surface-and-behavior.md) | `behavior` | [wit-v04](aether-plugin-sdk/wit-v04/) |
| AI 请求与响应编解码 | [0.5](../docs/plugins/ai-codecs.md) | `ai-codec` | [wit-v05](aether-plugin-sdk/wit-v05/) |
| 远程目录可见性 | [0.6](../docs/plugins/remote-visibility.md) | `remote-visibility` | [wit-v06](aether-plugin-sdk/wit-v06/) |
| 批量改名建议 | [0.7](../docs/plugins/rename.md) | `rename` | [wit-v07](aether-plugin-sdk/wit-v07/) |

## 兼容约定（开发分支）

- **稳定边界是上表的 7 个 WIT world。** 已有 world 的函数名、入参、结果、错误类别和默认权限不原地变更语义。新增不兼容能力需另开版本，同时保留旧宿主分派与旧包测试。Rust 生成绑定和宿主进程 IPC 不作为跨版本 ABI；请锁定 crate、工具链和依赖。
- 清单 v1 支持 API 0.1.x；v2 支持 0.1.x、0.2.x 及 0.3.0 到 0.7.0 的明确版本。SDK 里所有 WIT 均为相应的 .0 版本。不能只调高清单里的数字来升级组件。
- 先用 `aether-plugin validate` 读清单和包内声明。再用 `aether-plugin compat package.aether-plugin` 对照可信宿主的真实绑定检查导入、导出和签名。默认只找 CLI 旁的宿主；可显式传 `--host /path/to/aether-plugin-host`。预链接不创建实例、不运行激活函数、不授予权限。实际授权、互斥与资源限制要在安装审阅和运行中分别验证。
- [生成最小独立工程](../docs/plugins/README.md#生成第一个插件开发分支) 后可以用 `AETHER_STARTER_PACKAGE=/absolute/path/summary.aether-plugin cargo test --locked -p aether-plugin-host --test starter -- --ignored` 从仓库运行宿主集成测试。它用临时配置走审阅、安装、调用与停用。

## 在独立工程中使用

复制完整的 `sdk/aether-plugin-sdk/`，包括 `Cargo.toml`、`src/` 和表中全部 WIT 目录。SDK 显式声明依赖版本，不依赖应用 workspace 或私有绑定。按[独立示例](../examples/README.md)保留相对路径，在插件的 `Cargo.toml` 中声明本地依赖，例如：

```toml
[dependencies]
aether-plugin-sdk = { version = "=0.1.0", path = "../../sdk/aether-plugin-sdk" }
```

以上为默认接口，提供 `Guest`、类型化的宿主调用、`SelectedFileReader`、错误类型和 `export_plugin!`。其他接口请参考相应示例的 feature、导出与清单。SDK 按自己的 Cargo 许可证分发；本仓库提供源码，不依赖 crates.io 上存在同名包。
