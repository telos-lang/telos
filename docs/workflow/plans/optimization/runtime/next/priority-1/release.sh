#!/bin/sh
set -eu
: "${CARGO_TARGET_DIR:?use the dedicated target directory}"
W=$(dirname "$CARGO_TARGET_DIR")
cd "$W/source"
export RUSTFLAGS='' RUSTC_WRAPPER='' TELOS_UNIVERSE_ARTIFACT_STRICT=1
date -u
pwd
shasum -a 256 telos-core/src/typing/runtime_conformance.rs
cargo build --release --locked --offline -p archon --bin archon --features runtime-bench-driver
cp "$CARGO_TARGET_DIR/release/archon" "$W/bin/$1"
shasum -a 256 "$W/bin/$1"
date -u
