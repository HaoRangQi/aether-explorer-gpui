# 独立代码插件示例

两个示例只依赖公开 [`aether-plugin-sdk`](../sdk/aether-plugin-sdk/Cargo.toml) 与各自算法/解析库，不引用应用内部 crate；每个目录有独立 Cargo workspace、`Cargo.lock`、清单和测试。

| 示例 | 命令 / 预览 | 实际算法与限制 |
| --- | --- | --- |
| [plugin-checksum](plugin-checksum/README.md) | 多文件 SHA-256 | 64 KiB 流式读取，逐文件状态，失败继续、取消整体结束，分批发布结果。 |
| [plugin-data-preview](plugin-data-preview/README.md) | CSV/JSON 数据表 | CSV quoting/newline、JSON 数组/对象，至多 10000 行，输入/列/字段/结果均有预算。 |

先阅读[开发快速开始](../docs/plugins/README.md)与[API 0.1 参考](../docs/plugins/code-plugins.md)。API 为 experimental，使用同版本 SDK、工具与宿主。

## 复制到应用仓库外

下面命令从仓库根目录执行，只复制开发者需要的 SDK 与示例。新目录不依赖宿主 workspace：

```sh
source_root="$PWD"
kit_root=$(mktemp -d /tmp/aether-plugin-kit.XXXXXX)
mkdir -p "$kit_root/sdk" "$kit_root/examples"
cp -R "$source_root/sdk/aether-plugin-sdk" "$kit_root/sdk/"
cp -R "$source_root/examples/plugin-data-preview" "$kit_root/examples/"
cd "$kit_root/examples/plugin-data-preview"
cargo test --locked
cargo component build --release --locked
```

日常分发 SDK 时只需提供 SDK 源码/WIT，示例只需源码、清单、工具链与 lockfile；`target` 不属于源码依赖或插件包。复制已有构建目录不会参与新的依赖解析，但可删除新目录内自己的 `target` 以复验干净构建。

## 打包到新输出目录

`aether-plugin` 是开发工具，仓库构建方式为 `cargo build -p aether-plugin-cli --locked`，产物是 `target/debug/aether-plugin`（Windows 为 `.exe`）。将其所在目录加入 `PATH`，或在下列命令中使用绝对路径。

在插件目录运行：

```sh
aether-plugin validate aether-plugin.json
cargo component build --release --locked
output_root=$(mktemp -d /tmp/aether-preview-package.XXXXXX)
mkdir "$output_root/bundle"
cp aether-plugin.json README.md "$output_root/bundle/"
cp target/wasm32-wasip1/release/aether_plugin_data_preview.wasm "$output_root/bundle/plugin.wasm"
aether-plugin pack "$output_root/bundle" --output "$output_root/data-preview.aether-plugin"
aether-plugin validate "$output_root/data-preview.aether-plugin"
aether-plugin inspect "$output_root/data-preview.aether-plugin"
```

预期 `validate` 显示 `valid example.data-preview 0.1.0 0.1.0`；`inspect` 显示 1 个 command、1 个 preview，并列出根目录 `aether-plugin.json` 与 `plugin.wasm`。输出必须在打包源目录之外，且工具拒绝覆盖已有文件。重新打包请使用新目录或新文件名。

打包仅选取根目录 `aether-plugin.json`、`plugin.wasm`、可选 `README.md`/`LICENSE` 与 `assets/`；不加入 `Cargo.toml`、源码或 `target`。包至多 128 MiB、512 项，拒绝符号链接、路径穿越和重复条目。验证包结构不等于目标平台执行验收。
