# 研究rustyfiles并吸收适用实现 - Checkpoint

- Task ID: 2026-12-01-rustyfiles-adoption
- Current todo: 源码核实与适用性映射→性能前测/行为契约→兼容优化与验证→完整研究和接入规格
- Active slice: 源码研究
- Blocked on: none
- Next step: 核实高价值机制和Aether差距；使用同输入基准确定首批优化。

## Checkpoint Update

- Current todo: 研究与三项适配已完成；接受标准与全量门禁均有证据
- Active slice: completed / handoff
- Completed todos:
- 核实23项源码机制/许可及Aether差距
- 兼容投影优化：确定性预算RED/GREEN、release全样本、212项工作区测试、Clippy/fmt、15项投影原生检查
- 读取期间watcher失效合并：状态回归和21项标签窗口原生场景
- 目录/标签Quick Jump：候选合并、当前/跨窗口精确激活、浅深色原生场景
- Evidence refs:
- docs/evidence/rustyfiles-projection-benchmark.json
- docs/evidence/rustyfiles-projection-native.json
- docs/evidence/rustyfiles-research-verification.json
- docs/evidence/rustyfiles-refresh-native.json
- docs/evidence/rustyfiles-quick-jump.json
- Blocked on: none
- Final verification: `cargo test --workspace --locked` 212 passed, 0 failed, 2 ignored; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo fmt --all --check`, `python3 scripts/check-docs.py`, and Aegis workspace bundle/check passed. Quick Jump targeted 16 tests and 6 native scenarios passed.
- Next step: none for this adoption batch; path-local refresh, historical safe retry and persistent shelf remain separately scoped future candidates.

## DriftCheckDraft

- Scope status: 研究、投影优化、刷新合并和快速跳转均在原授权范围内完成；其余新增流程仍是独立候选。
- Compatibility status: 排序/筛选/分组/原始身份、目录快照和Tab/Window执行链保持；快速跳转不新增schema或索引；正常包未替换。
- Retirement status: 移除比较器内重复构造和watcher读中取消路径；Quick Jump无双轨历史、新服务、新依赖或schema变更。
- New risk signals:
- Name/group使用O(n)临时键；不得把微基准解释为整应用打开速度。
- Advisory decision: continue
