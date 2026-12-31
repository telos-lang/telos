#!/bin/sh
set -eu
: "${CARGO_TARGET_DIR:?scratch release target}"
W=$(dirname "$CARGO_TARGET_DIR")
cd "$W/probe-source"
export CARGO_TARGET_DIR="$W/probe-target" RUSTFLAGS='' RUSTC_WRAPPER='' CARGO_INCREMENTAL=0 TELOS_UNIVERSE_ARTIFACT_STRICT=1
date -u
cargo build --locked --offline --profile release-fast --jobs 2 -p archon --bin archon --features runtime-bench-driver,runtime-counters
cp "$CARGO_TARGET_DIR/release-fast/archon" "$W/bin/probe"
shasum -a 256 "$W/bin/probe"
date -u
