<spec-entry category="quality" keywords="AI,settings,native,schema4,verification" date="2026-12-04" source="docs/evidence/ui-feedback.md;crates/aether-core/tests/ai_settings.rs">

# 设置、AI 与首页验收

产品树为 `aether-explorer-gpui` 的 `design/ui-demo-review-20261202`，本轮基线 `12665e5`。原 Orca/provider 只作历史参考，工作区现有 staged／unstaged 经接续记录确认为本任务范围。最终源码和开发包包含新增三项及此前首页、最近使用、终端、配置和 README 续作。

## 已验证的行为

原生报告及截图统一归档到 [ui-feedback.md](../../../evidence/ui-feedback.md) 最后章节，共 52 项：Home 9、Open With 11、跨窗口移动 6、快捷键与重启 6、脚本与重启 5、复制标签 1、AI 与重启 6、设置控件 7、显式提供商 1。每份报告均 `passed=true`、`error=null`，沿用相同生产路径的有效旧报告，无关场景没有重复运行。

核心 AI 7 项、相关迁移与文件边界 39 项、GPUI 110 项、平台 24 项通过。AI 核心覆盖非法字段、预览不保存、日志写入故障回滚、幂等确认、revision 与字段冲突、无关后续偏好保持、图片持久引用及 v3 一致性备份与凭据引用脱敏。原生本地 HTTP fixture 走真实请求与解析链，测试资源、配置和文件均在独立 profile。

脚本最终命令文件由 zsh 实际执行，输出 `first\nfile\n`，未勾选、空白和取消均不执行。重启保留行顺序和启停。AI 备份实际写成 JSON 并读回旧值；断开图片服务后仍可撤回和在另一个进程恢复壁纸。两窗口检查提交同步、未保存草稿阻止和过期审阅拒绝。

## 命令与构建

使用 Rust 1.99.1、`--locked --offline`，唯一外部 `gpui-build` target，`CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2`，未运行会清理缓存／覆盖包的项目脚本。

```sh
cargo +1.99.1 test -p aether-core --test ai_settings --locked --offline
cargo +1.99.1 test -p aether-gpui --lib --features visual-test --locked --offline
cargo +1.99.1 test -p aether-platform-macos --lib --locked --offline
cargo +1.99.1 clippy --workspace --all-targets --locked --offline --features visual-test -- -D warnings
cargo +1.99.1 fmt --all -- --check
cargo +1.99.1 build -p aether-gpui --locked --offline
python3 scripts/check-docs.py
```

Clippy 最终通过；两处旧平台测试按新 lint 等价改写后，平台 24 项重跑通过。默认 features 构建不含 `visual-test`。格式检查经过补齐最后两处格式后通过。定向 staged 后，`python3 scripts/check-docs.py` 检查文档链接、证据清单和索引通过；Aegis bundle／check 验证工作记录结构通过，`git diff --cached --check` 通过，退出状态均为 0。

## 原生失败与修正

- 复制标签 RED 缺菜单 ID 6；实现后原生取消、复制、独立导航通过。
- 快捷键录制需 action 前拦截；原 raw key listener 会先执行关闭动作，已替换并保留窗口隔离。文本复制测试改用 GPUI 真实文本剪贴板，帮助键先恢复 FilePane 焦点。
- 空白脚本 placeholder 与 label 重叠，移除重复占位文字，浅深截图复验。
- 壁纸 fixture 的 accepted socket 继承非阻塞模式导致大 PNG 响应中断，修复测试 server，生产下载限制保留。
- 四字段计划在窄窗将图片压到 0px，改用外层对话框统一滚动和不可缩图像；真实向下滚动后图像至少 80px 且位于确认按钮上方。
- 空收藏页的 AI 按钮继承文件范围限制，原生 RED 精确复现；入口允许无文件打开，文件／设置生成各自验证范围后，最终 5 项 AI 场景通过。

## 开发包与恢复

[build 15 记录](../../../evidence/ui-settings-build15.json)保存默认 features、ad-hoc deep strict 签名、原生进程／窗口、schema 3→4 迁移与 v3 备份完整性。最终 PID 40884／窗口 136657 已实看，启动日志为空。原 profile revision 74 和 Otty 等所有原偏好 payload 保持。build 14 与首次 build 15 均保留；旧版恢复使用 v3 备份的独立 profile，正常安装包未替换。

## 架构与复杂度

架构对齐：Settings 保持唯一来源；计划验证和事务归 core，GPUI 只承担审阅、资源准备和广播，平台继续负责系统能力。schema 4 的备份／恢复、日志范围与资源保留已转成 implemented ADR，根设计、双语 README 与 STATUS 同步。

复杂度增量：新生产模块最大 422 行（稳定命令目录）；`app.rs` 1306→1290，`settings.rs` 852→861，仅增加模块校验接线；`home.rs` 降到 800 以下。测试调度 `runner.rs` 794→808，只新增场景接线。较长 AI renderer、原子事务块各有单一职责，资源下载、持久化和广播分属独立函数／模块。建议后续新增场景时拆注册入口，新增字段继续扩展 typed patch，不集中到 app owner。

替代闭环：删除旧 Help 弹窗、app 硬编码 keymap、catalogs 脚本渲染分支；保留旧 schema 作为迁移与独立恢复入口。手动保存保留 CAS，AI 事务是受限新调用，不以全局重构为前置条件。

## 范围与信心

证据覆盖本机 macOS 原生候选与本地 fixture。未测覆盖率百分比、真实外部 AI 服务、系统跨窗口 NSDraggingSession、硬件鼠标路径、公证和正式分发；既有性能验收与 Downloads 授权跟进保持独立。

设置记录不自动清理；崩溃前未提交 PNG 可能遗留。完整离线备份需数据库和 `settings-wallpapers/`，单份 JSON 不含图片。信心 B：主要行为、持久化和界面直接验证，外部服务与正式发布仍遵循各自验收。

## EvidenceBundleDraft

- Artifact key: settings-final-validation
- Type: regression-and-native
- Source: docs/evidence/ui-feedback.md
- Summary: 52 项原生检查、核心与迁移测试、GPUI 和平台测试、Clippy、格式及默认构建通过；build 15 沿原 profile 签名启动并实看，schema 4 与迁移备份已验证。文档入库与 Aegis 结构检查通过。
- Verifier: root；原生 JSON 报告、实际截图、命令退出状态及 build 15 启动记录

</spec-entry>
