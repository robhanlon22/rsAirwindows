#!/bin/sh
set -eu
cd "$(dirname "$0")"
case "$*" in
    "") cargo fmt --all --check ;;
    --format) cargo fmt --all ;;
    *)
        echo "Usage: ./check.sh [--format]" >&2
        exit 2
        ;;
esac

cargo clippy --locked --workspace --all-features --all-targets -- -D warnings
