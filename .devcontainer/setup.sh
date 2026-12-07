#!/usr/bin/env bash

set -euo pipefail

rustup component add rustfmt clippy rust-src

tools=(
    cargo-binstall
    cargo-nextest
    cargo-deny
    cargo-machete
    cargo-llvm-cov
    cargo-expand
    cargo-mutants
    cargo-audit
    cargo-edit
    cargo-generate
    cargo-chef
    bacon
    just
    sccache
    sqlx-cli
)

for tool in "${tools[@]}"; do
    if ! cargo install --list | grep -q "^${tool} v"; then
        cargo install --locked "$tool"
    fi
done

cargo fetch --locked

echo "AXVORA development environment ready."
