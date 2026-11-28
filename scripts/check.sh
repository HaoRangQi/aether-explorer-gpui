#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo clean --locked
trap 'cargo clean --locked' EXIT
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
