# 标签分离与窗口合并实施计划

Goal：执行用户已确认的双向拖拽方案，保留完整浏览状态，打包重启正常产品并跑回归。
Architecture：Explorer/Tab 保留浏览状态所有权；Windows 为唯一窗口登记；AppServices 保留任务。GPUI 转移会话协调单页/整窗移动，macOS 窄桥接只提供当前应用手势与屏幕几何。
Tech Stack：Rust、gpui-kit 0.11、gpui-pre 0.3.14、objc2 AppKit；沿用现有测试 runner。
Baseline/Authority Refs：用户“做好它”；specs/2026-11-28-tab-window-drag-design.md；PRODUCT/DESIGN；F006/F007/F115/F116/F118。
Compatibility Boundary：保留现有未提交缩放改动、旧 bundle、用户 profile 和所有证据；不推送。显式拖出不受普通新建偏好限制。文件任务不随窗口关闭取消。
Verification：转移规则/输入取消测试；真实窗口原生拖拽；runner 跨窗状态和 watcher；原标准/打磨/缩放；fmt/workspace/clippy；签名与产品重启。

## 文件与复杂度

- macOS `src/window_drag.rs`（新）：活动手势的 local monitor、全局逻辑坐标、窗口 frame/内容矩形与命中，退出会话卸载 monitor。`lib.rs` 导出。原生对象只在主线程。
- GPUI `src/state/tab_transfer.rs`（新）：稳定 ID 的提取/插入/重排和纯规则测试；不新增长期 Tab 副本。
- GPUI `src/views/tabs/`（新）：标签绘制、手势、转移提交、菜单/预览，收拢 chrome/interaction 原逻辑。
- GPUI `views/native.rs`：唯一登记增加活动拖拽，修正 transfer close 生命周期。
- GPUI `app.rs`：只接线支持接收已有 Tab 的窗口构造、取消/重绑浏览订阅；不继续在大文件中扩展手势机。
- GPUI `app/directory.rs`：从 app.rs 收拢现有目录加载、监听与投影；保留旧 entries/projection 成对可见，后台完成后原子替换，普通排序结果校验输入 Arc 身份。独立审查已用短目录替换复现越界风险。
- GPUI `ui_test/runner/tab_windows.rs`（新）：多窗口真实 UI 事件和状态回归；runner 加场景入口。
- README/DESIGN 与 spec、实施证据随最终行为同步。

TDD Route strict（原子转移和手势状态），原生 GUI 接口先允许最小可丢弃探针；视觉细节 light。ArchitectureReviewRequired yes。
Plan Pressure Test：所有权不变；新层只协调已存在会话。去除旧 receive_tab_drop 补空页分支，避免并行路径。关键未知为原生出窗 release/Escape 和背景拖入可用性，先验证。

## 任务 1：原生手势和几何

Owner：平台桥接 worker，仅 window_drag.rs/lib.rs/Cargo feature（必要时）。根 owner 实施状态/UI。
1. 验证 AppKit local monitor 在本应用按下后的跨窗口/出窗 drag 与 release，定义已按下活动会话的 Moved/Released/Cancelled。
2. 为坐标换算、屏幕 clamp 写失败测试，再实现；`cargo test -p aether-platform-macos window_drag`。
3. 暴露 typed screen point/rect、活动 tracker、native view frame/移动/穿透与 z-order 命中。不得新增全局 tap 或改 GPUI vendor。
4. 根 owner 接入最小手势后，以正常窗口+原生输入获得出窗 release/Escape 证据。失败则依据错误修正桥接。

## 任务 2：唯一状态转移

1. 写失败测试：同窗重排保 active ID；按稳定 ID 提取一页/整组；目标插入顺序；同路径不同标签独立；源 active 邻项；失效 ID 零变更。
2. `cargo test -p aether-gpui tab_transfer` 见 RED，再实现纯规则并见 GREEN。
3. 创建接收已有 Tab 的窗口构造，不重建路径副本。先校验/创建目标，再主线程提取插入，重复会话幂等；源清空后 transfer-close。
4. 转移前保存各 pane scroll anchor，取消原 loader/watcher、增加 generation；目标保留 entries 并绑定每个活动分栏 watcher。后台标签按激活时刷新。搜索/预览同步且不清空已有列表。

## 任务 3：手势、视觉和菜单

1. 从原 chrome/interaction 收拢标签操作。6dp 起拖阈值、24dp 分离容错；稳定 ID 目标插入；Esc/失效取消；标题栏拖整个窗口。
2. 接上 AppKit tracker，GPUI synthetic event 也调用同一协调器供 runner 使用。各次松手只消费一次。拖出新窗、单页窗复用、窗口合并共享 commit。
3. 绘制带位置/条目预览的浮动卡片、插入线/让位、淡化源标签、左右边缘滚动；后台目标 600ms 悬停置前，Reduce Motion 直达。
4. 菜单提供移到新窗/指定窗口/整窗并入、原生菜单键盘可达；保护输入草稿与设置保存。

## 任务 4：回归、产品和交付

1. runner 多窗场景验证拆分/插入/整窗/取消/重复/失败/状态/目录更新/任务，执行 `AETHER_UI_SCENARIO=tab-windows`。
2. `cargo fmt --all -- --check`；`cargo test --workspace --locked`；`cargo clippy --workspace --all-targets --locked -- -D warnings`。运行已有 standard、polish、zoom 场景。
3. 保留旧 bundle 和 profile 快照，以当前代码编译正常无 visual-test 产品，复制到新 candidate（不调用会 cargo clean/删除旧包的脚本），签名验证后替换并重启目标应用。
4. 实际窗口拖出/拖回/整窗合并截图，记录原生证据和任何无法验收环境项。更新最终 spec、checkpoint、evidence、reflection；不将未验项目记为通过。

## 风险与退休

旧路径：interaction.rs 的 receive_tab_drop、chrome 的独立 on_drop → 全部转发唯一提交入口；旧空源补收藏分支删除。任务退出保护保留，transfer-close 单独识别。
恢复：保留旧 bundle，任何候选失败恢复原路径；不清理用户文件/未跟踪证据。多窗口重启恢复不新增数据库协议。
ADR 信号：同进程稳定 ID 原子转移，UI/原生对象边界，transfer-close 与 Quit 分离；以真实证据形成 implemented 记录。
