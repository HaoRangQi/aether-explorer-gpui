# 选区报告

选中文件，打开“插件工作台”并执行“生成选区报告”，即可查看文件清单与总计。插件只使用公开选区快照中的 `display_name` 和 `size`；清单 `capabilities` 为空，不读取文件内容，不需要文件读取授权。

## 结果与限制

表格列依次为“名称”“扩展名”“已知大小（字节）”“文件数”“大小未知数”。每个文件占一行，末尾“合计”行显示文件总数、已知字节总数和大小未知的文件数；汇总使用 `u128`，多文件总计超过 `u64` 时仍保留精确数值。未知大小显示“未知”，不会作为零字节文件计算。文件数列在每个文件行显示 `1`，大小未知数列为 `0` 或 `1`，便于宿主排序和复制。

扩展名取最后一个点之后的非空部分，并统一小写。`报告.数据.CSV` 显示 `csv`，`README`、`.gitignore` 与 `trailing.` 的扩展名为空，`.config.json` 显示 `json`。名称保留原始 Unicode 文本，不用名称访问文件系统。

一次要求选择 `1..=1024` 个文件。每个单元格至多 16384 个 UTF-8 字节，总单元格文本至多 8 MiB；不截断名称。每批至多 128 行、96 KiB 单元格原文，按 JSON 最坏 6 倍转义预留空间，符合 1 MiB IPC frame 上限。超限返回 typed `ResourceLimit`，空选区返回错误；发布失败或取消立即传播。只有最后一个批次标记完整。

## 独立构建与打包

依赖仅为公开 `aether-plugin-sdk`，本目录有独立 Cargo workspace 和 lockfile。需要 Rust 1.99.1、`wasm32-wasip1` target 与 `cargo-component` 0.21.1：

```sh
cargo test --locked
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo component build --release --locked
```

组件输出为 `target/wasm32-wasip1/release/aether_plugin_selection_report.wasm`。按[示例打包说明](../README.md)将其作为包根目录 `plugin.wasm`，与 `aether-plugin.json`、本文件和 `LICENSE` 一同打包为 `selection-report.aether-plugin`。安装后直接启用即可。

测试使用包含中文、多点名称、隐藏文件、无扩展名、零字节与未知大小的快照，验证真实汇总、超过 `u64` 的总计、1024 文件连续分批、控制字符的输出预算、超限和 typed cancellation。示例快照 `报告.数据.CSV: 12`、`.gitignore: 未知`、`README: 0`、`.config.json: 7`、`trailing.: 未知` 的最终总计为 5 个文件、19 个已知字节、2 个未知大小。
