# 快捷传送验证记录

2026-12-01。候选：`feat/quick-transfer`基于e644ffd的未提交工作树；正常包build 9，未安装。完整命令、报告与范围见[汇总](../../../evidence/quick-transfer-verification.json)。

## 最终运行证据

| 检查 | 命令/入口 | 结果与覆盖 |
| --- | --- | --- |
| 工作区 | `cargo test --workspace --locked` | 201 passed、0 failed、1 ignored；含最近目标11、冻结传送3、目标状态与Pane生命周期3项新增测试 |
| 格式 | `cargo fmt --all -- --check` | exit 0 |
| 静态检查 | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0 |
| 交互runner | `cargo build -p aether-gpui --features visual-test --locked` 后使用隔离AETHER_GPUI_DATA_DIR与`--ui-smoke` | exit 0；逐一读取JSON，10场景94项检查通过，非仅进程退出码 |
| 正常包 | `cargo build --release --locked -p aether-gpui` | exit 0；复制到独立候选路径，未运行会清理target并覆盖正常包的build-app.sh |
| 签名与分发候选 | `codesign --verify --deep --strict`、`unzip -tq`、解包后再次签名校验 | exit 0；正常feature候选隔离启动finishedLaunching，已退出测试进程 |

快捷传送主流程10项、结果6项、归属/批处理5项：真实输入重复检查不提交、Enter/箭头、新建后取消、复制移动、最近目标与KeepBoth、新标签实际选择；隐藏输出局部可见、Partial/成功撤销/换对象、并发刷新；取消粘贴解绑、最终重投影像素锚点、两窗口任务逆序且部分Move只消费实际项、历史缺身份保留待确认、12文件批量复制逐项字节及输出选择。

兼容回归73项：standard 15、polish 19、tab-windows 20、single-tab-transfer 5、operation-review 3、notices 6、AppKit single-tab-native 5。最后一项只向签名QA自有窗口投递AppKit事件，非硬件鼠标。照片式截图不证明输入路径。

实际查看了[浅色](../../../evidence/quick-transfer-final-captures/quick-transfer-light.png)、[深色窄窗口](../../../evidence/quick-transfer-final-captures/quick-transfer-dark-compact.png)、[历史待确认](../../../evidence/quick-transfer-final-captures/quick-transfer-legacy-confirmation.png)与[目标选区](../../../evidence/quick-transfer-final-captures/quick-transfer-result-selected.png)。确认按钮、输入、新建按钮、长路径与说明在可用范围内；预检后等待样式动画收敛再采样。

## RED与复审

- [重复预检RED](../../../evidence/quick-transfer-review-red.json)：删除“已有计划则提交”的分支；检查与Enter只预检。
- [刷新RED](../../../evidence/quick-transfer-results-red.json)：终态刷新复用preserve=true，最终像素状态另有ownership验证。
- [并发定位RED](../../../evidence/quick-transfer-concurrent-red.json)：请求从Explorer map移入Pane，刷新迁移key、导航释放。
- [取消粘贴RED](../../../evidence/quick-transfer-ownership-red.json)：普通prepare显式None，取消解绑，generation阻止迟到计划回填。
- 独立reviewer对最终三项P2及五项初审问题给出无新增P1/P2、架构aligned；仅只读源码及报告，不把reviewer意见当作运行证据。最近目标核心查询未重复审查。

AppKit前两次分别在首落点和重叠落点失败，原报告保留；最终单独运行通过5项。差量源码未改生产拖拽命中、转移或平台桥，尚未对先前波动作确定归因。Notice带截图采样首次约3.5秒报告中点进度缺失；最终计时段不保存PNG/AX，原断言6项通过，未改timer。新增批处理fixture曾因滚动位置和模态下一帧准备失败，只调整测试准备；没有产品输入fallback。

## 交付及限制

[正常候选记录](../../../evidence/quick-transfer-product-candidate.json)区分独立build 9与已交付build 8。候选签名为ad-hoc；正常应用、用户profile和运行进程未替换。原始日志位于本机`/tmp/quick-transfer-*.log`与`/tmp/aether-quick-transfer-*.log`，不随检出提供。

真实只读外接盘/物理拔出、硬件鼠标、多屏/全屏、整体迁移、安全与外部集成/公开发行不在本批完成声明内。置信度B。文档候选集、ADR与Aegis结构结果记录在汇总documentation字段，不能以结构通过替代运行验收。

## EvidenceBundleDraft

- Artifact key: final-verification
- Type: verification
- Source: docs/evidence/quick-transfer-verification.json
- Summary: 201测试与94交互检查通过；build9正常包独立签名/ZIP/隔离启动；保留原生波动与未实测设备边界
- Verifier: root直接运行/读回/看图；transfer_review独立只读代码与报告
