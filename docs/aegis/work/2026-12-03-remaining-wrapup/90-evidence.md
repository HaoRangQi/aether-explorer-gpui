# 原生分享与性能收尾 - Evidence

工作目录为 `gpui-delivery`，分支 `feat/remaining-delivery-20261203`，基线 `0a4e039`。本轮承接既有未提交功能；原 UI-demo 工作区与历史 transcript 只读。统一 scratch 证据位于仓库父目录 `remaining-wrapup-20261203/`。

## 系统分享

最终原始报告：[native-share-final.json](../../../evidence/native-share-final.json)。`passed=true`、4 条 completed、`error=null`。测试确认为两个选中文件提供系统服务，主窗口轮询在弹层存在时继续运行，三个真实 Escape 取消均经生产 delegate 回调完成，第二次工具栏与第三次原生菜单成功重开，选区和原文件保留。实际系统弹层截图为 scratch `native-share-final/system-share.png`，已目视。

最终构建：`CARGO_TARGET_DIR=../gpui-build CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 cargo +1.99.1 build --locked --offline -p aether-gpui --features ui-profiler`，退出 0；日志 `share-final-build.log`。运行命令见[分享计划](../../plans/2026-12-03-native-share.md)，取消由 cua-driver 的前台原生输入执行，驱动目标为隔离测试主窗口。

早期测试内 `NSSharingServicePicker::close()` 与合成取消多次超时；delegate 存活断言排除了对象过早释放。外部 Escape 在相同产品路径完成了关闭与重开；最终轮和前一 `native-share-external-final` 均完整 4 项通过。`native-share-external` 仅完成前两次、第三次外部取消未及时执行，保留失败报告。已移除不稳定的测试内关闭路径，缺少外部驱动标记立即报明要求；生产分享实现没有因测试失败增加兜底或伪造回调。

覆盖系统面板呈现、精确载荷、取消、重开与菜单；不将选定服务等同投递成功，也未执行真实文件投递。

## 代码与数据验证

- `cargo +1.99.1 test --locked --offline -p aether-platform-macos --features test-support`：退出 0，38 项通过、1 项既有原生终端忽略，日志 `platform-tests.log`。
- `cargo +1.99.1 test --workspace --locked --offline --features aether-gpui/ui-profiler`：退出 0，34 套合计 279 项通过、0 失败、2 项既有忽略，日志 `workspace-tests-final.log`。新增检查验证当前线程 CPU 时钟排除 sleep、包含工作，以及导航探针的启停和记录生命周期。
- 上述命令均沿用唯一 `../gpui-build`，dev/test debug=0、incremental=0。初次探针编译因 GPUI 宏同名与 `AnyElement::prepaint` 参数数目不匹配失败，已按真实 API 修正；失败日志 `workspace-tests.log` 保留。
- `cargo +1.99.1 clippy --workspace --all-targets --all-features --locked --offline -- -D warnings`：最终菜单测试修复后退出 0，日志 `clippy-final.log`。
- `cargo +1.99.1 check --workspace --all-targets --locked --offline`：默认 feature 编译退出 0，日志 `default-check.log`。之后仅调整受测试 feature 限制的菜单助手。
- `cargo +1.99.1 fmt --all -- --check` 与 `git diff --check` 通过。最终候选文档检查复用 `scripts/check-docs.py` 的链接、evidence manifest 与 Aegis index 校验函数；结果见 scratch `final-checks.json`。随后用户授权本地提交，已将本批源码、文档和 manifest 登记的证据显式暂存；正式 `python3 scripts/check-docs.py` 退出 0，链接、保留证据与 Aegis index 检查通过。暂存差异检查发现并修正了关闭标签验收记录的两处行尾空格；提交前结果见 scratch `commit-checks.json`。

## 原生邻居回归与测试修复

最终 [native-menus 报告](../../../evidence/remaining-wrapup-native-menus.json)为 8/8，[standard 报告](../../../evidence/remaining-wrapup-standard.json)为 15/15，均 `passed=true`、`error=null`。加上系统分享 4 项，本轮最终功能验收共 27 项；目录性能轮的功能断言另计，不混作延迟通过。

首轮 `regression-native-menus/report.json` 完成前 7 项后出现 `window not found`。测试 `interact` 在确认源窗口存在后让出执行权等待 4 帧；合并期间源窗正常关闭，后续绘制仍访问它。现每次 16 ms 等待后重新检查存活，关闭即结束等待；调用方仍检查目标收到全部标签、源窗关闭。该修复只调整原生测试助手，原失败报告保留。最新 debug 构建日志为 `native-menu-fix-build.log`，之后菜单 8 项与标准 15 项按顺序通过。

## 性能测量方法

复用 `/tmp/aether-resume-baseline.bEHy9X/data/interaction-1796210151020.directories` 的 1k/10k/100k 夹具。既有 entry-trigger、settled 对照已消费：viewport 稳定不能解释全部 100k 绘制峰值。

新增可选 `ui-profiler` 根元素计时，由 `AETHER_UI_DIRECTORY_CPU=1` 开启。render、request_layout、prepaint、paint 和原生 frame callback 同时记录 `Instant` 与 `CLOCK_THREAD_CPUTIME_ID`；前者是 wall 时长，后者只计当前线程实际运行的 user/system CPU。报告保留起止 CPU 累计值，可计算相邻 callback 间主线程用量。CPU 读取失败保留 null，不能当作零。阶段可以嵌套，不相加；记录只在当前测量段保留，不引入新的 UI 计时器、强制 redraw 或生产调度策略。

构建期间发现本机 8 逻辑核、32 GiB 内存，load average 约 335、swap 使用约 21 GiB；记录在 `host-during-build.json`。这是环境条件，尚不是任何具体帧缺口的归因。性能运行与编译串行，测量前后另记录主机状态。

## 同期 CPU 结果与验收缺口

release 构建退出 0，日志 `cpu-release-build.log`，用时 10m52s。压力 CPU、关闭 CPU 探针的压力对照、普通 CPU、外部只读线程观察共 4 轮 24 场景功能通过，journal lost 均为 0。原始轮次依次为 `perf-cpu-stress`、`perf-control-stress`、`perf-cpu-normal`、`perf-thread-stress-valid`；完整数值及解释见 [CPU 数据](../../../evidence/directory-cpu-20261203.json)和 [journal 归因](../../../evidence/directory-journal-20261203.md)。

压力 100k prepaint 的 89.676 ms wall 时间只含 2.547 ms 主线程 CPU；普通 100k request_layout 的 140.391 ms 只含 2.339 ms CPU；压力 266.214 ms callback 间隔内主线程仅运行 15.496 ms。414 个同期内核 CPU 对照点均落在对应阶段范围；超过 10 ms 且采到点的 16 个阶段，其观察点均为 runnable。此轮长阶段以非 CPU 延迟为主，采样支持调度竞争，没有证据要求继续修改目录计算或增加 redraw。

普通／压力 100k 列表输入到焦点仍为 205.116／217.299 ms，无 CPU 探针对照仍有 1466.742 ms callback 间隔。测量时 load average 约 228–315、swap 约 21 GiB；11:18 收尾复查仍为 120.17／163.51／188.07，swap 21134 MiB。因此低负载普通／压力延迟验收仍为 `needs-verification`，由本性能项在主机正常负载后继续，未标成用户暂停。旧 360.820 ms callback、21.916 s 帧缺席、1031.178 ms heartbeat 没有同期 CPU 证据，保持历史未归因状态。

首次外部线程观察过早绑定 pthread=0，只有 1 点，未用于归因；有效轮最后一个观察晚于测量结束 84.056 ms，随后应用退出产生 `ESRCH`。两轮原始结果保留，不把离散采样点数当作状态持续时间。

## 独立程序与缓存清理

两份可执行程序保存在 scratch `remaining-wrapup-20261203/`：

- `aether-gpui-native-final`：247499312 字节，最终 debug 原生候选，包含菜单源窗存活检查修复。
- `aether-gpui-cpu-release`：117589328 字节，本轮 CPU 性能 release；仅早于上述测试助手修复，产品实现相同。

复制后逐字节比对与 `codesign --verify --strict` 均退出 0；动态依赖仅系统 framework 和 `/usr/lib`。`binary-retention.json` 记录来源与用途。`lsof +D` 确认没有本轮进程使用 target 后，仅删除 `../gpui-build`：清理前占用 8494891008 字节（7.91 GiB），删除后目录不存在。文件系统可用空间同期增加 7773097984 字节（7.24 GiB）；该差值同时受主机其他活动影响，详见 `cleanup.json`。旧独立程序、原始证据及正常应用继续保留。

后续性能复验无需重新编译。先确认主机负载稳定，记录 `uptime`、`vm_stat`、`sysctl vm.swapusage`；停止本任务的编译后，从交付仓库运行：

```sh
scratch="$(cd ../remaining-wrapup-20261203 && pwd)"
run="$(mktemp -d "$scratch/perf-low-load.XXXXXX")"
env -u AETHER_UI_DIRECTORY_FRAME_STATE -u AETHER_UI_DIRECTORY_SETTLED_VIEWPORT \
  AETHER_GPUI_DATA_DIR="$run/profile" \
  AETHER_UI_SCENARIO=directory-responsiveness \
  AETHER_UI_DIRECTORY_FIXTURES=/tmp/aether-resume-baseline.bEHy9X/data/interaction-1796210151020.directories \
  AETHER_UI_DIRECTORY_JOURNAL=1 AETHER_UI_DIRECTORY_HEARTBEAT=1 \
  AETHER_UI_DIRECTORY_CPU=1 AETHER_UI_DIRECTORY_REPROJECT=0 \
  "$scratch/aether-gpui-cpu-release" --ui-smoke "$run/report.json"
```

普通轮结束后新建另一隔离输出目录，将 `AETHER_UI_DIRECTORY_REPROJECT` 改为 `1` 执行压力轮；若需开销对照，再关闭 CPU 探针。先核对每轮功能断言、journal lost、输入到焦点、callback 和 heartbeat 分布，再决定下一步定位；不能只凭退出 0 关闭性能项。若 `/tmp` 夹具已被系统清理，先恢复相同规模与命名的夹具并注明条件变化。

## EvidenceBundleDraft

- Artifact key: native-share
- Type: native-ui
- Source: docs/evidence/native-share-final.json
- Summary: 原生分享4项通过：真实外部Escape取消3次，生产delegate完成，精确文件URL与菜单复用通过；截图已目视。
- Verifier: codex:原始报告读回及cua-driver观察

## EvidenceBundleDraft

- Artifact key: workspace
- Type: tests
- Source: ../remaining-wrapup-20261203/workspace-tests-final.log
- Summary: cargo +1.99.1 test --workspace --locked --offline --features aether-gpui/ui-profiler 退出0；34套279通过、0失败、2既有忽略。
- Verifier: codex:命令完成及日志计数

## EvidenceBundleDraft

- Artifact key: cpu-attribution
- Type: native-performance
- Source: docs/evidence/directory-cpu-20261203.json
- Summary: 4轮24场景功能通过、journal无丢失；阶段wall远大于主线程CPU，414同期内核CPU对照通过，支持系统调度竞争；低负载延迟验收仍开放。
- Verifier: codex:原始measurement、libproc及host记录对齐计算


## EvidenceBundleDraft

- Artifact key: final-native-regressions
- Type: native-ui
- Source: docs/evidence/remaining-wrapup-native-menus.json
- Summary: 菜单助手源窗关闭时序先失败后修复；最终菜单8/8、标准交互15/15，两个报告passed=true且error=null。系统分享4/4已独立验收。
- Verifier: codex:最终执行会话退出0，逐份报告读回
