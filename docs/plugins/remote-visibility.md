# 用插件筛选远程目录

在「设置 → 插件 → 官方提供」安装「远程目录筛选」，审阅 `remote.names.filter` 后启用。重新读取 SFTP、FTP 或 WebDAV 目录时，点文件、`Thumbs.db` 和 `desktop.ini` 将被隐藏。打开“显示隐藏项”会跳过整条链，包括所有第三方筛选器。停用插件再刷新，恢复默认的点文件规则。

## API 0.6 的数据边界

<spec-entry category="arch" keywords="behavior,remote,visibility,Wasm" date="2026-12-15" source="sdk/aether-plugin-sdk/wit-v06/plugin.wit；crates/aether-core/src/remote.rs；crates/aether-plugin-runtime/src/remote_visibility.rs；crates/aether-plugin-host/tests/remote_visibility.rs">

启用 SDK feature `remote-visibility`，实现 `v06::Guest` 并调用 `export_remote_visibility_plugin!`。清单 v2 指定 `apiVersion: "0.6.0"`、唯一权限 `remote.names.filter` 和唯一目标 `remote.visibility.v1`。完整清单在 `examples/plugin-remote-visibility/aether-plugin.json`。API 0.4 的材质行为包没有该权限，不能声明此目标。

插件只得到当前批次的叶名，包括可能被隐藏的名称，以及逐项对应的布尔值。`true` 表示显示。宿主过滤空名、`.` 和 `..`，保留原记录、次序和路径；插件只能选取子集。宿主不提供父路径、服务地址、凭据、文件内容或网络访问。连接测试和空目录不调用组件。

一个目录使用一条固定的行为链。每个组件在该次读取中 `activate` 一次，按原顺序处理多个批次；每批最多 1,024 项、96 KiB UTF-8，不拆分单个名称。首层的 `input` 全为 `true`。与[材质行为](surface-and-behavior.md)共用排序和调用逻辑：

| 模式 | `enter(names, input)` | 返回阶段 |
| --- | --- | --- |
| `around` | 必须返回 `Decision::Forward(mask)` | 逆序调用 `leave(names, input, output)` |
| `proxy` | 可转交，也可 `Finish(mask)` | 仅转交时调用本层 `leave` |
| `replace` | 必须 `Finish(mask)`，每目标只允许一个 | 位于最内层，不调用本层 `leave` |

同类外层按优先级从高到低、同优先级按包 ID 升序进入；`leave` 的 `input` 是该层进入时的原值。没有提前返回和替代时，默认实现会在传入掩码上隐藏点文件。每次输出都必须等长。示例保留上游隐藏位，额外排除两个系统文件名，不匹配 `desktop.ini.bak`。

目录总截止默认 5 秒，含连接、列目录和组件启动。每批整条链最多 250 ms，不能延长总截止。超限、失效、撤权、超时或错误返回会终止本次读取；不提交部分结果，也不切回其他规则。按需打开“显示隐藏项”或停用有问题的插件后刷新。

</spec-entry>

## 从独立 SDK 构建

在 SDK 根目录执行：

```sh
export CARGO_TARGET_DIR="$PWD/target"
cargo component build --locked --release --manifest-path examples/plugin-remote-visibility/Cargo.toml
mkdir -p local-visibility
cp examples/plugin-remote-visibility/aether-plugin.json local-visibility/
cp target/wasm32-wasip1/release/aether_plugin_remote_visibility.wasm local-visibility/plugin.wasm
bin/aether-plugin pack local-visibility --output remote-visibility.aether-plugin
bin/aether-plugin validate remote-visibility.aether-plugin
```

应用仓库中将 `AETHER_REMOTE_VISIBILITY_PACKAGE` 设为成品绝对路径，运行 `cargo test --locked -p aether-plugin-host --test remote_visibility -- --ignored`。本地 WebDAV 夹具提供 1,028 个目录项；示例返回 1,025 项，禁用或撤权后返回 1,027 项。第二批出错时整个调用失败。
