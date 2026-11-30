#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
python3 -B -m unittest discover -s scripts -p 'test_check_docs.py'
python3 scripts/check-docs.py
cargo clean --locked
trap 'cargo clean --locked' EXIT
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
