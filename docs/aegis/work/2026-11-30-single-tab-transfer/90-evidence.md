# 双多标签窗口间移动单页 - Evidence

## EvidenceBundleDraft

- Artifact key: final-verification
- Type: verification
- Source: docs/evidence/single-tab-verification.json
- Summary: AppKit原生5、单页派发5、落点7、标签20、标准15、polish19共71；独立原生复验5另计；workspace184/0/1、Clippy及fmt通过。包含RED、渲染、复杂度和边界。
- Verifier: 隔离签名QA、Cargo日志、报告读回及实际渲染检查

## EvidenceBundleDraft

- Artifact key: product-delivery
- Type: delivery
- Source: docs/evidence/single-tab-product-delivery.json
- Summary: 正常0.1.0 build8签名及ZIP解包签名通过；启动完成采样；47项设置及revision94保持，SQLite备份quick_check=ok。
- Verifier: 签名与ZIP验证、启动路径/状态及设置前后采样
