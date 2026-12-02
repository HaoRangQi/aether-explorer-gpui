# 流式目录分块快照 - Evidence

原始数列、前后比较和适用边界见[测量报告](../../../evidence/directory-snapshots.md)。

## EvidenceBundleDraft

- Artifact key: mechanism-and-native
- Type: regression
- Source: docs/evidence/directory-snapshots.md
- Summary: 真实共享追加复制已复现；分配预算RED→GREEN；20项定向与workspace通过；原生default+3次stress以及29项异步消费者检查通过。尚需区分残余361ms帧间隔与主线程阻塞。
- Verifier: cargo test and isolated native release runner

## EvidenceBundleDraft

- Artifact key: final-snapshot-evidence
- Type: native-and-regression
- Source: docs/evidence/directory-snapshots.md
- Summary: RED/GREEN、完整工作区、29项native、最终Clippy/fmt/release通过；三轮stress与heartbeat全部归档，残余长间隔未归因
- Verifier: root与snapshot_baseline

## EvidenceBundleDraft

- Artifact key: coalescing-before
- Type: native-measurement
- Source: docs/evidence/directory-snapshots/coalescing-before.json
- Summary: 无外部sample的100k压力，列表project_pane87次/88.696ms，网格30次/28.686ms；用于检验合并是否减少实际前台工作
- Verifier: root读取现存原始JSON并归档；新会话保留原始数据，未覆盖旧轮次

## EvidenceBundleDraft

- Artifact key: coalescing-final
- Type: native-and-regression
- Source: docs/evidence/directory-snapshots.md
- Summary: query身份修复的最小RED/GREEN、queue16/state39/ui_state17、独立审查无新finding；workspace234通过2既有忽略；Clippy/fmt/release及29原生行为通过；最终压力100k各11回调/10.877与11.020ms。50ms缺口内state排除持续resize/隐藏/暂停，捕获前62.567ms唤醒仍待journal定位
- Verifier: root实际读取源码/命令退出码/原始序列与截图；latency_analysis只读对齐分析

## EvidenceBundleDraft

- Artifact key: journal-pause-handoff
- Type: implementation-handoff
- Source: crates/aether-gpui/src/ui_test/runner/directory_responsiveness/journal.rs
- Summary: latency_analysis交付可选ui-profiler+JOURNAL探针，导航前collector、finalframe后正常yield、RAII还原trace，结构化TaskPoll/Draw/Present/PlatformSignal及lost。owner报告离线check/Clippy、2项helper测试、visual-test兼容check与定向fmt/diff通过；root读回feature和lock增量。用户要求暂停后未启动release/native或复验。
- Verifier: latency_analysis窄验证交付；root暂停交接与依赖diff读回
