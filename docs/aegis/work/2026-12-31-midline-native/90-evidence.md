# 中线专项：设备、双架构与升级 - Evidence

[试用入口与结果](../../../evidence/2026-12-31-midline.md#双架构试用包复验)包含实际构建、验证范围和实机缺口。本机报告位于 `target/midline-native.Be9NMP/`。目录名中的 `intel` 和 `x86` 均指 Apple Silicon 上的 Rosetta，不是独立 Intel 主机。

## 系统卷与断连

- Artifact key: volumes
- Type: verification
- Source: target/midline-native.Be9NMP/intel2-storage-image/report.json
- Summary: 两种架构都通过 APFS 映像 6 组、WebDAV 5 组、目录重连 3 组、权限 5 组及预览 4 组。同名换盘拒绝旧确认，弹出后清掉失效列表、选区与预览。
- Verifier: 2aa1c15、63df78c、0006852；对照 arm64 的 cv2-storage-image 与 Rosetta 的 intel2-storage-image；见 docs/evidence/2026-12-31-midline.md。

## 双架构试用

- Artifact key: universal
- Type: verification
- Source: target/midline-native.Be9NMP/verify-trial-2.log
- Summary: 本地 build 3 双架构试用 ZIP，113,120,113 字节。应用和 Finder 服务验签；生产宿主 22 次预链接。arm64 与 Rosetta 交替开关 4 次，新配置保持原版，旧配置和插件、工作集、历史、收藏保留。
- Verifier: 23f2761；scripts/build-app.sh、unzip -tq、lipo -archs、codesign --verify --deep --strict；对照 NSRunningApplication、SQLite 和插件文件。

## 更新演练

- Artifact key: update
- Type: verification
- Source: target/midline-native.Be9NMP/spu-final.log
- Summary: 独立 Sparkle 容器内嵌本地 2 → 3，首次中断保留旧版，重试安装、跨进程重启、复查无更新。独立公开源驱动测试取消；应用内任务保护 9 组通过。
- Verifier: 对照 spu-online.log、spu-final.log、intel-active-tasks/report.json；不将脚本升级或容器测试等同公开应用内端到端更新。

## 自动化与画面

- Artifact key: regression
- Type: test
- Source: docs/evidence/2026-12-31-midline.md
- Summary: GPUI 462、macOS 58、插件 UI 脚本 19 项。Rosetta 17 份报告 124 组含皮肤冷启、顶栏和中文预编辑。专项生产改动命中 166/170 行。
- Verifier: 23f2761、67c16e1、0006852、a08dc42；复核各报告的完成项与隐藏窗口标记，核对 cov/changed-coverage.json、组合包和隔离配置中的 6 份热改稿。

统计取 `intel-*/report.json` 的多窗格、目录工具、本地规则和重启、拼音、任务、远程历史、目录重连、权限及预览 10 份；取 `intel2-*/report.json` 的映像与顶栏 2 份、`x86-immutable/` 的皮肤与冷启 4 份和 `x86-collection/plugin-discovery.json`。另一个可信组合包和 arm64 复验未重复累加。实绘图在 `试用画面/`。
