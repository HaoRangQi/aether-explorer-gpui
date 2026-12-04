# 研究rustyfiles并吸收适用实现 - Evidence

Evidence recorded for all implemented adoption slices; final workspace gates passed.

## EvidenceBundleDraft

- Artifact key: first-adoption
- Type: verification
- Source: docs/evidence/rustyfiles-research-verification.json
- Summary: 23机制研究；投影分配优化、读取期间刷新合并、Quick Jump独立实现；release前后完整样本，专项状态与原生检查及浅深色渲染证据齐全；局部刷新、历史安全重试和持久暂存篮尚未实现。
- Verifier: root

## Final verification

- `cargo test --workspace --locked`: 212 passed, 0 failed, 2 ignored (opt-in projection microbenchmark and macOS native terminal fixture).
- `cargo test -p aether-gpui --test quick_jump --test ui_state --locked`: 16 passed.
- Isolated Quick Jump native scenario: 6 checks passed; light/dark 900×600 captures reviewed.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: exit 0.
- `cargo fmt --all --check`: exit 0.
- `python3 scripts/check-docs.py`: exit 0.
- Aegis proof bundle and workspace check: passed.

## Evidence refs

- `docs/evidence/rustyfiles-projection-benchmark.json`: same-input release projection timings and RED/GREEN allocation budget.
- `docs/evidence/rustyfiles-refresh-native.json`: controlled in-flight read, eight invalidations, one trailing refresh and final visibility.
- `docs/evidence/rustyfiles-quick-jump.json`: focused tests, current/cross-window activation, stale/offline handling and 900×600 light/dark captures.
- `docs/aegis/adr/implemented/feature/2026-12-02-quick-jump-known-locations.md`: implemented owner and retirement boundary.

## Acceptance boundary

The evidence supports the three adopted slices, not the entire 23-mechanism catalog. Real 1k/10k/100k directory scan/frame measurements, path-local updates, historical safe retry and persistent shelf remain separate work.
