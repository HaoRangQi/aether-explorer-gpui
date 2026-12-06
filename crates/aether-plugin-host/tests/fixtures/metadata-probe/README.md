# 无读取权限的真实组件验收夹具

该组件只依赖公开 SDK。`metadata` 返回选区的显示名称和大小；`probe-read` 故意尝试读取内容，用于确认 `capabilities: []` 的真实组件收到 `PermissionDenied`。这是权限回归夹具，不随应用分发。

从仓库根目录构建和打包：

```sh
cargo component build --manifest-path crates/aether-plugin-host/tests/fixtures/metadata-probe/Cargo.toml --release --locked
bundle=$(mktemp -d /tmp/aether-metadata-bundle.XXXXXX)
cp crates/aether-plugin-host/tests/fixtures/metadata-probe/aether-plugin.json "$bundle/"
cp crates/aether-plugin-host/tests/fixtures/metadata-probe/target/wasm32-wasip1/release/aether_metadata_probe.wasm "$bundle/plugin.wasm"
target/debug/aether-plugin pack "$bundle" --output /tmp/aether-selection-metadata.aether-plugin
AETHER_METADATA_PLUGIN_PACKAGE=/tmp/aether-selection-metadata.aether-plugin \
  cargo test -p aether-plugin-host --test platform --locked -- --include-ignored
```

真实应用场景需要 `aether-gpui/ui-profiler` 构建，使用独立 profile：

```sh
AETHER_METADATA_PLUGIN_PACKAGE=/tmp/aether-selection-metadata.aether-plugin \
  AETHER_GPUI_DATA_DIR="$(mktemp -d /tmp/aether-metadata-profile.XXXXXX)" \
  AETHER_UI_SCENARIO=plugin-metadata \
  AETHER_UI_POLISH_CAPTURE_DIR=/tmp/aether-metadata-captures \
  target/debug/aether-gpui --ui-smoke /tmp/aether-metadata-result.json
```

外部开发者复验时，将本目录和 `sdk/aether-plugin-sdk/{Cargo.toml,src,wit}` 复制到仓库之外，将 SDK dependency 的 `path` 改为外部 SDK 目录，再执行相同构建。组件不得引用宿主内部 crate。该应用场景使用真实 helper 和文件 broker；macOS 的 picker 输入由测试夹具提供，不替代原生文件对话框验收。
