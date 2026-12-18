# AI 模型格式适配插件

将 Claude、OpenAI 和 Ollama 的模型列表、请求 JSON 和完成响应解析放在独立 Wasm 中。安装 `ai-codec.aether-plugin`，审阅 `ai.requests.adapt` 并启用后，应用的模型刷新、文件计划生成和设置建议都会使用该组件。

组件收到模型、已审阅的提示词或成功 HTTP 响应。应用负责 endpoint、认证、HTTP、取消与计划验证；组件没有密钥、网络或文件句柄。同时只启用一个 codec；停用、撤权或换包会终止旧会话。启用后失败直接报错，不转用宿主解析。

## 使用 SDK 构建

```sh
cargo component build --release --locked
mkdir -p package
cp aether-plugin.json README.md LICENSE package/
cp target/wasm32-wasip1/release/aether_plugin_ai_codec.wasm package/plugin.wasm
aether-plugin pack package --output ai-codec.aether-plugin
aether-plugin validate ai-codec.aether-plugin
```

SDK feature 为 `ai-codec`，接口是 `v05::Guest` 和 `export_ai_codec!`。API 0.5 的完整数据格式、分块限制和生命周期见 SDK 的 `docs/plugins/ai-codecs.md`。

`cargo test --locked` 验证三个 provider 的请求、响应和模型列表。该插件不发起 API 调用，不产生模型费用。
