# 菜单表面与级联窗口边界 - Evidence

- RED：`docs/evidence/menu-placement-red.json`，第六App有坐标但实际被裁剪，点击不激活。
- GREEN：`docs/evidence/menu-placement-verification.json`。50项原生检查；184项工作区测试通过，1项既有忽略；Clippy/fmt/限定diff通过。
- 视觉：浅深色、900×600与1200×800、贴顶长短列表实际PNG已检查。菜单表面与边缘可分辨；短列表含管理入口完整；长列表利用窗口后才滚动。
- 交付：`docs/evidence/menu-placement-product-delivery.json`。正常build6/签名/ZIP及解包签名，PID10783运行，revision94及47项设置不变。
- 限制：vendor独立lib测试编译被9个缺失的conformance测试素材、2个既有theme类型错误阻塞；未修无关上游测试。安装后正常窗口未做AX检查；同候选原生渲染与交互已验证。

## EvidenceBundleDraft

- Artifact key: menu-verification
- Type: verification
- Source: docs/evidence/menu-placement-verification.json
- Summary: 184工作区及50原生检查通过；上游独立测试缺口记录
- Verifier: root

## EvidenceBundleDraft

- Artifact key: product-delivery
- Type: delivery
- Source: docs/evidence/menu-placement-product-delivery.json
- Summary: build6已签名打包重启，47项设置保留
- Verifier: root
