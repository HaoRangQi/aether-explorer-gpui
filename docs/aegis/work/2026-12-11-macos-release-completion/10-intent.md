# 正式发行剩余项意图

## TaskIntentDraft

- Requested outcome：继续完成非拼音剩余优化；当前续作对象为原第 36／37 项。
- Goal：交付可执行、可测试的签名候选公证与 Sparkle 归档／feed 链路，并据真实环境完成能执行的步骤。
- Success evidence：工具正反例通过、真实 ad-hoc 预检被拒绝、现有用户 App 保持运行；正式成功只接受真实 Apple／Sparkle 和目标机证据。
- Stop condition：仓库可做部分完成；身份／公证凭据／独立更新源不足时明确该对象的继续条件，不将整项记为完成。
- Non-goals：拼音、Windows 原生执行、用户数据／权限修改、公开上传、创建或导出生产密钥。真实工具回归只用私有临时目录内的一次性测试密钥，不访问用户 Keychain。

## BaselineReadSetHint

- `docs/release.md`
- `docs/migration/06-platform-and-release.md` 第 3、9 节
- `scripts/build-app.sh`、`scripts/make-dmg.sh`
- `crates/aether-platform-macos/src/updater.rs`
- `packaging/macos/Info.plist`、固定 Sparkle 2.9.6 工具帮助

## ImpactStatementDraft

- Scope：发布编排脚本及其 CI／测试／说明；不改产品运行时。
- Compatibility：本机无 feed 时仍可 ad-hoc 构建；新正式入口要求有效身份与真实 HTTPS 配置。
- Owner：root；构建／更新安装 owner 保持。
- TDD Route：strict。ArchitectureReviewRequired：yes。
