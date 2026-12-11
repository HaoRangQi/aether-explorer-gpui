# 补齐 macOS 公证与 Sparkle 发布入口

- Goal：完成第 36／37 项中当前仓库可实施的发布工具，真实发行继续绑定实际身份和环境。
- Architecture：现有 `build-app.sh` 负责构建和签名；新入口只消费该签名 App，调用 Apple／Sparkle 官方工具，不新增安装器、下载器或凭据存储。
- Tech Stack：Python 标准库、codesign、ditto、notarytool、stapler、spctl、固定 Sparkle 2.9.6。
- Baseline/Authority Refs：[发布流程](../../release.md)、[既有平台方案](../../migration/06-platform-and-release.md)、[原 49 项](../work/2026-12-10-build50-non-pinyin-optimization/80-item-acceptance.md)。用户已要求继续完成非拼音剩余项，本计划沿用原发布合同，直接在当前会话执行。
- Compatibility Boundary：不修改／重启在用 build 55，不写用户 profile、TCC 或 Keychain secret，不生成或导出生产密钥，不推进拼音，不运行 Windows App，不上传公共 feed。隔离回归的一次性测试密钥只在私有临时目录生成并销毁。原本机 ad-hoc 构建入口继续可用。
- Verification：`python3 -B -m unittest discover -s scripts -p 'test_release_macos.py' -v`；全部 Python 脚本回归；`bash -n scripts/build-app.sh`；真实 build 55 的只读预检必须拒绝作为正式发行包。

## 当前证据与执行边界

2026-12-11，`security find-identity -v -p codesigning` 返回 0 个有效身份；签名、feed、公钥与公证 profile 环境变量未配置。固定 Sparkle 工具的 `--help` 已确认：公钥只读使用 `generate_keys --account NAME -p`，签名和验签由官方工具通过同一 Keychain account 完成。身份和远端未就绪只阻塞真实公证／上传／N→N+1，不能阻塞可测试的仓库工具。

## 原子任务

1. **RED**：新增 `scripts/test_release_macos.py`，用真实临时 App／归档文件和隔离外部工具夹具验证入口。覆盖：ad-hoc 拒绝、配置与公钥不匹配拒绝、旧版本身份及 build 检查、公证失败不产出、最终 ZIP 生成顺序、feed 元数据及签名校验、已有输出不覆盖。
2. **GREEN**：新增 `scripts/release-macos.py`。只读 `check` 校验候选；`package` 在独占临时目录复制候选，提交公证、装订验证、Gatekeeper 检查、生成最终 ZIP、官方 appcast、归档及 feed 验签，再交付独立目录。receipt 明确 N→N+1 和 TCC 仍需实机证据。
3. **配置消费者**：`scripts/build-app.sh` 对已配置 feed 显式关闭自动安装、开启提取前验签与签名 feed，保留未配置的 ad-hoc 路径。macOS CI 纳入该工具的夹具回归。
4. **文档与验收**：更新 `docs/release.md`、STATUS 和原清单的第 36／37 项，区分已完成工具和未完成正式实测；保存实际身份／预检结果，不将合成夹具记作公证成功。

## 复杂度、修复与退役

- Owner：发布编排归独立脚本，构建仍归现有脚本，安装仍归 Sparkle。目标源码均不足 800 行，不向 UI／平台运行时增添发布职责。
- Repair Track：原流程只有手工说明，没有可执行的公证及最终归档消费链；新入口让同一候选和同一最终 ZIP 贯穿官方工具。
- Retirement Track：文档中手工生成 feed 的模糊步骤由精确命令替代；原 ad-hoc 和已签名 App 构建合同保留。
- Risks：没有 Developer ID、公证凭据和真实 feed 时不能实发；本轮不以夹具、目标编译或包签名代替 TCC／真实升级证据。

## 追加真实工具验证（已执行）

用自有最小临时 App 和一次性密钥实际调用固定 Sparkle 2.9.6 的 generate_appcast／sign_update，交由原生产 verify_feed 消费；真实签名正例及篡改归档／feed／错误密钥反例通过。未发现生产格式缺陷，不修改产品代码。回归合入原 macOS CI 已执行的 test_release_macos.py；需要 macOS、OpenSSL 和 Xcode Command Line Tools，其他环境明确跳过。产品公证／升级依赖不变。
