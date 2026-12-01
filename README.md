# Aether Explorer GPUI

原生 Rust 文件工作台，采用 GPUI Kit 与 Material Design 3。它在独立 Git 仓库中开发，使用自己的应用身份和数据，不覆盖上层的 Tauri 版本。

当前已交付本地预览 **0.1.0 build 8**，整体迁移验收仍在进行。已交付能力、验证边界和剩余事项统一见[当前状态](docs/STATUS.md)；设计、迁移规格、决策与证据的阅读顺序见[文档入口](docs/README.md)。

## 开发分支

本仓库本地和远端均只保留`gpui`，GitHub默认分支也是`gpui`；开发、修复与验收统一在此继续。本地`gpui`跟踪`origin/gpui`。此前`main`、`feat/view-zoom`、`feat/tab-window-drag`和`feat/quick-transfer`的提交已全部纳入，旧分支已清理；历史报告中的分支名保留采样时含义。整合范围见[当前状态](docs/STATUS.md#统一开发分支)。

## 运行

需要 macOS、Apple Command Line Tools 和项目锁定的 Rust 工具链。首次运行会下载 Cargo.lock 中的依赖。

```sh
./scripts/run.sh
./scripts/run.sh --open /path/to/folder
```

`rust-toolchain.toml` 固定 Rust 1.99.1。Kit 0.11.0、Material 0.3.0 与其 Fast 0.1.19 后端使用同一依赖图；不要另外加入 `gpui = "0.2"`。

列表、网格、分栏支持独立缩放：在文件区按 `+` / `-`（也支持 `Command` 组合），或将指针放在文件区按 `Command` + 滚轮。每档 10%，列表和分栏范围 70%–200%、网格 50%–200%；三个比例分别保存，重启后恢复。设置 → 外观 → 文件视图缩放也可调整，点击百分比恢复到 100%。

标签栏支持拖动重排、拖出成为独立窗口、拖入另一窗口的标签栏。抓住标签所在整格（包括卡片上下留白）只移动这一页，源窗口保留其余标签；抓住顶部品牌或添加按钮后的空白抓手，落在另一窗口的标签栏时，才将整个窗口的标签按顺序并入。在文件区、侧栏或标签栏外的标题区松手则保留窗口的新位置，按 Escape 取消。单标签窗口拖出时复用原窗口。目录历史、搜索、选区、分栏和滚动位置随标签移动，文件传输任务继续由应用共享。

右键标签或打开右上角“标签与窗口”菜单，也可移动标签或合并窗口。`Command+Option+Shift+N` 将当前标签移到新窗口，`Command+Option+T` 打开该菜单。`Command+T` 始终新建标签，`Command+N` 遵循“多窗口模式”设置。未完成的对话框、路径编辑或设置保存会阻止标签转移。

## 构建独立应用

```sh
./scripts/check.sh
./scripts/build-app.sh
# 同时重建应用并生成安装镜像：
./scripts/make-dmg.sh
```

输出为 `dist/Aether Explorer GPUI.app` 和 `dist/Aether Explorer GPUI.dmg`。默认脚本使用本机架构和 ad-hoc 签名，适合本机开发验收。正式发行通过 `AETHER_SIGNING_IDENTITY` 提供自己的 Developer ID，并完成公证与目标系统验收；构建脚本不会读取或上传旧应用的签名凭据。

运行、检查和打包脚本每次先清理上一轮 `target`；检查结束或应用包签名验证后再次清理编译缓存，只保留 `dist` 中的最新应用。开发配置关闭增量缓存。`run.sh` 构建开发应用包后启动包内程序；重建时完整替换旧 bundle 并删除旧 DMG，生成 DMG 时总是重新构建源码。需要安装镜像时只运行 `make-dmg.sh` 即可。

显示名称：`Aether Explorer GPUI`。Bundle ID：`com.aether.explorer.gpui`。

## 数据与测试隔离

- 数据：`~/Library/Application Support/com.aether.explorer.gpui/aether.sqlite3`
- 缓存：`~/Library/Caches/com.aether.explorer.gpui/`
- 日志：`~/Library/Logs/Aether Explorer GPUI/`
- 密钥：macOS Keychain 中的新服务 `com.aether.explorer.gpui`，不保存在设置 JSON。

设置 `AETHER_GPUI_DATA_DIR=/path/to/temporary/profile` 可使用独立测试数据。旧应用配置只通过显式选择文件导入；导入不会改源文件，旧历史不可自动执行撤销，旧密钥需要在新应用重新填写。

复制/移动遵循明确的冲突策略。跨磁盘移动会复制并保留源，界面报告实际结果；删除进入废纸篓。取消保留已提交的成功项，未提交临时产物由其任务清理。

## 更新渠道

应用接入 Sparkle 标准更新器。新产品没有默认的公共更新源。正式构建同时配置：

```sh
export AETHER_GPUI_FEED_URL='https://your-release-host.example/appcast.xml'
export AETHER_GPUI_SPARKLE_PUBLIC_KEY='your-base64-Ed25519-public-key'
export AETHER_BUILD_NUMBER='2'
./scripts/build-app.sh
```

以上地址和公钥是格式示例，必须替换为自己实际管理的发布目标。未配置时界面如实显示更新渠道未配置。Sparkle 更新签名与 Apple 应用签名是不同凭据；官方工具在 `vendor/Sparkle/bin/`。不会复用旧 Tauri 更新地址。

## 界面与开发验证

Material 字体及菜单补丁的范围、上游版本和回归说明见 `vendor/gpui-kit-material/AETHER_PATCH.md`。全部第三方许可见 `THIRD_PARTY_NOTICES.md`。

```sh
cargo test --workspace --locked
python3 scripts/check-docs.py
cargo build -p aether-gpui --features visual-test
AETHER_GPUI_DATA_DIR=/tmp/aether-gpui-test-profile \
  target/debug/aether-gpui --open /path/to/synthetic-fixtures \
  --capture /tmp/aether-gpui-list.png
```

`--capture` 由真实 GPUI 窗口渲染当前场景，不是静态网页截图。可追加 `--capture-mode grid|columns` 或 `--capture-page settings|history|storage`。该测试功能仅在 `visual-test` feature 中启用；系统 Finder、权限、输入法和安装包行为另需实际集成验收。

本项目定位仍为 Finder 增强工作台，不接管默认文件管理器，也不增加云同步、订阅或插件市场。
