# 双多标签窗口间移动单页 - Checkpoint

- Task ID: 2026-11-30-single-tab-transfer

## 当前检查点（2026-12-01）

- Current todo: 单页起拖修复、正常build8交付与文档已落实；完成最后门禁及授权提交推送
- Active slice: commit_readiness
- Completed todos:
- AppKit RED确认上下留白误升级整窗；strip修复单页槽并删除整行兜底
- 71项交互检查与额外5项原生复验通过；184项工作区通过，Clippy与fmt通过
- 普通build8签名、ZIP、启动和47项设置保留验证完成；未重复替换运行包
- ADR/spec/DESIGN/README/STATUS/F116/manifest与迁移检查点同步
- Evidence refs:
- docs/evidence/single-tab-verification.json
- docs/evidence/single-tab-product-delivery.json
- Blocked on: none
- Next step: 文档与Note门禁后按用户授权提交并正常推送feat/tab-window-drag；后续只按STATUS继续未关闭验收

## DriftCheckDraft

- Scope status: aligned: 单页意图修复、回归、正常交付及授权文档/提交/推送
- Compatibility status: 保留整窗有效合并、普通落点、取消、模态保护和稳定ID/状态所有权；无存储改变
- Retirement status: 删除顶部整行整窗handler，标签槽单页与显式window_grip各归既有owner；无新生产fallback或adapter
- New risk signals:
- 真实硬件鼠标/跨屏/全屏及整体迁移验收仍在STATUS保留；不阻止已授权的分支推送
- Advisory decision: continue
