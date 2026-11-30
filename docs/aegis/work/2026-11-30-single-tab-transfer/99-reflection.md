# 双多标签窗口间移动单页 - Reflection

## 根因与修复

中心点单页转移原本可用；AppKit RED 将问题定位到 34dp 视觉卡片与 48dp 标签槽之间的留白。原顶部整行接管冒泡事件，生产整组 ID。修复保持 `strip` 为唯一输入意图 owner，让标签整格只产生单页 ID，并将整窗起拖限定到品牌及明确空白抓手。

## 修复与退休

- Repair Track：标签槽语义、几何、按下与 drop 使用相同边界；保留卡片视觉及原转移状态机。
- Retirement Track：删除顶部整行整窗 handler；显式抓手复用同一 `window_grip`，不保留并行兜底。未在 transfer 截断 ID，未修改 build 7 的落点分类。
- 架构对齐：`Explorer/Tab`、`Windows`、`AppServices` 和平台几何职责不变。既有 ADR、spec、DESIGN、README 与 F116 同步，无需新建重复 ADR。

## 证据与复杂度

184 项工作区测试通过，1 项既有原生终端 fixture 忽略；71 项交互检查通过，另有 5 项 AppKit 独立复验。普通 build 8 已构建、签名、验证 ZIP 并交付，47 项设置保留。详见[汇总](../../../evidence/single-tab-verification.json)与[交付](../../../evidence/single-tab-product-delivery.json)。

`strip.rs` 431→441 行，保持既有绘制 owner；`tab_windows.rs` 980→981 行，仅声明子模块，新场景独立 323 行。既有 80 行以上 render 块仅重组命中与视觉层级，未加生产 owner、回退或适配器。测试专用 AppKit 投递与诊断受 feature 限定，正常产品不包含。净生产复杂度稳定，后续继续沿现有 owner 维护。

## 验证边界与收尾

App-local postEvent 不持有物理鼠标键。测试驱动确认源窗口可见并 active，连续入队 Down 和首个 8dp Drag，避免中间等待时桌面 hover 清掉 armed 状态；该修正只影响隔离测试。最终无 trace 原生及独立复验通过。

置信度 B：真实硬件鼠标、跨屏缩放、全屏目标及整体迁移、安全、外部集成和公开发行仍需各自验收。当前授权收尾为文档治理、校验、提交并正常推送 `feat/tab-window-drag`，不合并 main 或发布 Release。交付快照中的 PID 与配置 revision 不代表持续状态。

Method Pack output does not grant completion authority.
