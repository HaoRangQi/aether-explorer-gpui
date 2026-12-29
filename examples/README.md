# 独立代码插件示例

各示例只依赖公开 [`aether-plugin-sdk`](../sdk/aether-plugin-sdk/Cargo.toml) 与各自算法库。每个目录有独立 Cargo workspace、`Cargo.lock` 和清单。15 个示例中，11 个列在[官方构建清单](../plugins/official.json)中；批量添加前缀、水波、暮色代理与柔光环绕是第三方本地安装示例。

| 示例 | 命令 / 预览 | 实际算法与限制 |
| --- | --- | --- |
| [plugin-checksum](plugin-checksum/README.md) | 多文件 SHA-256 | 64 KiB 流式读取，逐文件状态，失败继续、取消整体结束，分批发布结果。 |
| [plugin-data-preview](plugin-data-preview/README.md) | CSV/JSON 数据表 | CSV quoting/newline、JSON 数组/对象，至多 10000 行，输入/列/字段/结果均有预算。 |
| [plugin-selection-report](plugin-selection-report/README.md) | 选区报告 | 无文件内容读取权限，逐文件和总计显示数量、已知大小与未知大小数。 |
| [plugin-text-analysis](plugin-text-analysis/README.md) | 文本统计／文本预览 | UTF-8 Unicode 字符、单词、行、LF／CRLF；每文件 32 MiB。 |
| [plugin-file-compare](plugin-file-compare/README.md) | 比较两文件 | 流式逐字节比较、首差异的零基偏移、实际大小；每文件 128 MiB。 |
| [plugin-archive-preview](plugin-archive-preview/README.md) | ZIP 目录表与[只读快照](../docs/plugins/README.md#从结果表提供只读目录开发分支) | `0.1.2` 读取中央目录，不解压；同名文件按行区分，保留原表。32 MiB／10,000 项。 |
| [plugin-image-info](plugin-image-info/README.md) | 批量图像信息／预览 | 按实际内容识别五种格式、编码宽高与像素数，不解码像素；32 MiB／1024 文件。 |
| [plugin-zip-archive](plugin-zip-archive/README.md) | ZIP 压缩提供方 | API 0.2 受限归档流，guest 编码 Deflate／ZIP64，Core 验证和提交。 |
| [plugin-refraction](plugin-refraction/src/lib.rs) 和 [plugin-ripple](plugin-ripple/src/lib.rs) | 折射与水波 | API 0.3，在独立组件内计算位移与高光。 |
| [plugin-ai-codec](plugin-ai-codec/README.md) | AI 模型格式适配 | API 0.5，编解码模型列表、请求与响应；网络与凭据由宿主管理。 |
| [plugin-remote-visibility](plugin-remote-visibility/README.md) | 远程目录筛选 | API 0.6，按叶名过滤可见性；不读取文件内容，也不修改远程文件。 |
| [plugin-batch-rename](plugin-batch-rename/README.md) | 批量添加前缀、整理进度分组 | [API 0.7](../docs/plugins/rename.md) 只建议新文件名，由用户修改、勾选并确认。宿主按[前缀规则](plugin-batch-rename/assets/aether-file-view.json)分组。 |
| [plugin-dusk](plugin-dusk/src/lib.rs) 和 [plugin-soften](plugin-soften/src/lib.rs) | 暮色代理与柔光环绕 | API 0.4，替代、转交、提前返回与逆序处理。详见[开发步骤](../docs/plugins/surface-and-behavior.md)。 |

在仓库根目录使用 Python 3.11+ 运行 `python3 scripts/build-plugins.py`，构建并校验清单内的 11 个 `.aether-plugin`，生成 `plugins/code/catalog.json` 供官方目录和两平台打包使用。目录不扫描历史包，也不授予权限。更新官方插件时，同步修改 `Cargo.toml` 和 `aether-plugin.json` 中的包版本，并更新对应的 `Cargo.lock`。脚本按版本隔离中间产物，避免切换版本时打入旧组件。

静态主题使用公开 JSON，无需 Rust 或 Component；当前随附的[国风雅色 2.0](../plugins/themes/chinese-elegance-v2.json)提供 10 组三色方案。旧“中国色”仅保留迁移兼容，不能安装或选择。主题格式与限制见[主题插件指南](../docs/plugins/theme-plugins.md)。

先阅读[开发快速开始](../docs/plugins/README.md)、[API 0.1 参考](../docs/plugins/code-plugins.md)与[压缩和替代指南](../docs/plugins/archive-and-overrides.md)。API 为 experimental，使用同版本 SDK、工具与宿主。

## 复制到应用仓库外

先按[开发指南](../docs/plugins/README.md)准备 Rust、Wasm 目标与 `cargo-component`。下面命令从仓库根目录执行，只复制开发者需要的 SDK 与示例。新目录不依赖宿主 workspace：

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
aether-plugin validate .
cargo component build --release --locked
output_root=$(mktemp -d /tmp/aether-preview-package.XXXXXX)
mkdir -p "$output_root/bundle/assets"
cp aether-plugin.json README.md "$output_root/bundle/"
cp assets/aether-selection.json "$output_root/bundle/assets/"
cp target/wasm32-wasip1/release/aether_plugin_data_preview.wasm "$output_root/bundle/plugin.wasm"
aether-plugin pack "$output_root/bundle" --output "$output_root/data-preview.aether-plugin"
aether-plugin validate "$output_root/data-preview.aether-plugin"
aether-plugin inspect "$output_root/data-preview.aether-plugin"
```

预期 `validate` 显示 `valid example.data-preview 0.1.2 0.1.0`；`inspect` 显示 1 个 command、1 个 preview，并列出 `aether-plugin.json`、`plugin.wasm` 和 `assets/aether-selection.json`。输出必须在打包源目录之外，且工具拒绝覆盖已有文件。重新打包请使用新目录或新文件名。

改用 ZIP 示例时，复制 `plugin-archive-preview`，组件名换成 `aether_plugin_archive_preview.wasm`，输出名换成 `archive-preview.aether-plugin`。打包前还需把 `assets/aether-directory.json` 连同选区规则放进 `bundle/assets/`。漏掉目录声明时，命令仍会返回表格，但没有“浏览目录”入口。

打包仅选取根目录 `aether-plugin.json`、`plugin.wasm`、可选 `README.md`/`LICENSE` 与 `assets/`；不加入 `Cargo.toml`、源码或 `target`。包至多 128 MiB、512 项，拒绝符号链接、路径穿越和重复条目。验证包结构不等于目标平台执行验收。
