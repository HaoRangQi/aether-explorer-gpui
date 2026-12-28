# CSV / JSON 数据预览

这是使用 experimental SDK 0.1 的独立 Component 插件。解析代码位于 `src/parser/`，只使用 `csv`、`serde`、`serde_json` 与公开 SDK；读取通过受控选区 token，不接触应用内部 crate、数据库或任意文件路径。

## 构建和安装

需要 Rust 1.99.1、`wasm32-wasip1` target 和 `cargo-component` 0.21.1：

```sh
rustup target add wasm32-wasip1 --toolchain 1.99.1
cargo install cargo-component --version 0.21.1 --locked
cargo test --locked
cargo component build --release --locked
```

输出 `target/wasm32-wasip1/release/aether_plugin_data_preview.wasm`。按照[打包步骤](../README.md)将其重命名为包根目录 `plugin.wasm`，与 `aether-plugin.json`、`assets/aether-selection.json` 一起打成 `.aether-plugin`。不要把裸 `.wasm` 当作安装包。

在应用“设置 → 插件 → 我的插件 → 安装插件…”选择包，再点击“允许读取所选文件并启用”。选择一个 CSV 或 JSON 本地普通文件，从文件工具栏打开“插件工作台”，执行“预览 CSV / JSON”或匹配的“CSV / JSON 数据表”。表格支持宿主本地筛选、排序、调宽、虚拟滚动和复制；不会自动替换内置 Quick Look。

## 输入规则和限制

- CSV 为 UTF-8、逗号分隔，首行是列名；支持文件起始 UTF-8 BOM（如 Excel 导出）、CRLF、引号内逗号/换行和双引号转义。行列数必须与表头一致，拒绝未闭合或位置错误的引号、无效 UTF-8、空文件。
- JSON 根对象显示为 `Key` / `Value`。对象数组以首个非空对象的字段形成稳定列，缺字段留空，新字段报错；字段名按 JSON parser 的字典序显示。数组的数组要求等列数；标量数组显示为 `Value`。禁止混合行形状、重复对象 key、尾随数据和不合法 JSON。空数组/对象显示带列名的空表。
- 嵌套数组/对象以紧凑 JSON 文本显示。单行 JSON 至多嵌套 32 层、4096 个节点、1 MiB 解析文本预算；每个对象至多 64 个字段，嵌套数组至多 1024 项，表格数组行至多 64 列。
- 输入至多 32 MiB，结果至多 10000 行、64 列；列名至多 128 UTF-8 字节，单元格至多 16384 字节。总 cell 文本至多 8 MiB，单行至多 96 KiB，每批至多 128 行 / 96 KiB 原文。
- 超限或坏数据返回明确错误，已发送的行仅是部分结果，不标记完整。筛选、排序只作用于已加载结果，不会回调 guest 重新读取另一页。当前不支持远端分页或所有大文件的前 10000 行截取。

## 测试真实组件

本机 parser 测试覆盖 quoting/newline、中文、JSON 各形状、空数据、坏数据、字段/行/总量限制、typed cancellation 和 CSV/JSON 各 10000 行连续分片。

分发版 helper 的真实执行可独立测试，不引用内部测试库：

```sh
AETHER_PLUGIN_HOST=/absolute/path/to/aether-plugin-host \
AETHER_PREVIEW_COMPONENT="$PWD/target/wasm32-wasip1/release/aether_plugin_data_preview.wasm" \
cargo test --locked --test component -- --ignored
```

四个测试通过 stdio IPC v2 合成选区内容，运行真实组件，验证 CSV/JSON 各 10000 行、UTF-8 BOM 与带引号的中文表头、64 KiB 读取、128 行分片、字段超限、过大输入的 typed 错误与插件自己定义的列标题。

## 修改再验证

先改清单 `id` 为自己的命名空间，并改包版本。修改 `src/parser/table.rs` 的列名或 `src/parser/json.rs` 的值展示规则，运行测试和 release Component 构建，再用新输出路径打包。重新安装同 ID 执行更新，重新审阅读取授权后运行；停用、回退和卸载使用插件管理界面。
