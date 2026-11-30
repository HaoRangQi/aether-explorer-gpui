# 上游与项目证据索引

读取时间：2026-11-25至26。GitHub main会变化；实施优先使用以下固定release/commit。这里收录的是API、发布信息、源码与作者自评，不代表本项目已完成构建或运行验收。

## 1. 推荐组合

| 项目 | 锁定候选 | 原始依据 |
|---|---|---|
| GPUI Kit（原gpui-component） | 0.11.0；`e97fe438129c5e4ccab504f2e6fafd9a4e396bba` | [release](https://github.com/longbridge/gpui-kit/releases/tag/v0.11.0)、[Cargo workspace](https://github.com/longbridge/gpui-kit/blob/e97fe438129c5e4ccab504f2e6fafd9a4e396bba/Cargo.toml)、[registry](https://crates.io/crates/gpui-kit/0.11.0) |
| gpui-kit-material | 0.3.0；`dd1318612317b589edb45ceb56b0cd17fb9b5389` | [release](https://github.com/mizorewww/gpui-kit-material/releases/tag/material-v0.3.0)、[发布crate README](https://docs.rs/crate/gpui-kit-material/0.3.0/source/README.md)、[manifest](https://docs.rs/crate/gpui-kit-material/0.3.0/source/Cargo.toml) |
| GPUI Fast | 0.1.19；`fd15f82cd04839f1fd5e00111dd0cd9c9fe6468a` | [固定源码](https://github.com/longbridge/gpui-fast/tree/fd15f82cd04839f1fd5e00111dd0cd9c9fe6468a)、[发布crate](https://docs.rs/crate/gpui-fast/0.1.19) |
| Material Color | 发布Material依赖gpui-kit-material-color0.1.1 | [Material manifest](https://docs.rs/crate/gpui-kit-material/0.3.0/source/Cargo.toml)、[color crate](https://crates.io/crates/gpui-kit-material-color/0.1.1) |

Material默认启用`full,serde,embedded-symbols,gpui-fast`，Fast精确依赖0.1.19。禁用其默认feature可以走Kit的pre路径，但这不是本手册首选；不能混合两种backend后以crate同名推断类型兼容。

## 2. Material能力与限制

- [组件功能清单](https://github.com/mizorewww/gpui-kit-material/blob/dd1318612317b589edb45ceb56b0cd17fb9b5389/crates/material/README.md)：真实控件、初始化、feature与许可。
- [主题桥源码](https://github.com/mizorewww/gpui-kit-material/blob/dd1318612317b589edb45ceb56b0cd17fb9b5389/crates/material/src/theme.rs)：`init_component_theme`、`advance_component_theme`、投射角色与font路径。
- [覆盖报告](https://github.com/mizorewww/gpui-kit-material/blob/dd1318612317b589edb45ceb56b0cd17fb9b5389/docs/COVERAGE.md)：FeedLayout不虚拟化、AT与性能未完整验证、RTL/typography等限制。报告最后的“尚不能发布”与0.3.0实际发布矛盾，按registry纠正，不继承该句。
- [架构说明](https://github.com/mizorewww/gpui-kit-material/blob/dd1318612317b589edb45ceb56b0cd17fb9b5389/docs/ARCHITECTURE.md)：Kit行为与Material视觉分工。
- [Kit DataTable/表格文档](https://github.com/longbridge/gpui-kit/blob/e97fe438129c5e4ccab504f2e6fafd9a4e396bba/website/component/table.md)、[虚拟列表](https://github.com/longbridge/gpui-kit/blob/e97fe438129c5e4ccab504f2e6fafd9a4e396bba/website/component/virtual-list.md)、[主题](https://github.com/longbridge/gpui-kit/blob/e97fe438129c5e4ccab504f2e6fafd9a4e396bba/website/component/theme.md)：实施时核对相同release的实际模块导出，不混用静态Table与DataTable。
- [Google Material Color Utilities](https://github.com/material-foundation/material-color-utilities)：HCT/动态色机制的原始参考。使用库内已提供的方案；独立Rust移植库不是自动从桌面壁纸获得颜色的系统API。

组件gallery已作为视觉参考查看。其截图不是新项目已实现证据，也不能证明输入、a11y和内存行为。

## 3. GPUI与平台

Fast0.1.19的拖放、剪贴板、NativeView、AccessKit、最低系统配置、Apple和Sparkle来源详见[平台证据](platform-evidence.md)。该文件按发布crate而非随时变化的main核对。

历史比较：Zed [f126950f9d3b62666f97437ae5d4ccac2272c4db](https://github.com/zed-industries/zed/tree/f126950f9d3b62666f97437ae5d4ccac2272c4db)对应此前查看的gpui-pre0.3.14。它的Rust工具链/平台拆包/minOS配置不能自动覆盖Fast。crates.io名为gpui的0.2.2也不能替换这里的组合。

[Tauri架构](https://v2.tauri.app/concept/architecture/)和[WebView版本说明](https://v2.tauri.app/reference/webview-versions/)确认macOS通过WKWebView使用系统WebKit。原项目性能/内存推导不能按Electron打包Chromium进行。

## 4. 项目资料优先顺序

1. 当前源码、测试与应用配置中的真实控制流。
2. 本手册明确采纳的新项目设计及用户要求（独立新项目、旧项目保留、Material库优先）。
3. README、codex、baseline和规格的适用部分。
4. 旧PERF_PLAN/TODO/FEATURES是历史线索，遇到当前源码反证应纠正。
5. 原安全审计先经过复审（旧项目路径：`../../../../security-audit/05-REVIEW.md`），不直接照搬所有原始严重性或修复。

数字来源：源码清单由旧src与src-tauri/src逐文件计数；78命令由generate_handler注册表提取；功能清单由README/FEATURES/TODO/BUG与当前入口交叉整理。它们是静态盘点，不是性能测量或完整系统验收。

`registry-snapshot.json`单独保留普通Rust依赖的registry候选版本、repository和时间；实际采用版本由领域任务验证后记录到新Cargo.lock和依赖说明，不能仅因“最新”就认定兼容或安全。
