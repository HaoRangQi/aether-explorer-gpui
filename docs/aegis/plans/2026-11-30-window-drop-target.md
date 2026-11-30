# 整窗拖动非标签区落点修复

Goal：整窗拖动只有进入目标标签栏才合并，其他区域松手不回弹。
Architecture：沿用Windows/DragSession和gestures::sample；平台只提供事件、遮挡顺序与几何，Tab仍由Explorer持有。
Tech Stack：Rust、GPUI Kit、AppKit已有桥接；现有feature-gated原生runner。
Baseline/Authority Refs：DESIGN.md、2026-11-28-tab-window-transfer决定与tab-window-drag设计、用户2026-11-30当前反馈。
Compatibility Boundary：保留单标签落入本应用内容区不拆窗、有效标签合并、Escape/目标失效和模态保护；不改配置、文件拖放或任务。
Verification：strict TDD；先在未改生产代码时运行window-landing得到RED，再跑目标场景、tab-windows、standard及workspace/fmt/Clippy。正常包签名/启动后再交付。

## 根因与修复边界

sample已按真实tab_ui.strip确定接收目标，但over_app && target.is_none把整窗落在内容区也当取消；restore_frame因此回起点。修复在同一落点分类owner，区分窗口移动和标签转移，不在平台层忽略事件或在松手后再补移窗口。

PatchShape：fix owner；CanonicalOwner：views/tabs/gestures::sample；ArchitectureReviewRequired：yes。向上检查了strip几何、原生window_at_point与源窗口排除、poll与终止，以及transfer提交；无须改变源或平台契约。单标签无效落点保护不能被全局删除。

Plan Pressure Test：窗口命中继续阻挡错误的更底层目标；进入strip才出现合并反馈；离开strip进入body后可普通移动。命中拒收strip仍保留原有失败恢复。风险与下游覆盖均归现有owner。

Complexity：gestures.rs 460行，修改原分类而不新增owner/fallback。原tab_windows.rs为974行，仅增加子模块声明；新window_landing测试文件承载本缺陷，不继续堆积大runner。无需工作树隔离，仓库起点干净，未修改其他owner文件。

## 执行

1. 在ui_test/runner/tab_windows/window_landing.rs添加真实按下/移动/松手场景，runner注册window-landing。验证文件区、侧栏、标签栏外品牌区、先入栏再离开，窗口最终frame与标签数量；原生产代码先观察RED。
2. gestures::sample保留窗口遮挡命中，携带是否命中strip的信息；whole_window仅在拒收strip落点时标invalid，普通非strip落点不触发恢复。观察GREEN，验证Escape及有效合并。
3. 运行cargo fmt --all -- --check、cargo test --workspace --locked、cargo clippy --workspace --all-targets --all-features --locked -- -D warnings；重新构建visual-test后跑window-landing/tab-windows/standard/polish。命令统一使用显式隔离profile，报告在docs/evidence/window-landing-*，不触碰用户窗口。
4. 普通cargo build --locked -p aether-gpui，不使用会先清缓存并替换现有包的脚本。从已有bundle建立单独build7候选、替换正常二进制并签名；验证后保存旧包和SQLite快照，正常退出准确的产品实例，再替换并启动。保留profile，检查版本/启动/设置不变；原生实鼠标AX权限若仍不可用明确记录。
5. 同步DESIGN、既有窗口转移决定、STATUS及最终检查点，保留RED/GREEN和交付报告，更新evidence manifest与Aegis索引。运行文档/Note检查。用户随后明确授权“提交吧”，完成校验后本地提交，不推送。

Repair Track：窗口落点正确分类，整窗普通移动不再误取消。Retirement Track：替换整窗对“整个旧窗口内无target”的误拒收，单标签拒收和真正失败恢复继续保留，有独立契约依据。回退只需旧bundle，本轮无数据变化。
