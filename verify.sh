#!/usr/bin/env bash
set -euo pipefail
[[ $(rustc -V) == 'rustc 1.100.1 '* ]]
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --workspace
