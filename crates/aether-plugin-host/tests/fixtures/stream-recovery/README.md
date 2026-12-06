# 处理输出拒绝后继续发布的公共 SDK 夹具

组件只依赖公开 SDK，声明 `capabilities: []`。四个命令分别尝试超出行数、cell、frame 或进度参数限制，处理 API 返回的拒绝后，改用两个合法批次输出 129 行。最后一行显示具体恢复的场景。它验证插件开发者能够修正尚未发出的无效数据，不随应用分发。

从仓库根目录构建和打包：

```sh
cargo component build --manifest-path crates/aether-plugin-host/tests/fixtures/stream-recovery/Cargo.toml --release --locked
bundle=$(mktemp -d /tmp/aether-recovery-bundle.XXXXXX)
cp crates/aether-plugin-host/tests/fixtures/stream-recovery/aether-plugin.json "$bundle/"
cp crates/aether-plugin-host/tests/fixtures/stream-recovery/target/wasm32-wasip1/release/aether_stream_recovery.wasm "$bundle/plugin.wasm"
target/debug/aether-plugin pack "$bundle" --output "$bundle.aether-plugin"
AETHER_RECOVERY_PLUGIN_PACKAGE="$bundle.aether-plugin" \
  cargo test -p aether-plugin-host --test recovery --locked -- --include-ignored
```

仓库外复验时，复制本目录及 `sdk/aether-plugin-sdk/{Cargo.toml,src,wit}`，保持相对目录或调整 SDK 的 `path`，并使用仓库固定的 Rust toolchain。无需宿主内部 crate。应用测试使用独立 profile 和真实 helper／broker：

```sh
AETHER_RECOVERY_PLUGIN_PACKAGE="$bundle.aether-plugin" \
  AETHER_GPUI_DATA_DIR="$(mktemp -d /tmp/aether-recovery-profile.XXXXXX)" \
  AETHER_UI_SCENARIO=plugin-recovery \
  AETHER_UI_POLISH_CAPTURE_DIR=/tmp/aether-recovery-captures \
  target/debug/aether-gpui --ui-smoke /tmp/aether-recovery-result.json
```

应用需以 `aether-gpui/ui-profiler` 构建；场景通过真实原生表格的键盘导航抵达第 129 行，最后停用、卸载并核对选中文件不变。picker 输入由测试夹具提供，外部 AX、系统合成观察和真实系统文件选择器仍属于独立系统验收。

真正的传输 I/O、取消或撤权错误会使请求结束；该组件只验证发送前的参数／预算拒绝，不能用于重试损坏的连接。
