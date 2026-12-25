# 构建、发布、更新与回退

这份流程是当前仓库的可复现发布入口。它区分本机开发包、签名候选和正式更新，不把 ad-hoc 构建当作权限或公证证据。

发布入口现在有两条明确分支：

- **社区发行**：`scripts/build-community.sh` + `scripts/release-community.py`，ad-hoc 签名、Sparkle Ed25519、SHA-256、GitHub Releases，不申请 Developer ID、不做 Apple 公证。
- **正式发行**：现有 `scripts/release-macos.py`，要求 Developer ID Application、hardened runtime、notarytool 和 Gatekeeper 验收。社区版不能替代正式发行证据。

## 版本和构建

1. 在新电脑安装固定 Rust toolchain（见 `rust-toolchain.toml`）、Xcode Command Line Tools、Python 3 和 Sparkle 工具。
2. 拉取目标分支并检查锁文件：

   ```sh
   git clone --branch plugins https://github.com/HaoRangQi/aether-explorer-gpui.git
   cd aether-explorer-gpui
   cargo metadata --format-version 1 --locked --no-deps >/dev/null
   cargo fmt --all -- --check
   python3 scripts/check-docs.py
   ```

3. `[workspace.package].version` 是用户可见版本号；`AETHER_BUILD_NUMBER` 必须是单调递增的正整数。版本号不因换电脑而改变，build number 也不能复用已经发布的值。
4. 本机体验使用 `./scripts/build-app.sh --debug`。发布候选使用 `AETHER_BUILD_NUMBER=N ./scripts/build-app.sh`。在独立 checkout 构建候选，避免替换正在运行的 `dist` App；不要在签名后修改 `.app` 内容。

## 签名和公证

正式包必须使用稳定的 Developer ID Application identity 和 hardened runtime。签名身份由钥匙串／CI secret 提供，不写入仓库：

```sh
export AETHER_BUILD_NUMBER=58
export AETHER_SIGNING_IDENTITY='Developer ID Application: Example (TEAMID)'
export AETHER_GPUI_FEED_URL='https://updates.example.com/aether/appcast.xml'
export AETHER_GPUI_SPARKLE_PUBLIC_KEY='base64-ed25519-public-key'
./scripts/build-app.sh
codesign --verify --deep --strict 'dist/Aether Explorer GPUI.app'
```

如果没有真实签名身份，只能交付本机 ad-hoc 预览，不能声称通过 Gatekeeper、公证或权限连续性验收。Apple TCC/FDA 授权取决于 bundle ID、Team ID、签名 requirement、安装路径和系统状态；更新时保持这些身份和 `/Applications` 路径，仍应由用户在候选包上实际复核。

### 检查候选身份，再生成公证归档

[`release-macos.py`](../scripts/release-macos.py) 消费现有构建入口生成的签名候选，不修改源 App。先做只读检查：

```sh
python3 scripts/release-macos.py check \
  --app 'dist/Aether Explorer GPUI.app'
```

已有正式安装版时，加 `--previous-app '/Applications/Aether Explorer GPUI.app'`。检查会比较 bundle ID、Team ID、designated requirement 和 Sparkle 公钥，并要求 build 递增；这些是授权连续性的前提，实际 TCC/FDA 结果仍需在原安装路径验证。首次正式发布可以省略旧版；ad-hoc 旧版无法充当身份连续性证据。

发行环境还需准备 notarytool 已保存的 Keychain profile，以及本产品独立的 Sparkle Keychain account。私钥只由官方工具在钥匙串中使用，不导出、不传入命令参数；`vendor/Sparkle/bin/generate_keys --account ACCOUNT -p` 只读取既有公钥。将其与 `AETHER_GPUI_SPARKLE_PUBLIC_KEY` 对齐后构建候选。

配置真实地址及既有 account／profile 名称后执行：

```sh
python3 scripts/release-macos.py package \
  --app 'dist/Aether Explorer GPUI.app' \
  --output "dist/release-build${AETHER_BUILD_NUMBER}" \
  --notary-profile "${AETHER_NOTARY_PROFILE:?}" \
  --sparkle-account "${AETHER_SPARKLE_ACCOUNT:?}" \
  --download-url-prefix "${AETHER_GPUI_RELEASE_BASE_URL:?}"
```

该命令依次执行：验证候选与公钥 → 在独占临时目录复制 App → 提交 Apple 公证并等待 Accepted → 装订和验证票据 → 检查签名与 Gatekeeper → 生成最终 ZIP → 官方 Sparkle 生成 appcast → 对照最终 ZIP 校验版本／最低系统／URL／长度，并验签归档和 feed。只有全部通过才交付输出目录；已有输出不会被覆盖。Apple 或签名步骤失败时清理本次临时产物，源 App 保持原样。公证等待最多 30 分钟；超时后 Apple 可能仍在处理，可通过该 profile 的 notarytool history／info 查询。

输出包括装订后的 App、版本化 ZIP、`appcast.xml` 和 `release.json`。receipt 记录真实公证 request ID 与工具结果，同时把 TCC 连续性和 N→N+1 标为 pending。脚本只准备本地候选，不上传 feed 或替换已安装应用。

## 社区发行（ad-hoc）

社区发行面向 GitHub 下载和技术用户，不使用 Developer ID，也不提交 Apple 公证。它仍要求：

- 所有嵌套组件通过逐层 `codesign --verify --deep --strict`；
- App 同时携带固定的 `SUFeedURL` 和 `SUPublicEDKey`；
- 更新 ZIP 和 `appcast.xml` 使用 Sparkle Ed25519 签名；
- ZIP、DMG 和稳定别名分别提供 SHA-256；
- 首次打开若被 macOS 拦截，用户在核对摘要和来源后手动允许。

在已提交的干净源码上生成候选。下面的 build 5 是后续候选的示例；当前预览使用的 build 4 不得复用：

```sh
./scripts/build-community.sh --build 5 --universal --output dist/community-build5
python3 scripts/release-community.py package \
  --app 'dist/community-build5/Aether Explorer GPUI.app' \
  --output dist/community-release-build5
codesign --verify --deep --strict \
  'dist/community-build5/Aether Explorer GPUI.app'
```

`build-community.sh` 会强制 ad-hoc 签名，并从 `packaging/macos/community-release.json` 读取 feed、公钥和下载地址。`release-community.py` 会生成版本化 ZIP/DMG、稳定别名、两份 SHA-256、签名 appcast 和 `release.json`；它不会调用 `notarytool`、`stapler` 或 `spctl`，因此不能把输出称为 Gatekeeper 通过或正式发行包。

私有 Sparkle 密钥只保存在 Keychain（account 为 `com.aether.explorer.gpui`）。公钥公开；不要把私钥、导出的 `.p12`、Apple ID 密码或证书提交到仓库。更换发布机器前要安全迁移并核对同一密钥，否则已安装的客户端无法验证新的更新包。

当前唯一社区预览为 `0.0.1-draft / build 4`，发布在 [v0.0.1-draft](https://github.com/HaoRangQi/aether-explorer-gpui/releases/tag/v0.0.1-draft)。之后每次发布递增 build；`appcast.xml` 的 enclosure 必须指向不可变的版本化 ZIP，不能指向 `latest`。GitHub Release 手工上传版本化 ZIP/DMG、稳定别名、两份 `.sha256` 和 `appcast.xml`，Windows x64 便携包与对应 `.sha256` 同页发布。

## Sparkle 更新

Sparkle feed、Ed25519 公钥和最终归档是三件独立的东西。`package` 使用固定的 Sparkle 2.9.6 官方工具和本产品 Keychain account，从装订后最终 ZIP 生成签名 appcast；同时核对该 account 的公钥与候选内 `SUPublicEDKey` 一致。正式入口拒绝示例域名、带凭据地址和旧 `latest.json` 端点。

先上传不可变的版本归档，再上传匹配的候选 feed；客户端下载、校验并安装后才推广正式 feed。配置更新源时，构建入口显式设置 `SUAutomaticallyUpdate=false`、`SUEnableAutomaticChecks=false`、`SURequireSignedFeed=true` 和 `SUVerifyUpdateBeforeExtraction=true`。自动检查是首次安装默认值，运行时不覆盖用户选择；安装仍由用户确认，传输任务运行时由既有退出协调器决定等待或取消。

候选发布至少验证：旧版本启动、下载 N+1、应用重启、数据库／Keychain 可读、文件操作继续可用、取消下载和网络中断不破坏当前版本。相同 build 不应重复安装。

发布回归在具备 OpenSSL 和 Xcode Command Line Tools 的 macOS 上自动执行真实 Sparkle 工具检查：临时编译自有最小 App，用一次性私有测试密钥生成 ZIP／签名 appcast，调用生产校验器，再验证篡改 feed、篡改归档和错误密钥被拒绝。测试不访问用户 Keychain；测试密钥、App、归档及其独占 generator cache 会清理。单独运行：

```sh
python3 -B -m unittest discover -s scripts -p 'test_release_macos.py' -k real_archives -v
```

2026-12-13 的最新本机预览包为 ad-hoc build62，沿默认 profile 启动的 PID **31398** 使用真实 profile；[build62 交付记录](evidence/plugin-platform/build62-delivery.json)包含包校验、全 workspace 测试、Clippy、主题 runner 与真实设置页读回。build62 是本机验证包，不是正式发行候选。正式发行仍缺 Developer ID Application 证书及私钥、本项目 notarytool 已保存 profile、Sparkle account／匹配公钥，以及真实 HTTPS feed 和下载地址；产品公证、公开候选源、N→N+1 升级及授权连续性仍未完成。

<spec-entry category="arch" keywords="release,notarization,sparkle,identity,artifacts" date="2026-12-11" source="scripts/release-macos.py；scripts/build-app.sh；scripts/test_release_macos.py；docs/migration/06-platform-and-release.md:155">
公证与 feed 编排由 release-macos.py 消费现有签名候选；build-app.sh 继续负责构建／代码签名，Sparkle 继续负责客户端下载和安装。选择官方工具及单一最终 ZIP，避免手填签名或加入第二安装器。输出 receipt 绑定候选身份和最终归档，并保留真实升级／TCC 验收状态；单元夹具不构成正式发行证据。
</spec-entry>

## 备份与回退

每次正式切换前保留：签名 `.app`、ZIP/DMG、源码 `git bundle`、profile SQLite 与 `settings-wallpapers/`、`manifest.json` 和校验清单。回退时先退出应用，恢复上一份应用包和 profile 备份，再从 bundle 读回对应提交；不要删除当前用户文件或手工编辑数据库。

## Windows 边界

**Windows x64 仍为预览版，部分功能存在兼容性问题或尚未完善。** 应用内预览、安全弹出设备及手动更新的说明见 [Windows 开发与验证](windows.md)。

Windows 发布包由 `windows.yml` 在 Windows runner 原生构建，当前首个社区预览为 `v0.0.1-draft` 的 x64 便携 ZIP，与 macOS 包同页发布；`scripts/build-windows.ps1` 使用 `x86_64-pc-windows-msvc`、锁文件和独立 `dist/windows`，不会清理 macOS `target` 或 `dist`。已对归档、x64、主程序 GUI 子系统、应用图标资源、插件宿主和插件目录做静态核对，但尚未在独立 Windows 桌面完成 GUI、Direct3D、系统权限、文件操作或标题栏实机验收；预览包没有安装器、代码签名或自动更新。
