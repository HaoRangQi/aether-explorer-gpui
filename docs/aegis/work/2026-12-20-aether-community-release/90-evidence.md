# Aether 社区版 0.0.1 发行验收

> 本页记录 12 月 20 日的本地候选。后续[隔离升级](../../../evidence/2026-12-25-community-and-draft.md)与[双平台公开预览](../../../releases/0.0.1-draft.md)分别有独立证据，以下旧候选不作为当前发布步骤。

## 结论

社区 ad-hoc 发行链路已完成到本机可下载候选。它不申请 Developer ID，不提交 Apple 公证，也不声称 Gatekeeper 直接放行。

- 版本/构建：`0.0.1 / build 1`（arm64）与 `0.0.1 / build 2`（universal）。
- 发行提交：`58d4628`（版本）、`3533296`（社区发行链路）、`de98291`（universal 构建）、`8612a27`（签名检查与回执修复）。
- 产物目录：`dist/community-release-0.0.1/`、`dist/community-release-0.0.2/`。

## 构建与签名

- `scripts/build-community.sh --build 1 --output dist/community-0.0.1`：通过。
- `AETHER_UNIVERSAL=1 scripts/build-community.sh --build 2 --output dist/community-0.0.2-universal`：通过。
- `codesign --verify --deep --strict`：两个 App 均通过。
- 两个 App 的 `Signature=adhoc`；`SUFeedURL` 为 GitHub latest appcast；`SUPublicEDKey` 与 Keychain account 一致。
- universal 主程序、`aether-plugin-host`、Finder Service helper 均显示 `x86_64 arm64`。

## 社区资产

| 资产 | 字节 | SHA-256 |
| --- | ---: | --- |
| `Aether-Explorer-GPUI-0.0.1-build1.zip` | 51,690,451 | `62cadbd155e85d9f362a01ddd37cc637704bb3d2ae4b4433a1f81d2a5c0f1b52` |
| `Aether-Explorer-GPUI-0.0.1-build1.dmg` | 58,310,705 | `d6d7bb60a1c3f5c5ebd1430bef7af9e91ceb72bf3302bca792154b993ebda6d1` |
| `Aether-Explorer-GPUI-0.0.1-build2.zip` | 104,073,798 | `f2a6bac131a7c3531e96d7d52d909f18e27fd46fabf69aa518affb9ca93507f1` |
| `Aether-Explorer-GPUI-0.0.1-build2.dmg` | 116,182,092 | `ae32637f15476f395d94e4146ea2e9dbc1e7f44741cfe5f5abbf669d22408076` |

每个版本化 ZIP/DMG 和稳定别名都有对应 `.sha256`；四份摘要均通过 `shasum -a 256 -c`。

## Appcast 与安装

- appcast 版本 `0.0.1`、build `1`/`2`、minimum `12.0`。
- enclosure 使用不可变的 `releases/download/v0.0.1/...-buildN.zip`，不是 `latest` 二进制地址。
- Ed25519 archive signature 和 appcast trailer 均由 Sparkle 工具验证。
- DMG 只读挂载后，内部 App 的版本、feed、公钥和 ad-hoc 签名均通过。
- `scripts/install-community.sh` 用实际 build1 ZIP 安装通过；用 build2 ZIP 升级后，build=2、旧 App 备份数量为 1，签名再次通过。
- 隔离 `AETHER_GPUI_DATA_DIR` 启动 build1 App 4 秒内保持运行，随后终止测试实例；未触碰真实 profile。

## 未完成边界

- Sparkle 的完整 UI `N → N+1` 需要先发布 GitHub feed；当前 appcast 已签名，但尚未上传为公开 Release。
- 社区包未做 Developer ID 签名和 Apple 公证，Gatekeeper 检查标记为 `not-applicable`。
- Intel 实机启动和更新尚未执行；universal 包的架构存在性已由 `lipo` 证明，不能把 Rosetta 检查冒充 Intel 原生 GUI 验收。
