#!/bin/sh
# Build host tools against the full catalog, then compile separate Mac bundles.
set -eu
cd "$(dirname "$0")"
test "$(uname -s)" = Darwin || {
    echo "Requires macOS" >&2
    exit 1
}
cargo fetch --locked --target "$(uname -m | sed 's/^arm64$/aarch64/')-apple-darwin"
./check.sh
cargo build --locked -p airwindows-package

# Encoded arguments preserve spaces in the checkout and Cargo home paths.
separator=$(printf '\037')
flags=${CARGO_ENCODED_RUSTFLAGS:-}
if [ -z "$flags" ]; then
    set -f
    for flag in ${RUSTFLAGS:-}; do
        flags="${flags:+$flags$separator}$flag"
    done
    set +f
fi
flags="${flags:+$flags$separator}--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
flags="$flags$separator--remap-path-prefix=$PWD=/rsAirwindows"
flags="$flags$separator-Clink-arg=-Wl,-headerpad_max_install_names"
export CARGO_ENCODED_RUSTFLAGS="$flags$separator-Clink-arg=-Wl,-dead_strip"
exec "${CARGO_TARGET_DIR:-target}/debug/airwindows-package" "$@"
