# 补齐中文文件定位与交付收口 - Checkpoint

## 最新：2026-12-11 恢复并推进 build 56

用户最新明确“把拼音任务做完”。已核对 `plugins@07511d3` 与当前 tracked 工作树，`git apply --check` 通过后恢复本任务精确 patch 及 4 个新增文件；原未跟踪文件保留。

- 当前任务：完整编译并检查 matcher、缓冲、共享缓存与生产键盘路径；随后真实三视图／双栏／10k 和输入焦点验收。
- 正常用户应用仍为 build 55，安全切换前保持；第 36/37 项正式发行环境仅阻塞对应发行验收。
- TDD Route：strict，复用本候选原 RED／GREEN，新增缺口先复现再修正。
- ArchitectureReviewRequired：yes；匹配键归现有 DirectoryEntries，缓冲归窗口，不新增浏览模型。
- 下一步：完整测试、定向 UI／性能证据、文档与四语，再交付 build 56、精确清理、提交推送和可恢复备份。
- DriftCheckDraft：continue；最新恢复指令覆盖下方暂停历史。

## 历史：2026-12-11 再次暂停

用户最新要求“拼音定位先暂停，先做其他优化项”，立即停止拼音实现、验证、打包和交付。

- 本轮 WIP 保存在 `/Users/macos/Backups/Aether Explorer GPUI/pinyin-paused-20261211-184923`，含精确 patch、11 个 tracked 文件的修改后副本、4 个新增源／计划及原任务记录、RED／GREEN 日志和 RESTORE。
- 已仅逆向本任务 tracked patch，并移出本任务新增文件；生产源码回到 `07511d3`，原未跟踪任务记录和噪声保持。正常应用仍 build55／PID70703。
- 暂停前独立 matcher／buffer 共 11 项通过；新增缓存／UI 路径未经过完整 GPUI 编译和验收，10k、四语和 build56 未执行，不能交付。
- 继续条件：用户再次明确恢复后先读上述 RESTORE／manifest，对照届时源码逐段合并，不直接应用过期整包；旧恢复记录为历史。
- DriftCheckDraft：paused-by-user；仅隔离保存，生产功能和用户 profile 保持。

## 2026-12-11 已恢复

用户明确“现在把拼音任务做完”，解除暂停。基线 `07511d3`，正常 build55／PID70703，只有本任务旧文档 WIP 和原未跟踪噪声。已找回暂停前 matcher／chunk-cache／consumer／runner 快照与 8 单测、7-marker 历史证据；不整批应用旧源，保留非拼音后续修改。

当前执行[完成计划](../../plans/2026-12-11-pinyin-typeahead-completion.md)：先新增 RED，再复用原实现并修扩展名边界、后台缓存和输入缓冲生命周期，完成真实事件／10k 测量及 build56交付。原方案建议的 1秒窗口替换旧700ms；正式身份缺失不阻塞本机拼音，旧screen_locked只在实际GUI返回时处理。

## 暂停前历史

- Task ID: 2026-12-10-typeahead-completion
- Current todo: 补齐已有拼音定位合同
- Active slice: 实现多读音词段匹配与快照缓存
- Blocked on: macOS screen_locked；Developer ID identities=0
- Next step: 定向测试、冷暖测量、隔离窗口，再打包/清理/提交

## Checkpoint Update

- Current todo: 完成拼音定位与build56交付
- Active slice: 隔离真实UI包、MSVC all-targets检查和文档四语同步
- Completed todos:
- 精确恢复原WIP；GPUI314项通过，补齐键盘不转换未准备缓存的RED→GREEN
- Evidence refs:
- /tmp/aether-build56-gpui-tests.log
- Blocked on: none
- Next step: 运行pinyin-typeahead、相邻键盘/双栏/刷新场景与10k测量

## DriftCheckDraft

- Scope status: 拼音第48项，匹配、缓存、焦点、真实事件和本机build56交付
- Compatibility status: 保留原Tab/Pane/Selection/排序筛选和profile；1秒窗口按原批准方案
- Retirement status: 已删除旧单读音contains与每键names Vec，统一filename_match owner
- New risk signals:
- none
- Advisory decision: continue

## Checkpoint Update

- Current todo: 拼音与追加配色合并交付build56
- Active slice: 活动窗口焦点诊断及国风雅色真实UI
- Completed todos:
- 三色色样Core解析和独立包保存恢复6项通过，10组浅深文字对比度通过
- Evidence refs:
- /tmp/aether-build56-theme-core-tests.log
- /tmp/aether-build56-theme-color-tests.log
- Blocked on: none
- Next step: 完整活动窗口拼音场景及20种配色实际渲染后最终release

## Checkpoint Update

- Current todo: 完成拼音与新增国风雅色的最终UI及build56交付
- Active slice: Escape根修复已通过，主题全容器对比度RED→GREEN
- Completed todos:
- 清理dev12.2GiB和MSVC1.7GiB缓存；磁盘可用34→47GiB；保留最新QA/release和55原profile
- 真实拼音前三视图、重复与超时、焦点、Escape/导航、Tab返回、过滤排序、路径输入通过
- Evidence refs:
- /tmp/aether-build56-pinyin-green.json
- /tmp/aether-build56-theme-surfaces-red2.log
- Blocked on: none
- Next step: 修正主题容器继承，完整GPUI与剩余UI、10k和配色重启；再打正常包

## DriftCheckDraft

- Scope status: 拼音增强及用户追加国风雅色均已有生产实现与真实窗口证据；继续正常包、原profile和源码恢复交付
- Compatibility status: 选择/滚动/Tab/Pane与Settings CAS保持；旧五色完整JSON、传统Scheme、保存恢复通过；Windows仅目标静态检查
- Retirement status: 旧单读音contains、每键名称复制和raw Escape重复清缓冲已退役；主题单包Option迁移Vec，未留第二registry；不可读容器的修复在同一Scheme owner
- New risk signals:
- none
- Advisory decision: continue

## Checkpoint Update

- Current todo: 最新build56正常包和原profile交付
- Active slice: 正常features编译已启动，优先供用户看效果
- Completed todos:
- release workspace908通过0失败25忽略，GPUI318通过；MSVC全目标Clippy通过
- 拼音13markers/10k、国风雅色5+1、旧灵感4项、官方批量装启4+重启1通过
- Evidence refs:
- /tmp/aether-build56-workspace-final-tests.log
- /tmp/aether-build56-bulk-green.json
- /tmp/aether-build56-bulk-green-reload.json
- Blocked on: none
- Next step: 正常App签名/ZIP后沿原路径启动实看，之后macOS Clippy和清理/源码恢复推送收尾

## Checkpoint Update

- Current todo: 按用户实看反馈重做雅色并完成build57交付
- Active slice: 完整三色Scheme和默认配色库RED验证
- Completed todos:
- build56正常包已交付启动；用户发现Material容器偏色
- Evidence refs:
- /tmp/aether-build57-exact-red.log
- Blocked on: none
- Next step: 显式exact策略及快照贯通、默认空态和20套真实渲染

## 2026-12-12 续作：非拼音交付完成，拼音暂停

- 用户最新指令：拼音定位暂停，先完成其他优化；本轮不再实现、测试或验收拼音。
- build57 非拼音实现与隔离真实窗口验收已完成。正常 App／ZIP 为 `dist/Aether Explorer GPUI.app` 与 `dist/Aether Explorer GPUI-plugins-build57.zip`；优化源码提交 `e9b9784` 已推送。
- build57 已沿原 profile 启动，进程 PID `36426`。启动前后 SQLite integrity 均为 `ok`，活动操作为 `0`；build56 回退 App 与 profile 快照保存在 `/Users/macos/Backups/Aether Explorer GPUI/build57-20261212-0435`。
- 当前 macOS 桌面处于锁定状态。窗口截图可见首页，但 CUA 的 AX、鼠标和键盘输入均因锁定被拒绝；不将该截图计为交互验收，build57 窗口留给用户解锁后查看。
- `cargo clean --release` 已移除 `15,228` 个文件、`8.4 GiB`；build57 正常 App／ZIP 和 build56 回退副本保留。
- 拼音仍有 92 项既有 state 测试结果；build56 的 13-marker UI 结果仅是历史证据。build57 拼音 UI smoke 未验收；只有用户明确恢复拼音后再继续。
- 当前非拼音本机实现与交付没有未完成项。真实 Developer ID／公证／公共 Sparkle 更新和 Windows 原生 GUI 是独立发行／平台环境依赖。
- DriftCheckDraft：`pause-for-user`（仅拼音）；非拼音收尾已闭合。

## 2026-12-12 用户恢复拼音验收

- 用户明确要求继续未完成优化；拼音 UI 验收恢复，未新增或改动拼音源码。
- 在 `/private/tmp/aether-build57-pinyin-visual-target` 以 `--features visual-test`、`--locked --offline --release` 编译当前源码；Cargo fingerprint 确认 runner 含 `visual-test`。
- 隔离 smoke 生成报告，耗时约 2.0 秒，`completed=[]`，错误为 `native pinyin test window did not activate`。CUA 在同一桌面状态返回 `screen_locked`；截图是测试夹具初始窗口，不代表拼音交互通过。
- 原 profile 未被 runner 使用；隔离 profile SQLite integrity 为 `ok`。build57 原 profile 应用 PID `36426` 仍单独运行。
- Evidence：`docs/evidence/plugin-platform/build57-pinyin-smoke-20261212.json` 与同名 PNG；临时构建 target 保留用于解锁后的快速重跑。
- Blocked on：用户解锁 macOS 桌面。解锁后用同一二进制和新隔离 profile 重跑完整场景，验收所有 markers 与 10k 测量；若 marker 断言失败再修 canonical owner。
- DriftCheckDraft：`continue`；拼音未完成，不得把 active-window precondition failure 计为功能回归或通过。

## 2026-12-12 第二次拼音 smoke 与收尾核对

- 用户要求继续全部剩余工作并把拼音放到最后。先完成文档／交付记录收尾，再确认拼音环境前置条件。
- build57 非拼音优化均有真实隔离窗口报告：雅色 6 markers、配色库 4、垂直标签 10、文件行/复选框及 Shift 选择 7；build57 正常 App／ZIP、回退包及原 profile 继续保留。
- 第二次启用 `visual-test` runner 的隔离重跑耗时 2,037 ms，`completed=[]`，同样报 `native pinyin test window did not activate`；CUA 当前再次报告 `screen_locked`。报告：`docs/evidence/plugin-platform/build57-pinyin-smoke-rerun-20261212.json`。两次均未执行拼音 marker，因此不作为场景通过或失败回归。
- runner 构建缓存约 2.8 GiB 和临时 smoke profile 已移入废纸篓而未清空；`dist/` 仍仅有 build57，`target/` 约 1.5 MiB，可用磁盘约 39 GiB。PID 36426 的 build57 与原 profile 未被 smoke runner 使用。
- 当前余项：解锁桌面后用新隔离 profile 重跑 build57 拼音全场景及 10k；本机源码／非拼音优化和文档收口无其他待办。Developer ID／公证／公共 feed 及 Windows 原生 GUI 仍属外部条件。
- DriftCheckDraft：`needs-verification`（只针对拼音原生 UI／10k）；其余已核实范围没有偏离原需求。

## 2026-12-12 锁屏期间的独立源码回归

- 为避免重复执行无法启动的 UI smoke，使用 `/tmp/aether-build57-pinyin-state-target` 单独编译 release 测试目标，并运行 `cargo test --locked --offline --release -p aether-gpui --lib state:: -- --test-threads=1`。
- 结果：92 passed、0 failed、228 filtered out；覆盖 matcher、多音字／混合名称、目录共享块缓存、键入缓冲、相关选择与投影 state 测试。见 `docs/evidence/plugin-platform/build57-pinyin-state-tests-20261212.json`。
- 临时测试 target 已移入废纸篓（未清空），没有改源码；build57 应用及原 profile 保持不变。
- 拼音真实窗口场景和 10k 冷暖按键测量仍需桌面解锁后执行；本回归不能替代 UI 验收。
- DriftCheckDraft：continue；代码回归闭合，原生 UI／10k 处于 `needs-verification`，没有扩展功能范围。

## 2026-12-12 非激活窗口完整场景与测量

- 用户继续要求修复焦点离开／返回场景，完成 10k 测量，并归档、提交、推送 runner 改动。
- 根因：direct-dispatch 下 `cmd-l` 已设置路径编辑并聚焦路径输入；GPUI 只在窗口原先活动时附带焦点离开路径，故非激活窗口不发送既有 `on_focus_out` 通知。将缓冲同步清理加入 `begin_path_edit`，文件区转搜索的 `FocusSearch` 路径也同步清理；正常活动窗口的焦点监听保持不变。
- runner 断言路径输入实际得焦及前缀立即清空，随后通过真实 GPUI 行点击返回文件区并确认拼音定位有效。
- 独立 release `visual-test` runner 完成 **13/13 markers**；全套 GPUI lib 测试 **322 passed／0 failed**。10k 测量：首键 **37.408 ms**、暖键 **50.543 ms**；选中重庆报告且滚动位置 `-399454.5 px`。
- 证据：`docs/evidence/plugin-platform/build57-pinyin-direct-dispatch-20261212.json`、`.measurements.json`、`.png`。运行方式是非激活窗口 GPUI 直接派发；报告标记未验证原生窗口激活、系统 IME 候选窗。
- Active slice：更新 STATUS、证据 manifest 和本工作记录；运行格式／文档门禁，精确提交并推送；随后清理 `/tmp/aether-build57-pinyin-direct-target` 临时 target。
- DriftCheckDraft：continue；修复位于路径编辑和搜索各自的焦点转移入口，未改变焦点状态源或 native runner 默认路径。

## 2026-12-12 native-window 拼音重跑与归档

- Current todo：完成 build58 native-window runner 重跑、归档报告／测量／快照并更新状态文档；系统 IME 候选窗和正式发行凭据仍分别单列。
- Active slice：native `pinyin-typeahead` smoke 已执行并通过，文档与证据 manifest 已更新；随后验证文档门禁、提交推送并清理临时 runner target。
- Result：先创建 `/tmp/aether-build58-native-pinyin/` 再复用既有隔离 release runner。报告为 `passed: true`、`nativeWindowActivationExercised: true`、13/13 markers、无错误。10k 首键 **33.129125 ms**、暖键 **49.373625 ms**，选中 `重庆报告.md`，`scroll_y=-399454.5`。
- Evidence refs：`docs/evidence/plugin-platform/build58-pinyin-native-20261212.json`、`.measurements.json`、`.png`。
- Snapshot：归档图像是最终 10k 文件列表窗口，选中末行“重庆报告.md”且显示 10,000 项；已目视检查。
- Residual：native window activation 与生产 GPUI dispatch 已覆盖；runner 的 IME preedit／commit 走 `TestInput`，真实系统输入法候选窗口尚未自动化验收。正式 Developer ID／notary／Sparkle 生产凭据仍缺。
- Next：跑 docs checker 与 diff 检查、精确提交推送；把本次 3 GiB 临时 target 移入 Trash（不清空），保留最新 build58 App／ZIP 与隔离报告。
- DriftCheckDraft：continue；只扩展了已授权的原生窗口验收范围，没有改动产品实现或用户 profile。

## 2026-12-12 native runner 归档与清理完成

- Native runner 报告、测量及快照已加入 `docs/evidence/plugin-platform/`，`docs/evidence/manifest.json` 和状态入口已同步；快照目视核对为最终 10k 列表、重庆报告末行已选中。
- 文档检查：`python3 -B -m unittest discover -s scripts -p 'test_check_docs.py'` 为 12/12 通过；`python3 scripts/check-docs.py` 通过 links、evidence manifest 和 Aegis index；`git diff --check` 通过。
- 文档提交并推送：`d420c7d docs: 归档 build58 原生拼音验收`，`d18e9e9 docs: 标注系统输入法验收边界`；远端 `origin/plugins` 已读回 `d18e9e9ab302ad1ac2eb81148c611ae666e85375`，工作树干净。
- 清理：Cargo target 已移除 **2.9 GiB**；isolated runner profile、fixture 与临时报告目录均移入 `~/.Trash/`、未清空；`/tmp` 中本轮 runner target/profile/output 已不存在。`dist/` 只保留 build58 App／ZIP，原运行 PID `79652` 仍在。
- 磁盘：可用空间从 23 GiB 上升至 25 GiB；Trash 未清空，物理释放量以后续清空为准。
- Residual：native window activation、13 markers 与 10k 测量已通过；宿主 CUA 前台按键测试只在隔离 App 搜索中写入普通 `zhongqing`，没有可确认的系统 IME 候选窗口证据，无法据此判定产品缺陷或通过；真实系统输入法组合仍待可靠硬件／IME 路径复测。正式 Developer ID／notary／Sparkle 生产配置也仍缺。
- DriftCheckDraft：needs-verification（仅真实系统 IME 候选窗与正式发行依赖）；native runner 与本次证据收尾已闭合。

## 2026-12-12 真实系统 IME 与 build58 收尾

- Current todo：归档真实系统 IME 验收截图、更新 build58 正式发行状态并清理临时 fixture。
- Result：macOS 内置简体拼音候选窗实际可见；提交后搜索框为“重庆”，结果命中“重庆报告.md”。截图、JSON 报告已归档，`docs/STATUS.md`、`docs/release.md` 与 evidence manifest 已同步。
- Evidence refs：`docs/evidence/plugin-platform/build58-system-ime-acceptance-20261212.json`、`build58-system-ime-candidates-20261212.png`、`build58-system-ime-committed-20261212.png`。
- Formal release：本机 0 个有效 Developer ID 身份；仍缺 Developer ID Application 证书／私钥、notarytool profile、Sparkle account／匹配公钥与 production HTTPS feed／下载地址。build58 仍是本机 ad-hoc 交付，不宣称已正式发行。
- Cleanup：已删除临时 fixture `/tmp/aether-ime-search-acceptance/重庆报告.md` 及其空目录。
- Verification：`scripts/test_check_docs.py` 12/12 通过；`scripts/check-docs.py` 的链接、证据 manifest 与 Aegis index 检查通过；JSON 校验及 staged `git diff --check` 通过。精确归档和文档变更已暂存，未提交或推送。
- DriftCheckDraft：continue；归档的是已完成的 build58 系统 IME 验收事实，没有扩大为正式发行通过或用户数据变更。
