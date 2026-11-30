# 侧栏默认折叠与主题换色修复 - Evidence

以下为2026-11-30对应交付候选的验证快照；当前产品状态见[STATUS](../../../STATUS.md)。

## EvidenceBundleDraft

- Artifact key: theme-red
- Type: native-report
- Source: docs/evidence/theme-sidebar-red.json
- Summary: 真实浅深色点击能改paint，但重载settings后仍保留旧seed91CBF7
- Verifier: root

## EvidenceBundleDraft

- Artifact key: input-red
- Type: native-report
- Source: docs/evidence/theme-input-red.json
- Summary: 切换绿色seed后强调色输入仍显示旧值
- Verifier: root

## EvidenceBundleDraft

- Artifact key: verification
- Type: regression-report
- Source: docs/evidence/theme-sidebar-verification.json
- Summary: 183项测试与54项原生场景通过，已检查蓝绿主题和侧栏实际渲染
- Verifier: root

## EvidenceBundleDraft

- Artifact key: product-delivery
- Type: delivery-report
- Source: docs/evidence/theme-sidebar-product-delivery.json
- Summary: 正式build4签名、配置保留、启动及ZIP解包签名验证通过
- Verifier: root
