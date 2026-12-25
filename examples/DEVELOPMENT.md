# SDK 与独立预览插件开发记录

> 这是 API 0.1 的历史独立开发记录。新工程请复制[完整 SDK](../sdk/README.md)和[所需示例](README.md)，不要按下文旧目录清单裁剪接口或沿用临时路径。

2026-12-06，`plugins` 分支，起点 `0a954ae`。本记录覆盖 SDK、guest、文档和独立开发包；原生 GPUI/设备验收由宿主实现路径另行记录。

## 可重复的独立输入

外部工程为 `/tmp/aether-plugin-preview-cleanroom.Y8n27R`，仅复制 `sdk/aether-plugin-sdk/{Cargo.toml,src,wit}` 与 `examples/plugin-data-preview` 的源码、测试、清单、工具链、lockfile 和 README，未复制 `target` 或宿主源码。

该工程将清单改为 `cleanroom.data-preview` / `0.1.1`，并将 JSON 根对象第二列实际改为 `Cleanroom value`。`cargo tree --depth 1 --locked --offline` 仅列出公共 SDK（位于该临时目录）、`csv` 1.4.0、`serde` 1.0.229 与 `serde_json` 1.0.154。

包为 `/tmp/aether-cleanroom-preview-package.qWGkQD/cleanroom-data-preview.aether-plugin`，110391 字节。`aether-plugin validate` 显示 ID `cleanroom.data-preview`、版本 `0.1.1`、API `0.1.0`；`inspect` 列出 1 个 command、1 个 preview，以及 README/清单/组件三个文件。安装该包后，JSON 对象第二列应为 `Cleanroom value`，可用于检查宿主是否真正消费插件拥有的 schema。

## 从失败回修框架

| 发现 | 证据与回修 |
| --- | --- |
| native guest tests 链接失败 | SDK 原来的导出宏无条件生成 Component exports，macOS linker 报 `_aether:plugin/extension@0.1.0` / `_cabi_post_aether:plugin/extension@0.1.0` 缺失。`sdk/aether-plugin-sdk/src/lib.rs` 的 `export_plugin!` 现仅在 `wasm32` 导出；guest native tests 与真实组件构建均通过。 |
| parser 会丢失 typed I/O 错误 | `SelectedFileReader` 通过 `std::io::Error` 携带原 `PluginError`，`reader_error` downcast 恢复类别；预览入口额外保留 Reader 与 table publish 原错误。SDK 的 cancellation 测试与 preview 的 Reader/publish cancellation 测试均通过。 |
| 10000 行消耗实际运行预算 | 100M fuel 下 debug CSV、release JSON 都触发 Wasm fuel trap。宿主 owner 根据真实组件反例将预算调整到 1B；保留 256 MiB 组件内存与调用监督边界。release CSV/JSON 各 10000 行随后通过，无无限读入或静默截断。 |
| guest ResourceLimit 被宿主降级 | 16 KiB + 1 JSON 字符串在 native tests 中为 `ResourceLimit`，旧 helper 输出 `Failed`。宿主 owner 修正逐 variant 映射，重新构建 helper 后，真实组件分别对大字段和已知 32 MiB + 1 输入输出 `resource_limit`。 |
| 示例多复制一份 WIT | checksum 目录原来携带手抄 WIT，`cargo-component` 产生未引用 bindings；已移除示例 WIT 与生成文件，只使用 SDK Component metadata。移除空 `wit/` 目录后，两种 profile 的组件构建通过。 |

## 本切片的检查

以下命令已执行，正常结果均为 exit 0。前述失败另作诊断证据，不计入通过结果。

- `cargo test -p aether-plugin-sdk --locked`：6 个 Reader 测试、1 个生成宏 doc-test。
- `cargo test --manifest-path examples/plugin-data-preview/Cargo.toml --locked --offline`：10 个 parser 测试；默认跳过需要真实 helper 的 3 个测试，下方命令已单独执行它们。
- `cargo test --manifest-path examples/plugin-checksum/Cargo.toml --locked --offline`：3 个多文件 hash/失败继续/取消/分片测试。
- SDK 与两个独立 guest 的 `cargo clippy --all-targets --locked -- -D warnings`。
- `cargo component build --release --locked`：两个 guest；checksum 另保留 debug 组件供宿主现有集成夹具使用。
- 外部工程的 `cargo test --locked --offline` 与 `cargo component build --release --locked --offline`：从无构建目录开始，应用内部 crate 无参与。
- 外部目录运行 `AETHER_PLUGIN_HOST=<host> AETHER_PREVIEW_COMPONENT=<external release wasm> AETHER_PREVIEW_PLUGIN_ID=cleanroom.data-preview AETHER_PREVIEW_VALUE_TITLE='Cleanroom value' cargo test --locked --offline --test component -- --ignored`：3 项通过，5.71 秒；包含 CSV/JSON 各 10000 行、读取/IPC/frame/offset 限制、超限 code 和修改后的实际列名。
- `cargo test -p aether-plugin-host --test checksum_guest --locked`：原有真实 helper/checksum 集成通过，保留 File/SHA-256 前两列合同。
- CLI 的 `validate → pack → validate → inspect` 全流程；重复输出路径和输出位于打包源目录内均拒绝，未产生源目录输出文件。
- `rustfmt` 只覆盖 SDK/guest 所有权目录；`git diff --check` 和文档 candidate 全量链接检查通过。最终 Git 索引级文档 gate 由集成人在统一暂存后执行。

源码分层保持为 SDK Reader、parser dispatcher、CSV、JSON、table batching 与 guest 入口；没有手写生产文件超过 800 行。没有改 WIT/IPC 语义，没有链接应用内部实现，没有 commit 或 push。真实应用窗口、重载/升级/回退、Windows 原生运行与辅助功能仍由主任务验收，不能从上述组件检查推断。
