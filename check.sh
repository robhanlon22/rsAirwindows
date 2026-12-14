#!/bin/sh
# Check everything that can ship, including sources reached through macros.
set -eu
cd "$(dirname "$0")"
case "$*" in
    "") set -- --check ;;
    --format) set -- ;;
    *) echo "Usage: ./check.sh [--format]" >&2; exit 2 ;;
esac

cargo fmt --all "$@"
# Cargo cannot follow include!("shared.rs") or the catalog! module expansion.
# rustfmt walks the shared module tree and each processor from these roots.
rustfmt --edition 2021 "$@" dsp/src/shared.rs dsp/src/effects/*.rs
cargo clippy --locked --workspace --all-features --all-targets -- -D warnings
