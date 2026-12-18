# 用插件适配 AI 模型格式

在「设置 → 插件」安装 `ai-codec.aether-plugin`，审阅 AI 数据访问权限并启用。模型列表刷新、文件计划生成和设置建议立即使用同一个适配组件；模型地址、认证和计划确认仍沿用现有设置。

同时只能启用一个 AI codec。改用另一包时先在审阅中停用当前包。停用、撤回授权或更新会终止旧会话；已启用组件失败时直接报错。未启用组件的已有配置继续使用原格式适配。

## API 0.5 的输入输出

<spec-entry category="arch" keywords="ai,codec,Wasm,permissions,ipc" date="2026-12-15" source="sdk/aether-plugin-sdk/wit-v05/plugin.wit；crates/aether-core/src/ai/provider.rs；crates/aether-plugin-host/tests/ai_codec.rs">

使用 SDK feature `ai-codec`，实现 `v05::Guest`，调用 `export_ai_codec!`。清单 v2 使用 `apiVersion: "0.5.0"`、`contributes.aiCodec: {"id":"completion"}`，权限必须恰为 `["ai.requests.adapt"]`。不能混合其他类型的贡献。独立示例为 `examples/plugin-ai-codec`。

WIT 导出 `activate()`、`transform(provider, operation, input: list<u8>) -> result<list<u8>, string>` 和 `deactivate()`。`provider` 为 `claude`、`openai` 或 `ollama`。

| operation | input | 成功输出 |
| --- | --- | --- |
| `request` | UTF-8 JSON，恰有字符串字段 `model`、`system`、`user` | 发送给模型的 JSON object |
| `response` | 模型成功 HTTP 响应的 JSON | 完成文本的 UTF-8 字节 |
| `models` | 成功模型列表响应的 JSON | JSON 字符串数组；宿主检查至多 10,000 项并排序去重 |

宿主先绑定用户选择和设置范围，然后打开并固定一个组件会话；请求与响应处理不重新选择插件。文件操作与设置更改仍须通过原有计划验证和显式确认，组件不能提交它们。

组件可以读取此次模型、已审阅的提示词和成功响应。宿主不提供 endpoint、secret ID、密钥、HTTP 头、环境变量、网络、文件或窗口句柄。HTTP 状态、同源重定向、认证、取消和成功响应的 4 MiB 上限仍由宿主控制。

输入、输出各最多 4 MiB，包括边界值。IPC 使用至多 64 KiB 的有序块，累计 offset 必须连续、request ID 必须相同；原 1 MiB 单帧上限不变。空输出使用单个完成帧。越界、错序、错实例、错误类型或组件返回错误使当前会话失效。组件启动最多 30 秒；一次转换从上传到完整输出最多 2 秒，取消或撤销可中断管道阻塞。沿用独立 helper 的 Wasm 内存和 fuel 限额。

</spec-entry>

## 独立构建和验证

在 SDK 解压目录执行：

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo component build --release --locked --manifest-path examples/plugin-ai-codec/Cargo.toml
mkdir -p local-codec
cp examples/plugin-ai-codec/aether-plugin.json local-codec/
cp target/wasm32-wasip1/release/aether_plugin_ai_codec.wasm local-codec/plugin.wasm
bin/aether-plugin pack local-codec --output ai-codec.aether-plugin
bin/aether-plugin validate ai-codec.aether-plugin
```

仓库的 `aether-plugin-host/tests/ai_codec.rs` 验证真实 Wasm、三个 provider、4 MiB 分块、更新、撤权、独占和 mock HTTP 消费；Core 的 `tests/ai_codec.rs` 检查请求/响应共用会话、凭据只出现在 HTTP 和失败不回退。测试不使用真实密钥或收费 API。
