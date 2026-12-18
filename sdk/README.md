# Aether 插件 SDK

`aether-plugin-sdk` 0.1.0 是 experimental Rust/WIT Component SDK，独立显式声明依赖版本，不继承应用 workspace 的依赖版本。源码包包含 `Cargo.toml`、`src/` 与 `wit/`；外部开发者可以复制该目录并以 `version = "=0.1.0", path = "..."` 依赖。当前不声称已发布到 crates.io。

- [开发快速开始](../docs/plugins/README.md)
- [API 0.1 参考](../docs/plugins/code-plugins.md)
- [API 0.3 表面几何与 API 0.4 行为代理](../docs/plugins/surface-and-behavior.md) 使用 `surface` 或 `behavior` feature，接口分别位于 `wit-v03` 和 `wit-v04`。
- [独立插件与构建、打包示例](../examples/README.md)

SDK 提供 `Guest`、typed host 调用、`SelectedFileReader`、错误类型和 `export_plugin!`。公共 WIT 是 SDK 的一部分，开发者不需要复制或修改应用的私有绑定。
