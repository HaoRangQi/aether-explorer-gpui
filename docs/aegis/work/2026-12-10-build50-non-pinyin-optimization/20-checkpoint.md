# build 50 之后的非拼音优化：build 51 - Checkpoint

## yh-2 当前交付状态（2026-12-10）

- 源码与现有检查已对齐：完整 workspace 877／0／25；workspace 和 visual-test／ui-profiler Clippy、fmt 通过；12 场景 61 个 marker 通过。最新 grid-media 7 项、native-menu-actions 5 项均 exit 0，旧失败报告不再作为当前证据。
- 正常 release build 51、ad-hoc 深度签名和 ZIP 校验完成。原 profile 的 PID 70394／窗口 163771 已打开，Settings revision 270；build 50 PID 22458 接手时已不存在，未被终止。
- 历史 target 缓存已移入回收站，当前 target 132 MiB、dist 185 MiB；没有清空回收站或触碰 profile、Finder 服务和暂停 WIP。
- 完整备份已有应用、ZIP、回退包及 SQLite 在线快照；当前下一步为精确源码提交、完整 git bundle、远端推送读回与最终治理门禁。
- 实际外部缺口：screen_locked 阻塞真实 Dock／正常 profile 目录浏览；原 Image #6／#7 缺少可定位控件；Windows SDK 与正式发行身份尚不具备。逐项状态见 `80-item-acceptance.md`。
- 拼音增强继续硬暂停，独立 WIP 不纳入本次提交。

## 以下为 yh-1 历史检查点

- Task ID: 2026-12-10-build50-non-pinyin-optimization
- Current todo: 统一剩余非拼音代码WIP，纠正settings Dock menu integration并运行UI drag/reorder scenario。
- Active slice: 设置导航、排序与native menu集成；随后release清理及全量检查。
- Blocked on: macOS screen_locked需要实际尝试隔离GPUI UI runner确认能否验收；Developer ID身份当前未确认。
- Next step: 检查生成记录与UI场景历史失败点；运行release定向构建以找出集成错误。

## Checkpoint Update

- Current todo: 重接并修复设置子项导航/拖动排序隔离场景，完成native菜单开关集成。
- Active slice: release profile已为空；当前修改限于非拼音路线。执行GPUI visual-test构建、设置/排序场景，必要时修场景边界，再跑全workspace test/clippy/fmt。
- Completed todos:
- 审核旧release产物并清理整个5.8GiB release profile；通过cargo clean移除8629个文件和旧fingerprint，dist中build49运行包及原profile未触碰。
- Evidence refs:
- cargo clean --release: Removed 8629 files, 5.8GiB total
- Blocked on: 真实原生桌面目前提示screen_locked；隔离GPUI窗口可能仍能运行，需实际跑场景后判定。
- Next step: 接上settings-navigation-reorder场景，构建并运行，读机器报告和日志。

## Checkpoint Update

- Current todo: 完成组级设置导航、国际化和验收，交付递增的 build 51
- Active slice: 先运行导航组级合同的RED；docs_i18n_finish独占语言包与公开指南，root独占源码、UI场景、证据和发布
- Completed todos:
- 当前 build50 已运行；清单逐项核对48项，拼音增强独立暂停
- Evidence refs:
- /tmp/aether-optimization-inventory-2026-12-10.md
- Blocked on: none
- Next step: RED后按Group去重导航，保留精确搜索；扩展表头拖动场景并复用快捷键恢复场景

## DriftCheckDraft

- Scope status: 仅非拼音优化，最终递增build51
- Compatibility status: 复用现有Settings CAS、search_catalog和原生动作；不迁移旧显式偏好
- Retirement status: 退役侧栏逐字段长列表；搜索字段目录保留
- New risk signals:
- none
- Advisory decision: continue

## Checkpoint Update

- Current todo: 完成build51非拼音验收、打包、清理和远程备份
- Active slice: 四项用户反证已修并实看；补原生菜单有效启用态和无窗重开验收
- Completed todos:
- settings-position6项、feedback-polish3项、组级导航与拖动6项、精确搜索14项、操作指南7项、快捷键恢复5项、维护5项通过；四语各1328条与语言包显式更新已GREEN
- Evidence refs:
- /tmp/aether-build51-ui
- Blocked on: none
- Next step: 统一workspace test/clippy/fmt；build51签名打包并沿原profile启动；按最新产物清理、SQLite在线备份、Git精确提交推送

## Checkpoint Update

- Current todo: 完成 build51 打包重启、最新产物清理、完整备份和远程交付
- Active slice: 修复两个验收调用：虚拟列表AX标签不依赖element_id；AppKit menu.update移到GPUI App借用之外。生产行为不变。
- Completed todos:
- 完整workspace测试877通过、0失败、25忽略；workspace与visual-test/ui-profiler Clippy通过；fmt通过；Python37项中28通过9按条件跳过；四语言各1328键校验通过
- Evidence refs:
- /tmp/aether-build51-workspace-tests.log
- /tmp/aether-build51-final-clippy.log
- Blocked on: none
- Next step: 重建visual-test，重新运行grid-media和native-menu-actions，随后正常release打包build51

## Checkpoint Update

- Current todo: 完成 build51 源码提交、完整 bundle 和远端交付
- Active slice: yh-2 已接管并核验实际证据；源代码不再改动，整理最终治理、备份与Git交付
- Completed todos:
- workspace877/0/25、两组最终Clippy/fmt、12场景61marker、正常release签名包与ZIP已通过
- 原profile窗口70394已打开，在线备份完整性ok，target7.87GiB→132MiB并保留回收站
- Evidence refs:
- docs/evidence/plugin-platform/build51-checks.json
- docs/evidence/plugin-platform/build51-macos-package.json
- docs/evidence/plugin-platform/build51-user-startup.json
- docs/evidence/plugin-platform/build51-artifact-cleanup.json
- Blocked on: none
- Next step: 精确暂存、文档/方法包门禁、提交、备份bundle、推送并读回远端

## DriftCheckDraft

- Scope status: 原48项清单保留；本轮仅非拼音优化；无法验收的原截图和外部条件逐项说明
- Compatibility status: 原Settings CAS、列宽/排序/显隐、原密度字符串、原profile、Finder服务和暂停WIP保留；不新增依赖/迁移
- Retirement status: 旧页面导航owner、逐字段侧栏、密度按钮组、重复还原入口、图标80px上限和Windows仅最大化路径已退役
- New risk signals:
- screen_locked、Windows SDK缺失和正式签名身份缺口保持外部待验
- Advisory decision: continue
