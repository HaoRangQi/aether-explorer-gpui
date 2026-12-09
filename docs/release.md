# 构建、发布、更新与回退

这份流程是当前仓库的可复现发布入口。它区分本机开发包、签名候选和正式更新，不把 ad-hoc 构建当作权限或公证证据。

## 版本和构建

1. 在新电脑安装固定 Rust toolchain（见 `rust-toolchain.toml`）、Xcode Command Line Tools、Python 3 和 Sparkle 工具。
2. 拉取目标分支并检查锁文件：

   ```sh
   git clone --branch plugins https://github.com/HaoRangQi/aether-explorer-gpui.git
   cd aether-explorer-gpui/Windows
   cargo metadata --format-version 1 --locked --no-deps >/dev/null
   cargo fmt --all -- --check
   python3 scripts/check-docs.py
   ```

3. `[workspace.package].version` 是用户可见版本号；`AETHER_BUILD_NUMBER` 必须是单调递增的正整数。版本号不因换电脑而改变，build number 也不能复用已经发布的值。
4. 本机体验使用 `./scripts/build-app.sh --debug`。发布候选使用 `AETHER_BUILD_NUMBER=N ./scripts/build-app.sh`，不要在签名后修改 `.app` 内容。

## 签名和公证

正式包必须使用稳定的 Developer ID Application identity 和 hardened runtime。签名身份由钥匙串／CI secret 提供，不写入仓库：

```sh
export AETHER_BUILD_NUMBER=48
export AETHER_SIGNING_IDENTITY='Developer ID Application: Example (TEAMID)'
export AETHER_GPUI_FEED_URL='https://updates.example.com/aether/appcast.xml'
export AETHER_GPUI_SPARKLE_PUBLIC_KEY='base64-ed25519-public-key'
./scripts/build-app.sh
codesign --verify --deep --strict 'dist/Aether Explorer GPUI.app'
spctl --assess --type execute 'dist/Aether Explorer GPUI.app'
```

如果没有真实签名身份，只能交付本机 ad-hoc 预览，不能声称通过 Gatekeeper、公证或权限连续性验收。Apple TCC/FDA 授权取决于 bundle ID、Team ID、签名 requirement、安装路径和系统状态；更新时保持这些身份和 `/Applications` 路径，仍应由用户在候选包上实际复核。

## Sparkle 更新

Sparkle feed、Ed25519 公钥和最终归档是三件独立的东西。先上传不可变的版本归档，再用同一签名归档生成 appcast；客户端下载、校验并安装后才切换正式 feed。`SUAutomaticallyUpdate` 保持关闭，由用户确认安装；传输任务运行时由退出协调器决定等待或取消。

候选发布至少验证：旧版本启动、下载 N+1、应用重启、数据库／Keychain 可读、文件操作继续可用、取消下载和网络中断不破坏当前版本。相同 build 不应重复安装。

## 备份与回退

每次正式切换前保留：签名 `.app`、ZIP/DMG、源码 `git bundle`、profile SQLite 与 `settings-wallpapers/`、`manifest.json` 和校验清单。回退时先退出应用，恢复上一份应用包和 profile 备份，再从 bundle 读回对应提交；不要删除当前用户文件或手工编辑数据库。

## Windows 边界

Windows 只在 CI 和源码合同层验证：`scripts/build-windows.ps1` 使用 `x86_64-pc-windows-msvc`、锁文件和独立 `dist/windows`，不会清理 macOS `target` 或 `dist`。本轮不把 Windows 原生 GUI、Direct3D、系统权限或标题栏行为伪装成已验收；需要在真实 Windows 候选机执行应用与辅助功能验收。
