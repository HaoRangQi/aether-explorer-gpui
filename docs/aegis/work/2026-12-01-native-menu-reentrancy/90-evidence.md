# 原生菜单重入闪退修复 - Evidence

## 修复候选与实际结果

本批基于`e644ffd`，叠加快捷传送第一阶段。平台`popup_for_view`返回owned future；两个消费者使用`native_dialog_in`，NSMenu追踪由一次性main-run-loop timer启动。正常release构建已成功，隔离签名QA包用于原生交互；未生成build10产品包、安装或重启正常应用。

| 检查 | 结果与记录 |
| --- | --- |
| 未修复代码点击三点按钮 | 本地`docs/evidence/native-menu-red.log`记录AppCell重复可变借用与SIGABRT；原始日志不纳入Git |
| 最终原生菜单场景 | [8项通过](../../../evidence/native-menu-final.json)，覆盖停留超过250ms且GPUI继续更新、Escape、反复打开、拆窗、禁用项、单页迁移、文件菜单及整窗合并 |
| 相关回归 | [标准15项](../../../evidence/native-menu-standard.json)、[标签窗口20项](../../../evidence/native-menu-tab-windows.json)通过 |
| 原生选择框关联场景 | [未通过](../../../evidence/native-menu-native-pickers.json)：首项检查前`native picker AX tree unavailable`，未操作选择框，未确定原因 |
| 最终提交源码检查 | `cargo fmt --all -- --check`、`cargo test --workspace --locked`、`cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`均exit 0；201通过、1项既有忽略 |
| 正常feature构建 | `cargo build --release --locked -p aether-gpui` exit 0，本地`native-menu-product-build.log`；后续源码仅测试辅助及报告描述调整 |

检查日志路径、候选身份和限制统一保留于[验证汇总](../../../evidence/native-menu-verification.json)。此前快捷传送[94项交互与build9候选证据](../../../evidence/quick-transfer-verification.json)仍有其独立采样边界，不等同于菜单修复包。

最终菜单报告的`input`文案尚写GPUI repeated clicks；实际scenario全部三点点击均为AppKit事件，文件右键使用GPUI，源代码报告文案已修正。未改变历史报告以伪造重新运行。未纳入可能陈旧的`native-menu-final.png`，不以它证明最终渲染。新菜单逻辑不改变视觉布局。

## 架构、退役和验收边界

架构对齐aligned：menu.rs仍唯一拥有原生菜单与选中ID，既有窗口/实体回调拥有动作派发。同步返回值入口及直接占用GPUI主队列的试验均已退役；没有吞panic、忙时跳过或后台AppKit的兼容分支。DESIGN中的生命周期约束与[本次决定](../../adr/implemented/bug-fix/2026-12-01-native-menu-reentrancy.md)一致。

选择框AX失败保留为未验收项。真实硬件输入、跨屏/全屏、菜单打开后原窗口被外部关闭未逐项实测；结果仍通过原窗口句柄与弱实体回填。正常build8及build9候选仍含原缺陷，安装包交付需要后续构建/签名/启动证据。本次仅提交源码与经挑选的证据，不发布。置信度B。

## EvidenceBundleDraft

- Artifact key: final-verification
- Type: source-and-regression
- Source: docs/evidence/native-menu-verification.json
- Summary: 201工作区测试与43交互通过；fmt/全feature Clippy和release成功；picker AX失败、未更新产品包边界保留
- Verifier: root：直接检查当前源码、小报告及最终命令exit 0
