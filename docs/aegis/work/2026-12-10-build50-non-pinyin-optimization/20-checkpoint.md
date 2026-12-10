# build 50 之后的非拼音优化：build 51 - Checkpoint

## yh-2 当前交付状态：非拼音本机交付完成（2026-12-10）

- 源码与现有检查已对齐：完整 workspace 877／0／25；workspace 和 visual-test／ui-profiler Clippy、fmt 通过；12 场景 61 个 marker 通过。最新 grid-media 7 项、native-menu-actions 5 项均 exit 0，旧失败报告不再作为当前证据。
- 正常 release build 51、ad-hoc 深度签名和 ZIP 校验完成。原 profile 的 PID 70394／窗口 163771 已打开，Settings revision 270；build 50 PID 22458 接手时已不存在，未被终止。
- 历史 target 缓存已移入回收站，当前 target 132 MiB、dist 185 MiB；没有清空回收站或触碰 profile、Finder 服务和暂停 WIP。
- 完整备份应用／ZIP、build 50 回退包、SQLite 在线快照及完整 `refs/heads/plugins` bundle 均已验证；非拼音实现提交 `30522ea71a756364e2777f5012cf235d4fab6216` 已推送，远端读回一致。最终交付记录也纳入源码 bundle，具体 HEAD 见备份 manifest。
- 后续正常窗口实图已显示 Downloads 62 项，AX 可读；真实右键 Dock 图标确认四个主要入口，动作／无窗重开由 5 项原生场景证明。原 Image #6／#7 已找回，是旧终端输入与逐行启动脚本，现有说明和测试覆盖，原待定位项关闭。
- 实际外部边界只剩 Windows SDK 的目标编译、正式 Developer ID／公证／TCC 与公共 Sparkle 更新；本轮不运行 Windows App。没有本机非拼音实现待办。逐项状态见 `80-item-acceptance.md`。
- 拼音增强继续硬暂停，独立 WIP 不纳入本次提交。

## 以下为交付前的历史检查点（不作为当前待办）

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

## Checkpoint Update

- Current todo: 非拼音 build51 本机交付完成；无本机实现待办
- Active slice: 完成交付记录入库和最新源码bundle；原profile应用保持运行
- Completed todos:
- 原48项清单保留：全部本机非拼音实现/文案/指南已落实，原6/7截图已恢复并核实
- workspace877/0/25、Clippy/fmt、四语言1328键、12场景61marker均通过；正常profile62项和真实Dock右键入口已观察
- build51正常release/ad-hoc/ZIP、在线profile备份、build50回退、完整Git bundle通过；30522ea已推送且远端一致
- target7.87GiB→132MiB，仅保留最新两程序；dist只留build51 App/ZIP，回收站未清空
- Evidence refs:
- docs/evidence/plugin-platform/build51-checks.json
- docs/evidence/plugin-platform/build51-backup.json
- docs/evidence/plugin-platform/build51-native-dock-pointer.json
- docs/aegis/work/2026-12-10-build50-non-pinyin-optimization/80-item-acceptance.md
- Blocked on: none
- Next step: 本机非拼音无剩余；正式发行时补Windows SDK目标检查及Developer ID/公证/TCC/Sparkle环境验证；拼音等待用户恢复

## DriftCheckDraft

- Scope status: 本机非拼音优化和交付完成，48项原范围保留；拼音增强暂停，正式环境项明确保留
- Compatibility status: 原profile、Settings CAS、用户记录/Finder服务和旧显式偏好保持；实际文件视图和Dock入口已观察
- Retirement status: 旧导航owner/密度按钮/重复还原/图标上限/Windows仅最大化路径退役；历史缓存移回收站
- New risk signals:
- MSVC需要Windows SDK；正式发行需要Developer ID/公证/TCC/Sparkle环境；没有本机产品阻断
- Advisory decision: continue
