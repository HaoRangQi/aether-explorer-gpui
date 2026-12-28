# 文件内容比较

恰好选中两个本地普通文件，从“插件工作台”执行“比较两个文件”。组件逐字节比较二进制内容，输出实际字节数、相同／不同和首个差异位置。读取只使用公共 SDK 的 `SelectedFileReader`，需要 `selected-files.read`。

## 构建与安装

在本目录使用 Rust 1.99.1、`wasm32-wasip1` 和 `cargo-component` 0.21.1：

```sh
cargo test --locked
cargo fmt -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo component build --release --locked
```

组件输出为 `target/wasm32-wasip1/release/aether_plugin_file_compare.wasm`。按照[打包步骤](../README.md)将其复制为包根目录 `plugin.wasm`，与 `aether-plugin.json`、`assets/aether-selection.json` 打成 `file-compare.aether-plugin`。清单 ID 为 `example.file-compare`，命令 ID 为 `compare-files`，handler 为 `compare`。此包不声明单文件 preview。

仓库外仅需本目录与公共 `sdk/aether-plugin-sdk`，调整 Cargo 的相对 SDK `path` 即可。无需宿主内部算法、filesystem 或 shell；本目录使用独立 workspace、lockfile 和 target。

## 结果规则

表格只有一行，列依次是 `First file`、`Second file`、`First bytes`、`Second bytes`、`Result`、`First difference (byte offset)`。顺序来自宿主选区快照。文件名保留 UTF-8；异常超过 16 KiB 的显示名单元格会以 `…` 标记缩短。

`Result` 为 `Identical` 或 `Different`。偏移从 0 开始，指两份内容首个不同字节；若共同前缀相同、长度不同，偏移是较短文件的字节数。内容相同时偏移单元格为空。空文件相同；文件无需为 UTF-8。

例如字节 `[1, 2]` 与 `[1, 9, 3]` 输出大小 `2`／`3`、`Different` 和偏移 `1`；`[0, 255, 0]` 的两份副本输出 `3`／`3`、`Identical` 和空偏移。

## 有界比较

每份文件至多 128 MiB，按至多 64 KiB 块读取，内存不随文件大小增长。已知超限在打开前拒绝，未知大小也受实际读取预算约束。即使已找到差异，仍继续读取两份输入，以报告真实大小并发现迟到的文件变化或读取失败；进度单位为两份文件累计已读取字节。

选择数错误、超限、文件变化、不可用、取消或输出失败均保留 typed error 并结束调用，不发布成功摘要。组件不修改文件，不调用任意路径或外部程序。

测试覆盖空、相同二进制、首尾与 64 KiB 边界差异、长短文件、不等长短读取、128 MiB 限额、typed 失败、进度与发布错误。真实 helper、安装和原生 UI 由宿主集成验收消费此组件。
