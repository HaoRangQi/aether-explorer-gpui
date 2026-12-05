# 多文件 SHA-256 校验

独立 experimental SDK 0.1 示例。算法使用 `sha2`，读取只调用公开 `SelectedFileReader`；无需主程序内部 hash 函数。

```sh
cargo test --locked
cargo component build --release --locked
```

组件输出为 `target/wasm32-wasip1/release/aether_plugin_checksum.wasm`。按[示例打包说明](../README.md)将其作为根目录 `plugin.wasm`，与本目录 `aether-plugin.json` 打包；输出文件名可用 `checksum.aether-plugin`。安装与授权后，选中文件，从“插件工作台”执行“计算 SHA-256”。

每个文件按 64 KiB 读取，真实计算 SHA-256；结果列依次是 `File`、`SHA-256`、`Status`。空文件使用标准空内容摘要。读取失败保留该文件的错误行并继续其他文件；取消立即终止本次调用，不计算剩余文件。文件读取中变化的结果不能标为 `OK`。

一次至多 10000 个文件，结果每批至多 128 行且控制在 96 KiB 原文预算内。接口仍受宿主执行时间、fuel、内存与累计表格预算限制，因此极大文件或选择超量时可能失败。每文件进度单位为已读取字节；未知大小不报告确定百分比。

测试覆盖实际 SHA-256、逐文件失败继续、整体取消及 129 文件的连续分片。修改算法时保留逐文件状态、取消传播和有界输出；不要通过新增 filesystem/shell 调用绕开授权。
