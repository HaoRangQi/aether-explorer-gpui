# 构建、发布、更新与回退

当前下载：[1.0.1-beta 双平台发行说明](releases/1.0.1-beta.md)（源码 `a313ed9`）。[交付与验收状态](STATUS.md)区分已发布内容和待验证项。本文的命令用于本地准备和核验，发布、切换 Latest 与推送更新源需要另行确认。

macOS 根据分发方式选择一条路径：

- **社区发行**：`scripts/build-community.sh` + `scripts/release-community.py`，ad-hoc 签名、Sparkle Ed25519、SHA-256、GitHub Releases，不申请 Developer ID、不做 Apple 公证。
- **正式发行**：现有 `scripts/release-macos.py`，要求 Developer ID Application、hardened runtime、notarytool 和 Gatekeeper 验收。社区版不能替代正式发行证据。

## 版本和构建

1. 在新电脑安装固定 Rust toolchain（见 `rust-toolchain.toml`）、Xcode Command Line Tools、Python 3.11+（`tomllib`）。Sparkle 工具位于 `vendor/Sparkle/bin/`。
2. 开发从 `develop` 开始，候选在独立检出中固定到已审阅的提交。安装插件构建工具并检查锁文件：

   ```sh
   git clone --branch develop https://github.com/HaoRangQi/aether-explorer-gpui.git
   cd aether-explorer-gpui
   rustup target add wasm32-wasip1
   cargo install cargo-component --version 0.21.1 --locked
   # 仅 Universal 包需要两个 macOS 目标
   rustup target add aarch64-apple-darwin x86_64-apple-darwin
   cargo metadata --format-version 1 --locked --no-deps >/dev/null
   cargo fmt --all -- --check
   python3 scripts/check-docs.py
   ```

3. `[workspace.package].version` 是用户可见版本号；`AETHER_BUILD_NUMBER` 必须是单调递增的正整数。版本号不因换电脑而改变，build number 也不能复用已经发布的值。
4. 本机体验使用 `./scripts/build-app.sh --debug`。社区版使用下文的 `build-community.sh`，正式版需按签名与公证流程准备候选。在独立 checkout 构建候选，避免替换正在运行的 `dist` App；不要在签名后修改 `.app` 内容。

### macOS 检查排队时

[原生检查](../.github/workflows/ci.yml)在推送和拉取请求时自动运行。`runs-on: macos-latest` 已选择 [GitHub 托管的 Apple Silicon 运行器](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)，由 GitHub 调度，无需手动分配。若作业在分配前取消、没有执行任何步骤，记录为“未运行”。先按[文档检查步骤](README.md)在本地验证，保留作业链接、提交和实际执行结果，不为抢占队列反复推送或重跑。托管构建无法替代 Intel 实机启动或真实更新验收。

## 正式发行：签名和公证

正式包必须使用稳定的 Developer ID Application identity 和 hardened runtime。签名身份由钥匙串／CI secret 提供，不写入仓库：

```sh
export AETHER_BUILD_NUMBER="${NEXT_BUILD:?Set a new build number}"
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
- 版本化 ZIP 和 DMG 各提供一份同名 `.sha256` 文件；
- 首次打开若被 macOS 拦截，用户在核对摘要和来源后手动允许。

先合并发行代码，核对远端分支指向同一提交，再从该提交生成候选。以下用下一版 build 6 举例，已发布的 build 5 不得复用：

```sh
./scripts/build-community.sh --build 6 --universal --output dist/community-build6
python3 scripts/release-community.py package \
  --app 'dist/community-build6/Aether Explorer GPUI.app' \
  --output dist/community-release-build6
codesign --verify --deep --strict \
  'dist/community-build6/Aether Explorer GPUI.app'
```

`build-community.sh` 会强制 ad-hoc 签名，并从 `packaging/macos/community-release.json` 读取 feed、公钥和下载地址。`release-community.py` 会生成版本化 ZIP、DMG、两份 SHA-256 校验文件、签名 appcast 和 `release.json`；它不会调用 `notarytool`、`stapler` 或 `spctl`，因此不能把输出称为 Gatekeeper 通过或正式发行包。

私有 Sparkle 密钥只保存在 Keychain（account 为 `com.aether.explorer.gpui`）。公钥公开；不要把私钥、导出的 `.p12`、Apple ID 密码或证书提交到仓库。更换发布机器前要安全迁移并核对同一密钥，否则已安装的客户端无法验证新的更新包。

当前 [v1.0.1-beta](https://github.com/HaoRangQi/aether-explorer-gpui/releases/tag/v1.0.1-beta) 为 `1.0.1-beta / build 5`。后续双平台发布按以下顺序核对：

1. 先合并发行代码并核对 `develop` 和 `master` 的远端提交，再从同一提交构建两端安装包，固定版本和递增的 build。先验证上一社区包与候选的更新身份；如有上一份 App，给 `release-community.py package` 传入 `--previous-app` 指向它。不要从更新后的开发分支重制旧包。
2. 清点 **7 份公开资产**：macOS DMG、macOS ZIP 和 Windows x64 ZIP 各上传一个版本化文件和一份同名 `.sha256`，另有签名 `appcast.xml`。不上传无版本号的副本。`release.json` 和本地 App 留作回执与复验。Windows 包内容与限制见[平台说明](windows.md)。
3. 客户端通过 `releases/latest/download/appcast.xml` 找到社区更新；enclosure 必须指向对应标签下不可变的版本化 ZIP，不得使用 `latest` 别名。切换 Latest 前核对各资产名称、大小、摘要和签名，保留可回退的旧包与更新源。切换后再核对公开 feed 和下载链接。
4. 同步[发行说明](releases/1.0.1-beta.md)、双语 README、[官网](site-i18n.md)、[交付状态](STATUS.md)和[证据清单](evidence/manifest.json)。发布新版本时新增发行说明，保留旧版本的源码、摘要和验收边界。

官网由 Pages 工作流从 `develop` 的 `site/**` 发布。若推送的头提交带 `[skip ci]`，该次推送不会触发工作流；此时运行 `gh workflow run pages.yml --ref develop`，再核对线上页面和各下载链接。

### GitHub Release 的下载入口

GitHub 公开 Release 使用英文说明 [`releases/1.0.1-beta.en.md`](releases/1.0.1-beta.en.md)；中文说明 [`releases/1.0.1-beta.md`](releases/1.0.1-beta.md)保留给中文文档页。用英文发行说明的首行作为 Release 标题，正文从首段开始，避免标题重复。新版本同时更新两份说明。

下载表每个平台只列一个推荐包：macOS 用 DMG，Windows x64 用便携 ZIP。Mac 备用 ZIP、校验文件和构建信息放进可展开的详情。

在 GitHub Assets 中用英文显示标签（`label`）区分用途，不修改文件名或地址。DMG 标为“macOS 12+ DMG (recommended)”，Windows ZIP 标为“Windows x64 ZIP (preview)”，Mac ZIP 标为“macOS ZIP (manual install)”。校验文件用“macOS DMG checksum (SHA-256)”“macOS ZIP checksum (SHA-256)”“Windows ZIP checksum (SHA-256)”，`appcast.xml` 用“Sparkle update feed”。

[`install-community.sh`](../scripts/install-community.sh) 读取 Latest 的 `appcast.xml`，从唯一的 enclosure 获取与 Sparkle 共用的版本化 Mac ZIP。脚本从同一标签下载 ZIP 和校验文件，验证 SHA-256、bundle ID 与代码签名。切换 Latest 后，用临时目录验证，不覆盖已安装的应用：

```sh
test_dir="$(mktemp -d)" && bash scripts/install-community.sh --dir "$test_dir" --no-open
```

## Sparkle 更新

正式发行的 `release-macos.py package` 使用固定的 Sparkle 2.9.6 官方工具和本产品 Keychain account，从装订后最终 ZIP 生成签名 appcast；同时核对该 account 的公钥与候选内 `SUPublicEDKey` 一致。正式入口拒绝示例域名、带凭据地址和旧 `latest.json` 端点。

先上传不可变的版本归档，再上传匹配的候选 feed；客户端下载、校验并安装后才推广正式 feed。配置更新源时，构建入口显式设置 `SUAutomaticallyUpdate=false`、`SUEnableAutomaticChecks=false`、`SURequireSignedFeed=true` 和 `SUVerifyUpdateBeforeExtraction=true`。自动检查是首次安装默认值，运行时不覆盖用户选择；安装仍由用户确认，传输任务运行时由既有退出协调器决定等待或取消。

候选发布至少验证：旧版本启动、下载 N+1、应用重启、数据库／Keychain 可读、文件操作继续可用、取消下载和网络中断不破坏当前版本。相同 build 不应重复安装。

发布回归在具备 OpenSSL 和 Xcode Command Line Tools 的 macOS 上自动执行真实 Sparkle 工具检查：临时编译自有最小 App，用一次性私有测试密钥生成 ZIP／签名 appcast，调用生产校验器，再验证篡改 feed、篡改归档和错误密钥被拒绝。测试不访问用户 Keychain；测试密钥、App、归档及其独占 generator cache 会清理。单独运行：

```sh
python3 -B -m unittest discover -s scripts -p 'test_release_macos.py' -k real_archives -v
```

[历史 build 62](evidence/plugin-platform/build62-delivery.json) 记录的是本机开发包。[此前的隔离升级](evidence/2026-12-25-community-and-draft.md)覆盖测试包 1 → 2。[12 月 31 日复验](evidence/2026-12-31-midline.md#更新与中断恢复)分三条路径：社区安装脚本在独立副本上完成 4 → 5；独立 Sparkle 驱动从公开源查到已签名的 build 5 并测试取消；使用一次性签名和本地更新源的测试容器完成中断、重试、安装和重启。公开应用内的完整在线升级、正式签名、公证和系统权限连续性仍需另验。

<spec-entry category="arch" keywords="release,notarization,sparkle,identity,artifacts" date="2026-12-11" source="scripts/release-macos.py；scripts/build-app.sh；scripts/test_release_macos.py；docs/migration/06-platform-and-release.md:155">
公证与 feed 编排由 release-macos.py 消费现有签名候选；build-app.sh 继续负责构建／代码签名，Sparkle 继续负责客户端下载和安装。选择官方工具及单一最终 ZIP，避免手填签名或加入第二安装器。输出 receipt 绑定候选身份和最终归档，并保留真实升级／TCC 验收状态；单元夹具不构成正式发行证据。
</spec-entry>

## 备份与回退

每次正式切换前保留：签名 `.app`、ZIP/DMG、源码 `git bundle`、退出应用后备份的完整数据目录（含 SQLite、`plugins/` 和 `settings-wallpapers/`）、打包回执 `release.json`、签名更新源和校验清单。回退时先退出应用，保留现有数据目录，再恢复上一份应用包。按[迁移与恢复约定](aegis/adr/implemented/feature/2026-12-04-ai-software-settings.md)将兼容备份复制到独立目录，用 `AETHER_GPUI_DATA_DIR` 指向该目录启动；不要强行降级或手工编辑现有数据库。需要源码时从 bundle 读回对应提交。

## Windows 边界

**Windows x64 仍为预览版，部分功能存在兼容性问题或尚未完善。** 应用内预览、安全弹出设备及手动更新的说明见 [Windows 开发与验证](windows.md)。

Windows 发布包由 `windows.yml` 在 Windows runner 原生构建，当前版本为 `v1.0.1-beta` 的 x64 便携 ZIP，与 macOS 包同页发布；`scripts/build-windows.ps1` 使用 `x86_64-pc-windows-msvc`、锁文件和独立 `dist/windows`，不会清理 macOS `target` 或 `dist`。已对归档、x64、主程序 GUI 子系统、应用图标资源、插件宿主和插件目录做静态核对，但尚未在独立 Windows 桌面完成 GUI、Direct3D、系统权限、文件操作或标题栏实机验收；预览包没有安装器、代码签名或自动更新。
