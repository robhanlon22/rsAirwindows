#!/bin/sh
set -eu
cd "$(dirname "$0")"
case "$*" in
    "")
        cargo fmt --all --check
        rustfmt --edition 2024 --check dsp/src/shared.rs dsp/src/effects/*.rs
        ;;
    --format)
        cargo fmt --all
        rustfmt --edition 2024 dsp/src/shared.rs dsp/src/effects/*.rs
        ;;
    *)
        echo "Usage: ./check.sh [--format]" >&2
        exit 2
        ;;
esac

cargo clippy --locked --workspace --all-features --all-targets -- -D warnings
