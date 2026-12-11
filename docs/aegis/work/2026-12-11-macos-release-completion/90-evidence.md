# 发布工具验收与正式环境缺口

- [检查记录](../../../evidence/release/tooling-20261211.json)：Python 回归 52 项中 43 通过、9 项 Windows 原生执行按环境跳过；发布专项 15 项全部通过。stdlib trace 对新发布脚本的可执行行覆盖为 157／190，82.6%。
- RED：新增入口不存在、配置生产者没有签名 feed／提取前验签／自动安装策略，最初 13 项全部失败。实现后 GREEN；再补工具失败保护和认证输出不回显，最终专项 15 项及全套 Python 回归通过。
- 真实 `check --app 'dist/Aether Explorer GPUI.app'` exit 1，原因是 build 55 为 ad-hoc，缺 timestamped Developer ID／hardened runtime；这是正式入口的预期拒绝，不是用户 App 运行失败。
- `security find-identity -v -p codesigning` 实测有效身份 0；未提供本项目签名／公证 profile／更新 account 和真实 feed 配置。没有枚举或导出 Keychain secret。
- `bash -n`、CLI help、diff whitespace 通过；固定 Sparkle 2.9.6 官方帮助与 framework 策略键已核对。文档链接／证据 manifest／索引在精确暂存后检查。
- 用户 build 55／PID 70703 保持；target 132 MiB、dist 186 MiB，未生成新产品包或 Cargo 缓存。

## 结论与继续条件

发布工具已实现且具备正反例证据。真实公证、Gatekeeper 发行通过、公共 feed、N→N+1 和 TCC/FDA 连续性仍未取得，原第 36／37 项保持开放。发行 owner 提供 Developer ID、notarytool Keychain profile、本产品 Sparkle account／公钥和实际候选源后，沿[发布流程](../../../release.md)执行现有入口；不需要再设计第二套发布路径。拼音继续暂停。

## 架构与退役

- Architecture Alignment：aligned。构建归 build-app.sh，签名候选后的编排归 release-macos.py，安装归现有 Sparkle；依据原发布和平台方案，无第二安装器、凭据存储或运行时 fallback。
- ADR Backfill：skip，采用发布指南中的轻量 spec-entry。这里执行既有官方工具方案，操作可逆，没有新产品架构选择；指南、STATUS 和第 36／37 项已同步当前事实，原架构基线不变。
- Repair Track：补齐缺失的可执行公证／最终归档／feed 消费链与错误边界。
- Retirement Track：替换手工拼接 feed／归档的模糊步骤；保留原 ad-hoc 构建及用户已安装包合同。
- Complexity Delta：新入口 215 行；无维护源码超过 800 行，最长函数为发布编排且少于 80 行；新增标准库编排，不增加依赖或产品状态分支。
- Confidence：B，工具行为与真实拒绝有直接证据；正式发行依赖未满足。
