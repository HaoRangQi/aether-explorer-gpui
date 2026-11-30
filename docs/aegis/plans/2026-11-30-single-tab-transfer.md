# 双多标签窗口单页拖动修复

Goal：两窗口各持多个标签时，只移动抓住的一页；整窗合并仍由品牌/标题空白区发起。
Architecture：沿用views/tabs的strip→Pressed→DragSession→transfer单一链路与Windows登记。
Tech Stack：Rust、GPUI Kit及已有AppKit窗口桥接和feature-gated原生runner。
Baseline/Authority Refs：DESIGN、既有tab-window-transfer ADR/spec及用户当前反馈。
Compatibility Boundary：不改数据、任务或设置；保留build7非标签区普通整窗移动、Escape/模态拒收、最后一页收尾与同窗重排。
Verification：strict TDD；双多标签、逐帧真实GPUI事件、活动/非活动标签及插入顺序；区分派发与系统输入边界。相关tab-windows/window-landing、workspace、Clippy/fmt与正常包签名启动。

## 诊断与实施顺序

1. 在runner/tab_windows/single_tab_transfer.rs建立两窗各3页；按真实逐帧移动检查源frame不动、源保留其余页、目标仅增1页及活动ID/搜索选区状态。新增single-tab-transfer场景，运行当前代码；GREEN则继续调查原生命中及monitor，不将测试通过当用户反馈被否定。
2. 查明具体错误后在现有strip/gestures/platform owner中修正生产者；不得在transfer按页数截断ID或把整窗功能删掉掩盖原因。记录RED、实际修复边界与旧路径退休。
3. 验证活动/非活动单页跨窗与同窗重排；保留window-landing 7项及tab-windows20项回归。执行cargo test --workspace --locked、cargo clippy --workspace --all-targets --all-features --locked -- -D warnings和cargo fmt --all -- --check。
4. 使用签名QA bundle隔离验证及实际渲染；正常cargo build --locked -p aether-gpui，候选build8签名验证后备份旧包与数据库、准确退出产品进程并替换启动。保留设置。
5. 同步既有行为文档与验证边界、精选证据和当前版本，文档门禁及Aegis检查后交付。原生实鼠标若不可用需精确标明，不能用既有跨窗测试推导双多标签已验。

Plan Pressure Test：起拖意图和命中分别由strip/gestures及平台持有，transfer只消费确定的ID；优先找生产端。ArchitectureReviewRequired: yes。不另建拖拽owner/fallback。
Complexity：strip约435行、gestures463行，可原地修正现有事件边界；980行tab_windows仅加子模块声明，新增场景放子文件。兼容性与根因未明确前不改生产代码。
Repair Track：用双多标签实际路径证伪起拖/命中/转移假设，修复源头。
Retirement Track：替换查明的错误分类/输入覆盖路径，不并行保留两套判定。用户后续明确授权修复后的文档治理、提交与推送。

## 诊断结论与实施边界

中心点的派发和AppKit链路均成功，反例为tab slot上下留白：当前卡片仅34dp而标签栏48dp，余下区域冒泡到整行标题栏handler，错误生产`ids=全部`及`whole_window=true`。`single-tab-native-red.json`在中心点两项通过后，从顶部留白起拖第一步即记录整窗移动。诊断止于输入意图生产者L3，transfer按ID消费正确，非落点取消问题。

PatchShape: fix owner。CanonicalOwner: views/tabs/strip::render_tabs。将单标签的命中/语义边界扩展到整个48dp槽位，保留34dp视觉卡片；移除顶部整行整窗handler，只有品牌区和明确window-drag-blank使用同一window_grip handler。不在transfer截断ID，不改gestures落点分类或平台跟踪。

Pre-Edit Complexity：strip从431行原地调整到约440行；80+行render函数仍为现有绘制owner，仅重组命中与卡片层级，不引入新owner、适配或回退。旧广域输入路径删除，整窗grip显式复用。新测试单列子文件，不扩充980行runner主体。

新增test-support的AppKit postEvent仅投递至隔离测试进程自有窗口，native场景走生产monitor、poll及window_at_point；不模拟系统全局输入，不调用或绕过AX。真实硬件鼠标与双屏仍单独保留验收边界。
