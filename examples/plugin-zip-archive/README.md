# ZIP 压缩插件

该独立工程使用公共 SDK 的 API 0.2 archive world；ZIP／Deflate／ZIP64 编码实际由 guest 中的 `zip` 库完成。它不链接 Core、Runtime、GPUI 或平台 crate，不获得文件系统路径。

安装后明确授权 `archive-input.read` 和 `archive-output.write`，再选择“用于 ZIP 压缩”。文件动作中的压缩和 AI 计划随后通过同一提供方执行。停用当前提供方后压缩不可用，需明确选择另一个；其他文件操作继续使用 Core。

Core 提供本次确认输入的顺序条目与读取流，并接收唯一暂存输出的 append-only 字节。guest 每项读取 EOF 后 finish，再请求下一项；目录和链接文本也必须 finish。取消、源变化或撤权错误直接传播；Core 验证完整性、同步和提交，不由插件写最终路径。

```sh
cargo test --locked
cargo component build --release --locked
```

组件默认位于 `target/wasm32-wasip1/release/aether_plugin_zip_archive.wasm`。构建工具可通过 `CARGO_TARGET_DIR` 复用同一 guest 缓存；打包时将该组件命名为 `plugin.wasm`，连同 `aether-plugin.json` 经公开 CLI `validate → pack → inspect` 生成 `.aether-plugin`。

编码器保留 UTF-8 名称、普通文件内容、目录和链接文本，不跟随链接。权限、预算、输入身份、重复成员、暂存验证和最终提交由宿主执行合同限制。第三方可从本工程新建独立项目，改变包 ID／贡献 ID、算法或压缩方式，经相同安装和用户选择流程提供替代实现。
