#!/bin/sh
set -eu
: "${CARGO_TARGET_DIR:?use a dedicated scratch target}"
export RUSTFLAGS='' RUSTC_WRAPPER='' TELOS_UNIVERSE_ARTIFACT_STRICT=1
for mode in "$@"; do
    features=runtime-bench-driver
    case "$mode" in
        time) ;;
        count) features=$features,runtime-counters ;;
        mix) features=$features,opcode-histogram ;;
        *) exit 2 ;;
    esac
    date -u
    echo "Building $mode with $features"
    cargo build --locked --release -p archon --bin archon --features "$features"
    cp "$CARGO_TARGET_DIR/release/archon" "$CARGO_TARGET_DIR/archon-$mode"
    shasum -a 256 "$CARGO_TARGET_DIR/archon-$mode"
    date -u
done
