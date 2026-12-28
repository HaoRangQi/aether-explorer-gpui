# ZIP 目录预览

选中一个 ZIP 文件，打开“插件工作台”，执行“预览 ZIP 目录”或匹配的“ZIP 目录表”，即可查看归档条目，无需解压。插件只申请 `selected-files.read`，读取通过公开 `SelectedFileReader` 和当前选区 token，不访问任意文件路径，不写入文件。

## 结果与边界

从 0.1.2 起，在支持只读目录的宿主中点“浏览目录”，即可在新标签页中逐层查看。也可先在表格中搜索、选中一行，再点“在目录中显示”。文件夹大小是其中各项声明大小之和。目录只是当次结果的快照，查看时不再读取 ZIP。更换了压缩包，需要重新运行命令。

宿主按 [aether-directory.json](assets/aether-directory.json) 中的列 ID 建立目录，补齐未单独列出的父目录。重复文件分别保留，链接只显示、不跟随。如果名称含有上级路径、绝对路径或目录与文件同名等歧义，仍可查看完整表格，不生成有歧义的目录。旧版宿主继续显示表格。

表格列依次为“条目名称”“类型”“压缩前大小（字节）”“压缩后大小（字节）”“压缩方式”。名称按 ZIP 中央目录顺序保留，文件、目录与符号链接分别标记。同名条目会全部列出，行 ID 使用稳定的 `entry-{index}`；`../../文件.txt` 等名称只作为文字展示，不解释为文件系统路径。

解析使用 `zip = 9.8.2` 且 `default-features = false`。公开 `unstable::read::ZipIterable` 按需读取中央目录 metadata，保留普通索引会合并的重复名称，并在解析条目前检查声明条目数。此接口可能随库的补丁版本变化，因此依赖严格固定为 `=9.8.2`。插件不创建解压 reader、不读取条目内容、不校验内容 CRC；显示的压缩前大小来自中央目录声明。即使条目声称可解压为数 GiB，也只展示其数值，不为解压数据分配内存。加密归档可展示未加密的中央目录；无法解析的目录返回错误。

一次只接受一个扩展名为 `.zip` 的所选文件，扩展名不区分大小写。归档本身至多 32 MiB，条目至多 10000 个。读取分为 64 KiB host chunk；未知文件大小最多额外探测 1 字节，超限立即返回 typed `ResourceLimit`。有效输入在内存中形成有界 buffer，以便 ZIP 从文件末尾定位中央目录。

条目名称至多 16384 个 UTF-8 字节，总单元格文本至多 8 MiB。每批至多 128 行、96 KiB 单元格原文，按 JSON 最坏 6 倍转义预留 IPC 空间。无效 ZIP 返回错误，文件变化和取消保留 typed `FileChanged` / `Cancelled`；失败后不发布完整标记。空 ZIP 发布带列名的完整空表。它还受宿主执行时间、fuel、内存与累计结果预算限制。

## 独立构建与打包

本目录有独立 Cargo workspace、lockfile、清单、测试和 MIT 许可证，仅依赖公开 SDK 与 `zip`。需要 Rust 1.99.1、`wasm32-wasip1` target 与 `cargo-component` 0.21.1：

```sh
cargo test --locked
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo component build --release --locked
```

组件输出为 `target/wasm32-wasip1/release/aether_plugin_archive_preview.wasm`。按[示例打包说明](../README.md)将其作为包根目录 `plugin.wasm`，与 `aether-plugin.json`、整个 `assets/`、本文件和 `LICENSE` 一同打包为 `archive-preview.aether-plugin`。安装后允许读取所选文件并启用。

算法测试直接构造 ZIP 字节，覆盖中文条目、目录、符号链接、路径穿越文字、重复名称、无效中央目录、空归档、10000 条目连续分批、条目/名称/文本/输入预算、typed 取消和文件变化。压缩炸弹边界样例使用仅 3 字节的无效 Deflate 内容、声明压缩前大小 `4294967295`；目录预览仍得到该声明大小与 `Deflated`，证明不会尝试解压。
