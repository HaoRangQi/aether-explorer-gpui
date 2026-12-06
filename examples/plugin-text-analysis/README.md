# 文本统计

选中 UTF-8 文本后，从“插件工作台”执行“统计文本”，或为匹配的文本文件选择“文本统计”预览。每个文件显示字节数、Unicode 字符数、单词数、行数及 LF／CRLF 数量。读取只通过公共 SDK 的 `SelectedFileReader` 和本次选区 token；需要授予 `selected-files.read`。

## 构建与安装

在本目录使用 Rust 1.99.1、`wasm32-wasip1` 和 `cargo-component` 0.21.1：

```sh
cargo test --locked
cargo fmt -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo component build --release --locked
```

组件输出为 `target/wasm32-wasip1/release/aether_plugin_text_analysis.wasm`。按照[打包步骤](../README.md)把组件复制为包根目录 `plugin.wasm`，与本目录 `aether-plugin.json` 打成 `text-analysis.aether-plugin`。清单 ID 为 `example.text-analysis`；命令 ID 为 `analyze-text`，预览 ID 为 `text-stats`，两者调用 handler `analyze`。预览匹配 `txt`、`md`、`log`、`rs`、`py`、`js`、`ts`、`toml`、`yaml`、`yml`、`css`、`html`。

仓库外开发仅需复制本目录及 `sdk/aether-plugin-sdk`，调整 Cargo 中 SDK 的相对 `path`；无需宿主内部 crate、私有 binding 或 WIT 副本。本目录拥有独立 workspace、lockfile 和 target。

## 统计规则

- 字节为实际读取的文件字节；字符为 Unicode 标量，组合字符分别计数，BOM 如存在也计入。
- 单词为 Unicode 空白分隔的非空片段，例如连续中文字符会形成一个片段；不进行语言分词。
- LF 列只统计单独的 `\n`，CRLF 列统计 `\r\n` 对。CRLF 跨读取边界仍算一对；单独的 `\r` 属于空白，但不单独换行。
- 行数为 LF 与 CRLF 总数，加上末尾未换行的非空内容。空文件为 0 行；`abc` 和 `abc\n` 都是 1 行。

例如 `你好 世界\r\nRust 🦀\n末行` 的结果为 31 字节、16 字符、5 单词、3 行、1 LF、1 CRLF。

原生表格列依次为 `File`、`Bytes`、`Characters`、`Words`、`Lines`、`LF`、`CRLF`、`Status`。成功状态为 `OK`。无效 UTF-8、文件变化、不可用或超限保留逐文件错误行，数值留空；状态包含原 typed error code。取消、撤权、进度或结果发布失败立即终止调用。

## 有界读取与结果

一次选择 1～1024 个本地普通文件，每文件至多 32 MiB，按至多 64 KiB 流式读取。已知超限文件不打开，未知大小仍受读取预算约束。多字节 UTF-8、单词及 CRLF 可以跨读取边界，内存不随文件长度增长。

结果每批至多 128 行／96 KiB 单元格原文，考虑 JSON 转义后仍在 1 MiB frame 内；批次 offset 连续。单元格最多 16 KiB，异常过长的显示名和错误文本按 UTF-8 边界缩短，并用 `…` 标记。进度单位为当前文件已读取字节，文件名和非 ASCII 结果按 UTF-8 保留。

本机测试覆盖空／末行、中文与多字节边界、Unicode 空白、LF／CRLF、无效 UTF-8、32 MiB 边界、typed 错误、取消、连续分批及最坏 JSON 转义预算。真实 helper、安装和原生 UI 由宿主集成验收消费此组件。
